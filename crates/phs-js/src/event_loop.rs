//! Single-threaded event loop, microtask queue, timers, and Promise helpers (PHS-ท3).
//!
//! Ordering matches Node / HTML event loop:
//! 1. Drain all microtasks (`queueMicrotask`, Promise reactions) after each turn.
//! 2. Pick the earliest due timer (`setTimeout` / `setImmediate` / `setInterval`).
//! 3. Repeat until no microtasks and no active timers remain (or the turn budget runs out).

use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::{Agent, HostFn, JsResult, ObjRef, Value};

pub type LoopTask = Box<dyn FnOnce(&mut Agent) -> JsResult<()>>;

struct TimerEntry {
    id: u64,
    due: Instant,
    interval: Option<Duration>,
    callback: Value,
    args: Vec<Value>,
}

struct LoopInner {
    next_id: u64,
    microtasks: VecDeque<LoopTask>,
    timers: Vec<TimerEntry>,
    cancelled: HashSet<u64>,
    max_turns: usize,
}

impl Default for LoopInner {
    fn default() -> Self {
        Self {
            next_id: 1,
            microtasks: VecDeque::new(),
            timers: Vec::new(),
            cancelled: HashSet::new(),
            max_turns: 100_000,
        }
    }
}

/// Shared event loop handle for one `Js` runtime.
#[derive(Clone, Default)]
pub struct EventLoop {
    inner: Rc<RefCell<LoopInner>>,
}

impl EventLoop {
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueues a microtask to run before the next macrotask/timer.
    pub fn enqueue_microtask(&self, task: LoopTask) {
        self.inner.borrow_mut().microtasks.push_back(task);
    }

    /// Schedules a JS callback after `delay_ms` milliseconds.
    pub fn set_timeout(&self, delay_ms: u64, callback: Value, args: Vec<Value>) -> u64 {
        let mut inner = self.inner.borrow_mut();
        let id = inner.next_id;
        inner.next_id += 1;
        inner.timers.push(TimerEntry {
            id,
            due: Instant::now() + Duration::from_millis(delay_ms),
            interval: None,
            callback,
            args,
        });
        id
    }

    /// Schedules a repeating JS callback every `delay_ms` milliseconds.
    pub fn set_interval(&self, delay_ms: u64, callback: Value, args: Vec<Value>) -> u64 {
        let mut inner = self.inner.borrow_mut();
        let id = inner.next_id;
        inner.next_id += 1;
        let step = Duration::from_millis(delay_ms.max(1));
        inner.timers.push(TimerEntry {
            id,
            due: Instant::now() + step,
            interval: Some(step),
            callback,
            args,
        });
        id
    }

    /// Cancels a timer created with `set_timeout`, `set_interval`, or `setImmediate`.
    pub fn clear_timer(&self, id: u64) {
        let mut inner = self.inner.borrow_mut();
        inner.cancelled.insert(id);
        inner.timers.retain(|t| t.id != id);
    }

    /// Drains all pending microtasks.
    pub fn drain_microtasks(&self, a: &mut Agent) -> JsResult<()> {
        let mut count = 0usize;
        loop {
            let task = self.inner.borrow_mut().microtasks.pop_front();
            let Some(t) = task else { break };
            t(a)?;
            count += 1;
            if count > self.inner.borrow().max_turns {
                return Err(a.range_error("event loop microtask limit reached"));
            }
        }
        Ok(())
    }

    /// Runs microtasks and timers until the loop is idle (or a callback throws).
    pub fn run_until_idle(&self, a: &mut Agent) -> JsResult<()> {
        let mut turns = 0usize;
        loop {
            self.drain_microtasks(a)?;
            let next_idx = {
                let inner = self.inner.borrow();
                if inner.timers.is_empty() {
                    break;
                }
                inner
                    .timers
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, t)| t.due)
                    .map(|(i, _)| i)
            };
            let Some(idx) = next_idx else { break };
            let entry = self.inner.borrow_mut().timers.remove(idx);
            if self.inner.borrow().cancelled.contains(&entry.id) {
                continue;
            }
            let now = Instant::now();
            if entry.due > now {
                std::thread::sleep(entry.due - now);
            }
            if self.inner.borrow().cancelled.contains(&entry.id) {
                continue;
            }
            if let Some(step) = entry.interval {
                self.inner.borrow_mut().timers.push(TimerEntry {
                    id: entry.id,
                    due: Instant::now() + step,
                    interval: Some(step),
                    callback: entry.callback,
                    args: entry.args.clone(),
                });
            }
            let _ = a.call(entry.callback, Value::Undefined, &entry.args)?;
            turns += 1;
            if turns > self.inner.borrow().max_turns {
                return Err(a.range_error("event loop turn limit reached"));
            }
        }
        self.drain_microtasks(a)?;
        Ok(())
    }

    /// Installs `queueMicrotask`, `setTimeout`, `clearTimeout`, `setInterval`, `clearInterval`,
    /// `setImmediate`, and `clearImmediate` on `globalThis`.
    pub fn install_globals(&self, a: &mut Agent) {
        let g = a.vm.realm.global_object;

        let lp = self.clone();
        let qm: HostFn = Rc::new(move |a, c| {
            let cb = c.arg(0);
            if !a.is_callable(cb) {
                return Err(a.type_error("queueMicrotask expects a function"));
            }
            lp.enqueue_microtask(Box::new(move |a| {
                let _ = a.call(cb, Value::Undefined, &[])?;
                Ok(())
            }));
            Ok(Value::Undefined)
        });
        let _ = a.define_host_method(g, "queueMicrotask", 1, qm);

        let lp = self.clone();
        let st: HostFn = Rc::new(move |a, c| {
            let cb = c.arg(0);
            let ms = if c.args.len() >= 2 {
                a.to_number(c.arg(1))?.max(0.0) as u64
            } else {
                0
            };
            let rest = if c.args.len() > 2 {
                c.args[2..].to_vec()
            } else {
                Vec::new()
            };
            let id = lp.set_timeout(ms, cb, rest);
            Ok(Value::Number(id as f64))
        });
        let _ = a.define_host_method(g, "setTimeout", 2, st);

        let lp = self.clone();
        let si: HostFn = Rc::new(move |a, c| {
            let cb = c.arg(0);
            let ms = if c.args.len() >= 2 {
                a.to_number(c.arg(1))?.max(1.0) as u64
            } else {
                1
            };
            let rest = if c.args.len() > 2 {
                c.args[2..].to_vec()
            } else {
                Vec::new()
            };
            let id = lp.set_interval(ms, cb, rest);
            Ok(Value::Number(id as f64))
        });
        let _ = a.define_host_method(g, "setInterval", 2, si);

        let lp = self.clone();
        let sim: HostFn = Rc::new(move |_a, c| {
            let cb = c.arg(0);
            let rest = if c.args.len() > 1 {
                c.args[1..].to_vec()
            } else {
                Vec::new()
            };
            let id = lp.set_timeout(0, cb, rest);
            Ok(Value::Number(id as f64))
        });
        let _ = a.define_host_method(g, "setImmediate", 1, sim);

        for name in ["clearTimeout", "clearInterval", "clearImmediate"] {
            let lp = self.clone();
            let cl: HostFn = Rc::new(move |a, c| {
                if !c.arg(0).is_nullish() {
                    let id = a.to_number(c.arg(0)).unwrap_or(0.0) as u64;
                    lp.clear_timer(id);
                }
                Ok(Value::Undefined)
            });
            let _ = a.define_host_method(g, name, 1, cl);
        }
    }
}

/// Creates a resolved Promise wrapping `value` (using `phai-javascript`'s host Promise API).
pub fn promise_resolve(a: &mut Agent, v: Value) -> JsResult<ObjRef> {
    a.promise_resolved_with(v)
}

/// Creates a rejected Promise with `reason`.
pub fn promise_reject(a: &mut Agent, reason: Value) -> ObjRef {
    a.promise_rejected_with(reason)
}

/// Creates a pending Promise.
pub fn promise_pending(a: &mut Agent) -> ObjRef {
    a.new_pending_promise()
}

/// Unwraps a settled `Promise` (or returns non-Promise values unchanged) for lowered `await`.
pub fn promise_await(a: &mut Agent, v: Value) -> JsResult<Value> {
    if let Some(o) = v.as_object() {
        if let Some((state, inner)) = a.promise_state(o) {
            return match state {
                phai_javascript::host::PromiseState::Fulfilled => Ok(inner),
                phai_javascript::host::PromiseState::Rejected => Err(inner),
                phai_javascript::host::PromiseState::Pending => {
                    Err(a.type_error("await on pending Promise requires async suspension"))
                }
            };
        }
    }
    Ok(v)
}
