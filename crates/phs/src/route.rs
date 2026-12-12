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
    let mut best: Option<(usize, Vec<bool>)> = None;
    for (i, r) in routes.iter().enumerate() {
        if r.segs.len() != parts.len() {
            continue;
        }
        let mut score = Vec::with_capacity(parts.len());
        let fits = r.segs.iter().zip(&parts).all(|(s, p)| match s {
            Seg::Lit(l) => {
                score.push(true);
                l == p
            }
            Seg::Param(_) => {
                score.push(false);
                true
            }
        });
        if fits && best.as_ref().is_none_or(|(_, b)| score > *b) {
            best = Some((i, score));
        }
    }
    let (i, _) = best?;
    let params = routes[i]
        .segs
        .iter()
        .zip(&parts)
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
        Route { segs: &[], file: "pages/index.phs" },
        Route { segs: &[Seg::Lit("shop")], file: "pages/shop.phs" },
        Route { segs: &[Seg::Lit("product"), Seg::Param("id")], file: "pages/product/[id].phs" },
        Route { segs: &[Seg::Lit("product"), Seg::Lit("new")], file: "pages/product/new.phs" },
        Route { segs: &[Seg::Param("cat"), Seg::Lit("all")], file: "pages/[cat]/all.phs" },
        Route { segs: &[Seg::Lit("สินค้า")], file: "pages/สินค้า.phs" },
    ];

    fn file(path: &str) -> Option<&'static str> {
        find(ROUTES, &decode_path(path)?).map(|(i, _)| ROUTES[i].file)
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
        let names: Vec<&'static str> = (0..5000).map(|i| &*Box::leak(format!("p{i}").into_boxed_str())).collect();
        let segs: Vec<&'static [Seg]> = names.iter().map(|n| &*Box::leak(vec![Seg::Lit(n)].into_boxed_slice())).collect();
        let routes: Vec<Route> = segs.iter().map(|s| Route { segs: s, file: "x" }).collect();
        let t = std::time::Instant::now();
        for _ in 0..1000 {
            assert!(find(&routes, "/p4999").is_some());
        }
        assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
    }
}
