//! From a URL to a page (docs/phs.md 1 and 8): the path is decoded once, `.` and `..` are
//! refused, a name matches before `[id]`.

/// One part of a route's path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seg {
    /// A name that must match as it is (`shop`, `สินค้า`).
    Lit(&'static str),
    /// `[id]`: anything, given to the page as `req.param("id")`.
    Param(&'static str),
}

/// A page or API route: its path and the file it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub segs: &'static [Seg],
    pub file: &'static str,
    /// Other sites and programs may post here: no CSRF check (`pub const CSRF: bool = false;`
    /// in the route's `.rs`). False for every route unless said.
    pub open: bool,
}

/// The path decoded once (`%E0%B8%AA` → `ส`), as `/a/b`: `None` when it may not be served (not
/// UTF-8, a NUL, a `\`, a `.` or `..` part). Empty parts (`//`, a trailing `/`) are dropped: the
/// server sends such a URL to its plain form.
pub fn decode_path(raw: &str) -> Option<String> {
    let bytes = phai_http::url::percent_decode(raw.as_bytes());
    let s = String::from_utf8(bytes).ok()?;
    if s.contains(['\0', '\\']) || !s.starts_with('/') {
        return None;
    }
    let mut out = String::with_capacity(s.len());
    for seg in s.split('/').filter(|p| !p.is_empty()) {
        if seg == "." || seg == ".." || seg.chars().any(|c| c.is_control()) {
            return None;
        }
        out.push('/');
        out.push_str(seg);
    }
    if out.is_empty() {
        out.push('/');
    }
    Some(out)
}

/// The route that fits a decoded path best, and its parameters. A name beats `[x]` part by part
/// from the left, so `/product/new` is `new.phs` and `/product/42` is `[id].phs`.
pub fn find(routes: &[Route], path: &str) -> Option<(usize, Vec<(String, String)>)> {
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    best_of(routes, 0..routes.len(), &parts)
}

/// The routes of a site sorted for finding: by how many parts, then by the first part, so a
/// request looks only at the routes that can fit, however many pages the site has.
pub struct Router {
    routes: &'static [Route],
    /// (parts, first part) -> routes whose first part is that name
    named: std::collections::HashMap<(usize, &'static str), Vec<usize>>,
    /// parts -> routes whose first part is a parameter (or that have no parts)
    open: std::collections::HashMap<usize, Vec<usize>>,
}

impl Router {
    pub fn new(routes: &'static [Route]) -> Router {
        let mut r = Router { routes, named: Default::default(), open: Default::default() };
        for (i, route) in routes.iter().enumerate() {
            match route.segs.first() {
                Some(Seg::Lit(l)) => r.named.entry((route.segs.len(), *l)).or_default().push(i),
                _ => r.open.entry(route.segs.len()).or_default().push(i),
            }
        }
        r
    }

    pub fn find(&self, path: &str) -> Option<(usize, Vec<(String, String)>)> {
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let n = parts.len();
        let named = parts.first().and_then(|f| self.named.get(&(n, *f))).map(Vec::as_slice).unwrap_or(&[]);
        let open = self.open.get(&n).map(Vec::as_slice).unwrap_or(&[]);
        best_of(self.routes, named.iter().chain(open).copied(), &parts)
    }
}

fn best_of(routes: &[Route], candidates: impl Iterator<Item = usize>, parts: &[&str]) -> Option<(usize, Vec<(String, String)>)> {
    // a literal beats a parameter, the earlier part first: the score has a bit for each
    // literal, the first part the highest (paths past 128 parts compare on their first 128);
    // the same score: the route written first
    let mut best: Option<(usize, u128)> = None;
    for i in candidates {
        let r = &routes[i];
        if r.segs.len() != parts.len() {
            continue;
        }
        let mut score = 0u128;
        let mut fits = true;
        for (k, (s, p)) in r.segs.iter().zip(parts).enumerate() {
            match s {
                Seg::Lit(l) => {
                    if l != p {
                        fits = false;
                        break;
                    }
                    if k < 128 {
                        score |= 1u128 << (127 - k);
                    }
                }
                Seg::Param(_) => {}
            }
        }
        if fits && best.is_none_or(|(b, bs)| score > bs || (score == bs && i < b)) {
            best = Some((i, score));
        }
    }
    let (i, _) = best?;
    let params = routes[i]
        .segs
        .iter()
        .zip(parts)
        .filter_map(|(s, p)| match s {
            Seg::Param(n) => Some((n.to_string(), p.to_string())),
            Seg::Lit(_) => None,
        })
        .collect();
    Some((i, params))
}

/// A decoded path written back for a `Location` field: each part percent-encoded.
pub fn encode_path(path: &str) -> String {
    if path == "/" {
        return "/".into();
    }
    path.split('/').filter(|p| !p.is_empty()).map(|p| format!("/{}", phai_http::url::percent_encode(p))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROUTES: &[Route] = &[
        Route { segs: &[], file: "pages/index.phs", open: false },
        Route { segs: &[Seg::Lit("shop")], file: "pages/shop.phs", open: false },
        Route { segs: &[Seg::Lit("product"), Seg::Param("id")], file: "pages/product/[id].phs", open: false },
        Route { segs: &[Seg::Lit("product"), Seg::Lit("new")], file: "pages/product/new.phs", open: false },
        Route { segs: &[Seg::Param("cat"), Seg::Lit("all")], file: "pages/[cat]/all.phs", open: false },
        Route { segs: &[Seg::Lit("สินค้า")], file: "pages/สินค้า.phs", open: false },
    ];

    fn file(path: &str) -> Option<&'static str> {
        let p = decode_path(path)?;
        let a = find(ROUTES, &p);
        // the router finds the same as looking at every route
        assert_eq!(Router::new(ROUTES).find(&p), a, "{path}");
        a.map(|(i, _)| ROUTES[i].file)
    }

    #[test]
    fn names_beat_params() {
        assert_eq!(file("/"), Some("pages/index.phs"));
        assert_eq!(file("/shop"), Some("pages/shop.phs"));
        assert_eq!(file("/product/new"), Some("pages/product/new.phs"));
        assert_eq!(file("/product/42"), Some("pages/product/[id].phs"));
        assert_eq!(file("/product/all"), Some("pages/product/[id].phs"));
        assert_eq!(file("/x/all"), Some("pages/[cat]/all.phs"));
        assert_eq!(file("/Shop"), None);
        assert_eq!(file("/product"), None);
        let (_, p) = find(ROUTES, &decode_path("/product/%E0%B9%84%E0%B8%9C%E0%B9%88").unwrap()).unwrap();
        assert_eq!(p, vec![("id".to_string(), "ไผ่".to_string())]);
    }

    #[test]
    fn thai_urls_and_attacks() {
        assert_eq!(file("/%E0%B8%AA%E0%B8%B4%E0%B8%99%E0%B8%84%E0%B9%89%E0%B8%B2"), Some("pages/สินค้า.phs"));
        assert_eq!(file("/สินค้า"), Some("pages/สินค้า.phs"));
        for bad in ["/../etc/passwd", "/a/%2e%2e/b", "/a\\b", "/%5c", "/a%00b", "/%ff", "/./x", "x", "/a%0d%0ab"] {
            assert_eq!(decode_path(bad), None, "{bad}");
        }
        assert_eq!(decode_path("//shop//"), Some("/shop".into()));
        // decoded once: %252e stays %2e, a name, not ..
        assert_eq!(decode_path("/%252e%252e"), Some("/%2e%2e".into()));
        assert_eq!(encode_path("/สินค้า/a b"), "/%E0%B8%AA%E0%B8%B4%E0%B8%99%E0%B8%84%E0%B9%89%E0%B8%B2/a%20b");
    }

    #[test]
    fn many_routes_stay_fast() {
        // the time of a find must not grow with the routes: 50 against 5,000, timed in turns
        // under the same load, the best of 5 rounds each
        fn router(n: usize) -> Router {
            let names: Vec<&'static str> = (0..n).map(|i| &*Box::leak(format!("p{i}").into_boxed_str())).collect();
            let segs: Vec<&'static [Seg]> = names.iter().map(|n| &*Box::leak(vec![Seg::Lit(n)].into_boxed_slice())).collect();
            let routes: Vec<Route> = segs.iter().map(|s| Route { segs: s, file: "x", open: false }).collect();
            Router::new(Box::leak(routes.into_boxed_slice()))
        }
        let (small, big) = (router(50), router(5000));
        let paths: Vec<String> = (0..20_000).map(|i| format!("/p{}", i % 50)).collect();
        let time = |r: &Router| {
            let t = std::time::Instant::now();
            for p in &paths {
                assert!(r.find(p).is_some());
            }
            t.elapsed()
        };
        let (mut s, mut b) = (std::time::Duration::MAX, std::time::Duration::MAX);
        for _ in 0..5 {
            s = s.min(time(&small));
            b = b.min(time(&big));
        }
        assert!(big.find("/p4999").is_some_and(|(i, _)| i == 4999) && big.find("/p5000").is_none());
        assert!(b < s * 4, "50 routes {s:?}, 5,000 routes {b:?}: a find grows with the routes");
    }
}
