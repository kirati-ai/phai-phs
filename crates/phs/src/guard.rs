//! Bearing a flood (docs/blueprint.md 6.1, p5): what one address may take of a site, and how
//! long a name waits after wrong passwords.
//!
//! - [`Door`]: connections open at once from one address, and requests per second from it (a
//!   token bucket: `burst` at once, `rate` a second after). Over either: 503 or 429 at once, off
//!   the accept loop. The proxies the site trusts are not counted (behind nginx every visitor has
//!   its address; nginx limits them there).
//! - [`Backoff`]: after 3 wrong passwords for a name (or from an address), each next try waits
//!   longer: 1 s, 2 s, 4 s ... at most 15 minutes. Never a lock-out: an attacker cannot shut the
//!   owner of a name out for good, only slow every guesser down.
//!
//! What if a flood comes from many addresses: each table keeps at most 100,000 entries;
//! past that the ones unused longest are dropped first, and an address not in the table is let
//! in (the queue's end and 503 still hold). Nothing here grows without end.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MOST: usize = 100_000;

struct Entry {
    open: usize,
    tokens: f64,
    last: Instant,
}

pub struct Door {
    map: Mutex<HashMap<IpAddr, Entry>>,
    pub max_open: usize,
    pub rate: f64,
    pub burst: f64,
    pub exempt: Vec<IpAddr>,
}

/// Why a connection was turned away at the door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnedAway {
    /// Too many connections open from this address: 503.
    TooMany,
    /// Too many requests a second from this address: 429.
    TooFast,
}

/// An open connection counted for its address; given back when dropped.
pub struct Ticket {
    door: Option<(Arc<Door>, IpAddr)>,
}

impl Ticket {
    /// Not counted (FastCGI: the web server in front is the one connected).
    pub fn none() -> Ticket {
        Ticket { door: None }
    }
}

impl Ticket {
    /// One more request on the connection this ticket holds (keep-alive): it takes a token from
    /// its address's requests per second, as a new connection would, so keeping a connection
    /// never goes around the limit. Not counted (exempt, FastCGI): always yes.
    pub fn again(&self) -> Result<(), TurnedAway> {
        let Some((door, ip)) = &self.door else { return Ok(()) };
        let now = Instant::now();
        let mut map = door.map.lock().unwrap_or_else(|e| e.into_inner());
        let Some(e) = map.get_mut(ip) else { return Ok(()) };
        e.tokens = (e.tokens + now.duration_since(e.last).as_secs_f64() * door.rate).min(door.burst);
        e.last = now;
        if e.tokens < 1.0 {
            return Err(TurnedAway::TooFast);
        }
        e.tokens -= 1.0;
        Ok(())
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if let Some((door, ip)) = self.door.take() {
            if let Some(e) = door.map.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&ip) {
                e.open = e.open.saturating_sub(1);
            }
        }
    }
}

impl Door {
    pub fn new(max_open: usize, rate: f64, burst: f64, exempt: Vec<IpAddr>) -> Arc<Door> {
        Arc::new(Door { map: Mutex::new(HashMap::new()), max_open, rate, burst: burst.max(1.0), exempt })
    }

    /// A connection from `ip`: let in with its ticket, or why not.
    pub fn admit(self: &Arc<Self>, ip: IpAddr) -> Result<Ticket, TurnedAway> {
        let ip = ip.to_canonical();
        if self.exempt.contains(&ip) || self.max_open == 0 {
            return Ok(Ticket { door: None });
        }
        let now = Instant::now();
        let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        if !map.contains_key(&ip) && map.len() >= MOST {
            prune(&mut map, now);
            if map.len() >= MOST {
                return Ok(Ticket { door: None });
            }
        }
        let e = map.entry(ip).or_insert(Entry { open: 0, tokens: self.burst, last: now });
        e.tokens = (e.tokens + now.duration_since(e.last).as_secs_f64() * self.rate).min(self.burst);
        e.last = now;
        if e.open >= self.max_open {
            return Err(TurnedAway::TooMany);
        }
        if e.tokens < 1.0 {
            return Err(TurnedAway::TooFast);
        }
        e.tokens -= 1.0;
        e.open += 1;
        Ok(Ticket { door: Some((self.clone(), ip)) })
    }

    pub fn len(&self) -> usize {
        self.map.lock().unwrap_or_else(|e| e.into_inner()).len()
    }
}

/// The entries with nothing open, unused longest first, until a tenth is free.
fn prune(map: &mut HashMap<IpAddr, Entry>, now: Instant) {
    let mut idle: Vec<(Duration, IpAddr)> = map.iter().filter(|(_, e)| e.open == 0).map(|(ip, e)| (now.duration_since(e.last), *ip)).collect();
    idle.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, ip) in idle.into_iter().take(MOST / 10) {
        map.remove(&ip);
    }
}

struct Fails {
    count: u32,
    until: Instant,
    last: Instant,
}

/// Wrong passwords, by a key (a name, an address).
pub struct Backoff {
    map: Mutex<HashMap<String, Fails>>,
}

impl Default for Backoff {
    fn default() -> Self {
        Backoff { map: Mutex::new(HashMap::new()) }
    }
}

/// Free tries before the waiting starts.
const FREE: u32 = 3;
const LONGEST: Duration = Duration::from_secs(15 * 60);

impl Backoff {
    /// How long `key` must still wait before its next try, if at all.
    pub fn wait(&self, key: &str) -> Option<Duration> {
        let map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        let f = map.get(key)?;
        let left = f.until.saturating_duration_since(Instant::now());
        (!left.is_zero()).then_some(left)
    }

    /// A wrong password for `key`: from the fourth, 1 s, 2 s, 4 s ... at most 15 minutes.
    pub fn failed(&self, key: &str) {
        self.failed_up_to(key, LONGEST)
    }

    /// The same, the wait never longer than `longest`.
    pub fn failed_up_to(&self, key: &str, longest: Duration) {
        let now = Instant::now();
        let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        if !map.contains_key(key) && map.len() >= MOST {
            // the ones whose wait is over and unused longest go first
            let mut old: Vec<(Instant, String)> = map.iter().filter(|(_, f)| f.until <= now).map(|(k, f)| (f.last, k.clone())).collect();
            old.sort();
            for (_, k) in old.into_iter().take(MOST / 10) {
                map.remove(&k);
            }
            if map.len() >= MOST {
                return;
            }
        }
        let f = map.entry(key.to_string()).or_insert(Fails { count: 0, until: now, last: now });
        // a day without a wrong try starts the count again
        if now.duration_since(f.last) > Duration::from_secs(24 * 3600) {
            f.count = 0;
        }
        f.count = f.count.saturating_add(1);
        f.last = now;
        if f.count > FREE {
            let secs = 1u64.checked_shl(f.count - FREE - 1).unwrap_or(u64::MAX);
            f.until = now + Duration::from_secs(secs).min(longest);
        }
    }

    /// The right password: `key` starts again.
    pub fn ok(&self, key: &str) {
        self.map.lock().unwrap_or_else(|e| e.into_inner()).remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_door_counts_each_address() {
        let a: IpAddr = "10.0.0.1".parse().unwrap();
        let b: IpAddr = "10.0.0.2".parse().unwrap();
        let d = Door::new(2, 0.0, 100.0, vec!["127.0.0.1".parse().unwrap()]);
        let t1 = d.admit(a).unwrap();
        let _t2 = d.admit(a).unwrap();
        assert_eq!(d.admit(a).err(), Some(TurnedAway::TooMany));
        assert!(d.admit(b).is_ok(), "another address is its own");
        drop(t1);
        assert!(d.admit(a).is_ok(), "a closed connection gives its place back");
        for _ in 0..10 {
            assert!(d.admit("127.0.0.1".parse().unwrap()).is_ok(), "a trusted proxy is not counted");
        }
        // an IPv4 address seen through IPv6 is the same address
        let mapped: IpAddr = "::ffff:10.0.0.2".parse().unwrap();
        let _b1 = d.admit(b).unwrap();
        let _k = d.admit(mapped).unwrap();
        assert_eq!(d.admit(b).err(), Some(TurnedAway::TooMany), "two open, one of them through IPv6");
    }

    #[test]
    fn a_door_counts_requests_a_second() {
        let a: IpAddr = "10.0.0.9".parse().unwrap();
        let d = Door::new(1000, 10.0, 5.0, Vec::new());
        let let_in = (0..20).filter(|_| d.admit(a).is_ok()).count();
        assert_eq!(let_in, 5, "the burst, then none");
        std::thread::sleep(Duration::from_millis(250));
        assert!(d.admit(a).is_ok(), "the bucket fills again (10 a second)");
    }

    #[test]
    fn a_flood_of_addresses_stays_bounded() {
        let d = Door::new(4, 100.0, 100.0, Vec::new());
        for i in 0..(MOST as u32 + 5000) {
            let ip = IpAddr::from(std::net::Ipv4Addr::from(0x0a00_0000 + i));
            let _ = d.admit(ip);
        }
        assert!(d.len() <= MOST, "{}", d.len());
    }

    #[test]
    fn wrong_passwords_wait_longer_each_time() {
        let b = Backoff::default();
        for _ in 0..3 {
            b.failed("rung");
            assert_eq!(b.wait("rung"), None, "three free tries");
        }
        b.failed("rung");
        let w = b.wait("rung").unwrap();
        assert!(w <= Duration::from_secs(1) && w > Duration::from_millis(900), "{w:?}");
        b.failed("rung");
        assert!(b.wait("rung").unwrap() > Duration::from_millis(1900));
        for _ in 0..40 {
            b.failed("rung");
        }
        assert!(b.wait("rung").unwrap() <= LONGEST, "never more than 15 minutes");
        assert_eq!(b.wait("other"), None);
        b.ok("rung");
        assert_eq!(b.wait("rung"), None);
    }
}
