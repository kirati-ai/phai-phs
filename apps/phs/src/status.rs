//! What `phs serve` can tell its administrator about attacks and its firewall (p5, p6):
//!
//! - `phs serve status`: from each site's log, the refusals of the last lines read: the
//!   addresses that pressed hardest, the paths asked for that do not exist, and among them the
//!   ones scanners look for (`/wp-login.php`, `*.php`, `/.env`, `/.git/`...).
//! - `phs firewall`: the lines for phai-fw's `/etc/phai/firewall.conf` (Phai OS's firewall,
//!   applied there by its own service): a `tcp PORT` for each site that listens beyond loopback.
//!   phs writes no nf_tables rule itself: one owner of the ruleset per machine.

use std::collections::HashMap;
use std::path::Path;

/// What scanners ask for: never part of a PHS site.
pub fn scanned(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    p.ends_with(".php")
        || p.contains(".php/")
        || p.starts_with("/.env")
        || p.starts_with("/.git")
        || p.starts_with("/wp-")
        || p.contains("/wp-admin")
        || p.contains("/phpmyadmin")
        || p.ends_with(".asp")
        || p.ends_with(".aspx")
        || p.ends_with(".cgi")
        || p.contains("/cgi-bin/")
        || p.starts_with("/admin.")
        || p.contains("/.aws")
        || p.contains("/.ssh")
        || p.ends_with("/config.json")
        || p.ends_with(".sql")
        || p.ends_with(".bak")
}

#[derive(Default, Debug)]
pub struct Summary {
    pub refused: usize,
    pub by_ip: Vec<(String, usize)>,
    pub by_why: Vec<(String, usize)>,
    pub scanned: Vec<(String, usize)>,
    pub held: u64,
}

fn top(map: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut v: Vec<_> = map.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

/// The refusals in a log's text (`phs: refused STATUS REASON from IP PATH`).
pub fn summary(text: &str) -> Summary {
    let (mut ips, mut whys, mut scans) = (HashMap::new(), HashMap::new(), HashMap::new());
    let mut s = Summary::default();
    for line in text.lines() {
        let Some(rest) = line.find("phs: refused ").map(|i| &line[i + "phs: refused ".len()..]) else { continue };
        if let Some(n) = rest.strip_prefix("and ").and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse::<u64>().ok()) {
            s.held += n;
            continue;
        }
        let Some((head, tail)) = rest.split_once(" from ") else { continue };
        let why = head.split_once(' ').map(|(_, w)| w).unwrap_or(head);
        let (ip, path) = tail.split_once(' ').unwrap_or((tail, ""));
        s.refused += 1;
        *ips.entry(ip.to_string()).or_insert(0) += 1;
        *whys.entry(why.to_string()).or_insert(0) += 1;
        let path = path.split(" (").next().unwrap_or(path);
        if scanned(path) {
            *scans.entry(path.to_string()).or_insert(0) += 1;
        }
    }
    s.by_ip = top(ips, 10);
    s.by_why = top(whys, 10);
    s.scanned = top(scans, 10);
    s
}

/// `phs serve status`: every site's log, read from its last 4 MB.
pub fn status(log_dir: &Path) -> Result<(), String> {
    let mut logs: Vec<_> = std::fs::read_dir(log_dir).map_err(|e| format!("{}: {e}", log_dir.display()))?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "log")).collect();
    logs.sort();
    for log in logs {
        let Ok(bytes) = std::fs::read(&log) else { continue };
        let from = bytes.len().saturating_sub(4 << 20);
        let text = String::from_utf8_lossy(&bytes[from..]);
        let s = summary(&text);
        let name = log.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        println!("{name}: ปฏิเสธ {} ครั้ง / {} refused{}", s.refused, s.refused, if s.held > 0 { format!(" (+{} not written)", s.held) } else { String::new() });
        for (why, n) in &s.by_why {
            println!("  {n:>7}  {why}");
        }
        if !s.by_ip.is_empty() {
            println!("  ที่อยู่ที่ยิงหนัก / pressing hardest:");
            for (ip, n) in &s.by_ip {
                println!("  {n:>7}  {ip}");
            }
        }
        if !s.scanned.is_empty() {
            println!("  ถูกสแกนหา / scanned for:");
            for (p, n) in &s.scanned {
                println!("  {n:>7}  {p}");
            }
        }
    }
    Ok(())
}

/// The firewall.conf lines for these sites: their ports beyond loopback, FastCGI ones left out
/// (the web server in front is the one reached).
pub fn firewall_lines(sites: &[crate::serve::SiteConf]) -> String {
    let mut out = String::from("# ภาษาไผ่ · PHS: phs firewall (add to /etc/phai/firewall.conf, then: rc-service phai-fw reload)\n");
    for s in sites {
        if s.fastcgi {
            continue;
        }
        let Ok(addr) = s.listen.parse::<std::net::SocketAddr>() else {
            out.push_str(&format!("# {}: listen = {:?} is not an address and port\n", s.name, s.listen));
            continue;
        };
        if addr.ip().is_loopback() {
            continue;
        }
        let lan = if addr.ip().is_unspecified() || !is_private(addr.ip()) { "" } else { "lan " };
        out.push_str(&format!("{lan}tcp {} web site {} (phs)\n", addr.port(), s.name.replace('#', "")));
    }
    out
}

fn is_private(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v) => v.is_private() || v.is_link_local(),
        std::net::IpAddr::V6(v) => (v.segments()[0] & 0xfe00) == 0xfc00 || (v.segments()[0] & 0xffc0) == 0xfe80,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_log_summed_up() {
        let log = "phs: shop at http://0.0.0.0:80/\n\
phs: refused 404 no such page from 203.0.113.9 /wp-login.php\n\
phs: refused 404 no such page from 203.0.113.9 /.env\n\
phs: refused 403 sent from another site (Sec-Fetch-Site: cross-site) from 198.51.100.7 /buy (pages/buy.phs)\n\
phs: refused 404 no such page from 203.0.113.9 /admin/config.php\n\
phs: refused 404 no such page from 198.51.100.7 /product/999\n\
phs: refused and 4812 more not written (over 20 a second)\n";
        let s = summary(log);
        assert_eq!(s.refused, 5);
        assert_eq!(s.held, 4812);
        assert_eq!(s.by_ip[0], ("203.0.113.9".to_string(), 3));
        assert_eq!(s.scanned.len(), 3, "{:?}", s.scanned);
        assert!(!s.scanned.iter().any(|(p, _)| p == "/product/999"));
        assert_eq!(s.by_why[0], ("no such page".to_string(), 4));
    }

    #[test]
    fn firewall_lines_read_as_phai_fw_reads_them() {
        let site = |name: &str, listen: &str, fastcgi: bool| crate::serve::SiteConf {
            name: name.into(),
            package: None,
            allow_rollback: false,
            phsa: "x".into(),
            listen: listen.into(),
            fastcgi,
            user: None,
            threads: None,
            page_limit: None,
            session_idle: None,
            data: "d".into(),
            trust_proxy: None,
            wall: None,
            max_per_ip: None,
            rate_per_ip: None,
            max_upload: None,
            db: None,
            db_key: None,
        };
        let text = firewall_lines(&[site("shop", "0.0.0.0:8080", false), site("intra", "192.168.1.5:8081", false), site("behind", "127.0.0.1:9001", false), site("fcgi", "0.0.0.0:9002", true)]);
        let ports = phai_fw::conf::parse(&text).unwrap();
        assert_eq!(ports.len(), 2, "{text}");
        assert!(ports[0].port == 8080 && !ports[0].lan_only);
        assert!(ports[1].port == 8081 && ports[1].lan_only, "an office address: the office only");
    }
}
