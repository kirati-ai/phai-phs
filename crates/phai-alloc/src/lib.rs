//! A memory allocator for programs with many threads (PHS's sites), in front of the system's.
//!
//! Why: musl, the C library of a PHS site built for every Linux, keeps one heap behind one lock.
//! Measured on a 4-core server (2026-12-13, perf): a page of 100 rows spent about 60 % of its
//! time in that lock (`__lock`, `__unlock`, futex), and the page itself a few percent.
//!
//! How: blocks up to 32 KiB, aligned to at most 16, are rounded up to one of 40 sizes (16 to 128
//! in steps of 16, then four steps between each power of two). A block freed goes on a list of its
//! size in a shard; a block asked for comes from that list when it has one. Each thread uses one of
//! [`SHARDS`] shards (given in turn when a thread first asks), each behind its own small lock, so
//! threads rarely meet. Only what the lists cannot give goes to the system, and a list keeps at most
//! [`KEEP`] bytes: past that a block goes back to the system. Larger blocks go to the system as
//! they are.
//!
//! What it holds at most: SHARDS x 40 sizes x KEEP = 10 MiB of free blocks, only if the program
//! once used that much in small blocks; nothing grows past it. Nothing is lost when a thread ends:
//! the shards are the program's, not the thread's.
//!
//! Every block of a size is made with that size and alignment 16, so any request of that size can
//! take it and the system gets back the very layout it gave.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// How many shards (threads beyond this share them).
pub const SHARDS: usize = 8;
/// The largest block kept in the lists.
pub const LARGEST: usize = 32 * 1024;
/// Bytes of free blocks a list keeps, for each size in each shard.
pub const KEEP: usize = 32 * 1024;
/// How many sizes.
pub const CLASSES: usize = 40;
const ALIGN: usize = 16;

/// The size kept for a request of `size` bytes, and its number; None past [`LARGEST`].
pub fn class_of(size: usize) -> Option<(usize, usize)> {
    if size > LARGEST {
        return None;
    }
    if size <= 128 {
        let i = size.max(1).div_ceil(16) - 1;
        return Some((i, (i + 1) * 16));
    }
    // size in (2^(b-1), 2^b]: four steps of 2^(b-3) above 2^(b-1)
    let b = usize::BITS - (size - 1).leading_zeros();
    let base = 1usize << (b - 1);
    let step = base / 4;
    let k = (size - base).div_ceil(step); // 1..=4
    let i = 8 + (b as usize - 8) * 4 + (k - 1);
    Some((i, base + k * step))
}

struct List {
    head: *mut u8,
    bytes: usize,
}

struct Shard {
    lock: AtomicBool,
    lists: std::cell::UnsafeCell<[List; CLASSES]>,
}

// SAFETY: the lists are touched only while `lock` is held (Shard::with).
unsafe impl Sync for Shard {}

impl Shard {
    const fn new() -> Shard {
        const EMPTY: List = List { head: null_mut(), bytes: 0 };
        Shard { lock: AtomicBool::new(false), lists: std::cell::UnsafeCell::new([EMPTY; CLASSES]) }
    }

    fn with<R>(&self, f: impl FnOnce(&mut [List; CLASSES]) -> R) -> R {
        let mut spins = 0u32;
        while self.lock.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            spins += 1;
            if spins < 64 {
                std::hint::spin_loop();
            } else {
                // another thread holds it for long (taken off the CPU): give it the CPU
                std::thread::yield_now();
            }
        }
        // SAFETY: the lock is held, so no other thread touches the lists until it is let go
        let r = f(unsafe { &mut *self.lists.get() });
        self.lock.store(false, Ordering::Release);
        r
    }
}

static SHARD_OF: [Shard; SHARDS] = [const { Shard::new() }; SHARDS];
static NEXT: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    // no destructor, so reading it never allocates (it is read inside the allocator)
    static MINE: Cell<usize> = const { Cell::new(usize::MAX) };
}

fn my_shard() -> &'static Shard {
    let i = MINE
        .try_with(|m| {
            let mut i = m.get();
            if i == usize::MAX {
                i = NEXT.fetch_add(1, Ordering::Relaxed) % SHARDS;
                m.set(i);
            }
            i
        })
        .unwrap_or(0);
    &SHARD_OF[i]
}

/// The allocator: `#[global_allocator] static A: phai_alloc::Shards = phai_alloc::Shards;`
pub struct Shards;

unsafe impl GlobalAlloc for Shards {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match class_of(layout.size()).filter(|_| layout.align() <= ALIGN) {
            Some((i, size)) => {
                let p = my_shard().with(|lists| {
                    let l = &mut lists[i];
                    let p = l.head;
                    if !p.is_null() {
                        // SAFETY: a block on the list holds the next one's address at its start
                        l.head = unsafe { *(p as *mut *mut u8) };
                        l.bytes -= size;
                    }
                    p
                });
                if !p.is_null() {
                    return p;
                }
                // SAFETY: size is not 0 and ALIGN a power of two
                unsafe { System.alloc(Layout::from_size_align_unchecked(size, ALIGN)) }
            }
            // SAFETY: the caller's layout, as given
            None => unsafe { System.alloc(layout) },
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        match class_of(layout.size()).filter(|_| layout.align() <= ALIGN) {
            Some((i, size)) => {
                let kept = my_shard().with(|lists| {
                    let l = &mut lists[i];
                    if l.bytes + size > KEEP {
                        return false;
                    }
                    // SAFETY: the block is at least 16 bytes, aligned to 16, and the caller's no more
                    unsafe { *(ptr as *mut *mut u8) = l.head };
                    l.head = ptr;
                    l.bytes += size;
                    true
                });
                if !kept {
                    // SAFETY: made by System.alloc with this very layout
                    unsafe { System.dealloc(ptr, Layout::from_size_align_unchecked(size, ALIGN)) }
                }
            }
            // SAFETY: made by System.alloc with this layout
            None => unsafe { System.dealloc(ptr, layout) },
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let small = layout.align() <= ALIGN;
        let (old, new) = (class_of(layout.size()).filter(|_| small), class_of(new_size).filter(|_| small));
        match (old, new) {
            // the same size kept: the block already has room
            (Some((a, _)), Some((b, _))) if a == b => ptr,
            // both large: the system moves it (and may grow it in place)
            // SAFETY: the caller's block and layout
            (None, None) => unsafe { System.realloc(ptr, layout, new_size) },
            _ => {
                // SAFETY: new_size is not 0 (the caller's promise) and the alignment is the block's
                let to = unsafe { self.alloc(Layout::from_size_align_unchecked(new_size, layout.align())) };
                if !to.is_null() {
                    // SAFETY: both blocks hold at least the smaller of the two sizes
                    unsafe {
                        std::ptr::copy_nonoverlapping(ptr, to, layout.size().min(new_size));
                        self.dealloc(ptr, layout);
                    }
                }
                to
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(class_of(1), Some((0, 16)));
        assert_eq!(class_of(16), Some((0, 16)));
        assert_eq!(class_of(17), Some((1, 32)));
        assert_eq!(class_of(128), Some((7, 128)));
        assert_eq!(class_of(129), Some((8, 160)));
        assert_eq!(class_of(256), Some((11, 256)));
        assert_eq!(class_of(257), Some((12, 320)));
        assert_eq!(class_of(LARGEST), Some((CLASSES - 1, LARGEST)));
        assert_eq!(class_of(LARGEST + 1), None);
        // every size has room, the numbers go up by one, and the waste is at most a quarter
        let mut last = 0;
        for s in 1..=LARGEST {
            let (i, c) = class_of(s).unwrap();
            assert!(c >= s && c % 16 == 0 && i < CLASSES, "{s}");
            assert!(i == last || i == last + 1, "{s}");
            assert!(s <= 128 || c - s < s / 4 + 1, "{s} in {c}");
            last = i;
        }
    }

    /// Many threads at once, blocks of every size made on one thread and freed on another, each
    /// one's bytes checked: nothing is given twice or written over.
    #[test]
    fn many_threads_and_blocks_freed_elsewhere() {
        let a = Shards;
        let (tx, rx) = std::sync::mpsc::channel::<Vec<(usize, usize, u8)>>();
        let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));
        let mut hs = Vec::new();
        for t in 0..12u8 {
            let tx = tx.clone();
            let rx = rx.clone();
            hs.push(std::thread::spawn(move || {
                let a = Shards;
                let mut seed = 0x9e37_79b9u32 ^ t as u32;
                for round in 0..200 {
                    let mut held = Vec::new();
                    for _ in 0..50 {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        let size = 1 + (seed as usize % (if round % 3 == 0 { 70_000 } else { 600 }));
                        let mark = (seed >> 8) as u8;
                        let l = Layout::from_size_align(size, 8).unwrap();
                        let p = unsafe { a.alloc(l) };
                        assert!(!p.is_null());
                        unsafe { std::ptr::write_bytes(p, mark, size) };
                        held.push((p as usize, size, mark));
                    }
                    // half freed here, half sent to another thread
                    let other = held.split_off(held.len() / 2);
                    for (p, size, mark) in held {
                        let s = unsafe { std::slice::from_raw_parts(p as *const u8, size) };
                        assert!(s.iter().all(|b| *b == mark), "a block was written over");
                        unsafe { a.dealloc(p as *mut u8, Layout::from_size_align(size, 8).unwrap()) };
                    }
                    tx.send(other).unwrap();
                    if let Ok(got) = rx.lock().unwrap().try_recv() {
                        for (p, size, mark) in got {
                            let s = unsafe { std::slice::from_raw_parts(p as *const u8, size) };
                            assert!(s.iter().all(|b| *b == mark), "a block was written over");
                            unsafe { a.dealloc(p as *mut u8, Layout::from_size_align(size, 8).unwrap()) };
                        }
                    }
                }
            }));
        }
        drop(tx);
        for h in hs {
            h.join().unwrap();
        }
        for got in rx.lock().unwrap().iter() {
            for (p, size, mark) in got {
                let s = unsafe { std::slice::from_raw_parts(p as *const u8, size) };
                assert!(s.iter().all(|b| *b == mark));
                unsafe { a.dealloc(p as *mut u8, Layout::from_size_align(size, 8).unwrap()) };
            }
        }
    }

    #[test]
    fn grows_and_shrinks_keeping_its_bytes() {
        let a = Shards;
        let mut l = Layout::from_size_align(10, 1).unwrap();
        let mut p = unsafe { a.alloc(l) };
        unsafe { std::ptr::copy_nonoverlapping(b"0123456789".as_ptr(), p, 10) };
        for n in [12, 16, 100, 5_000, 40_000, 200_000, 33_000, 20, 10] {
            p = unsafe { a.realloc(p, l, n) };
            assert!(!p.is_null());
            l = Layout::from_size_align(n, 1).unwrap();
            assert_eq!(unsafe { std::slice::from_raw_parts(p, 10) }, b"0123456789", "after {n}");
        }
        unsafe { a.dealloc(p, l) };
        // over-aligned ones go to the system as they are
        let big = Layout::from_size_align(64, 64).unwrap();
        let q = unsafe { a.alloc(big) };
        assert_eq!(q as usize % 64, 0);
        unsafe { a.dealloc(q, big) };
    }

    /// What the lists hold stays within KEEP: freeing many blocks of one size keeps no more.
    #[test]
    fn keeps_no_more_than_keep() {
        let a = Shards;
        let l = Layout::from_size_align(1000, 8).unwrap();
        let ps: Vec<_> = (0..500).map(|_| unsafe { a.alloc(l) } as usize).collect();
        for p in ps {
            unsafe { a.dealloc(p as *mut u8, l) };
        }
        let (i, _) = class_of(1000).unwrap();
        for s in &SHARD_OF {
            s.with(|lists| assert!(lists[i].bytes <= KEEP));
        }
    }
}
