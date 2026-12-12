//! The server against what it must bear (docs/blueprint.md 6): run for real on a port, asked over
//! TCP with phai-http's own asking side.

use std::time::{Duration, Instant};

use phs::{Answer, Config, Reply, Request, Result, Route, Seg, Site};

static ROUTES: &[Route] = &[
    Route { segs: &[], file: "pages/index.phs" },
    Route { segs: &[Seg::Lit("big")], file: "pages/big.phs" },
    Route { segs: &[Seg::Lit("panic")], file: "pages/panic.phs" },
    Route { segs: &[Seg::Lit("slow")], file: "pages/slow.phs" },
    Route { segs: &[Seg::Lit("missing")], file: "pages/missing.phs" },
    Route { segs: &[Seg::Lit("p"), Seg::Param("id")], file: "pages/p/[id].phs" },
    Route { segs: &[Seg::Lit("buy")], file: "pages/buy.phs" },
    Route { segs: &[Seg::Lit("panic-late")], file: "pages/panic-late.phs" },
];

phs::form! {
    struct Buy { qty: u32 }
}

fn call(i: usize, req: &mut Request, _db: &(), ans: &mut Answer) -> Result<()> {
    match i {
        0 => ans.page(200, |out| {
            out.text("<p>")?;
            out.value("ไผ่ & <b>")?;
            out.text("</p>")
        }),
        1 => ans.page(200, |out| {
            for n in 0..10_000 {
                out.text("<tr><td>")?;
                out.value(&n)?;
                out.text("</td></tr>\n")?;
            }
            Ok(())
        }),
        2 => panic!("a page that fails"),
        3 => {
            std::thread::sleep(Duration::from_millis(req.query("ms").and_then(|m| m.parse().ok()).unwrap_or(3000)));
            ans.page(200, |out| out.text("slow"))
        }
        4 => Err(phs::not_found()),
        5 => {
            let id = req.param("id").to_string();
            ans.page(200, |out| out.value(&id))
        }
        6 => match req.method() {
            "POST" => match <Buy as phs::FromForm>::from_form(req) {
                Ok(b) => ans.reply(Reply::redirect(&format!("/p/{}", b.qty))),
                Err(e) => {
                    req.set_form_errors(e);
                    let msg = req.form_error("qty").unwrap_or("").to_string();
                    ans.page(422, |out| out.value(&msg))
                }
            },
            _ => ans.reply(Reply::status(405)),
        },
        7 => ans.page(200, |out| {
            for _ in 0..5000 {
                out.text("0123456789")?;
            }
            panic!("after the head went out")
        }),
        _ => Err(phs::not_found()),
    }
}

fn site() -> Site<()> {
    Site { name: "test", routes: ROUTES, call, open_db: || Ok(()) }
}

fn start(cfg: Config) -> (phs::Server, String) {
    let cfg = Config { listen: "127.0.0.1:0".into(), root: std::env::temp_dir(), ..cfg };
    let s = phs::serve(site(), cfg).unwrap();
    let addr = s.addr.to_string();
    (s, addr)
}

#[test]
fn pages_small_and_large() {
    let (s, a) = start(Config::default());
    let r = phai_http::get(&a, "/").unwrap();
    assert_eq!(r.status, 200);
    assert!(r.header("content-length").is_some());
    assert_eq!(r.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(String::from_utf8(r.body).unwrap(), "<p>ไผ่ &amp; &lt;b&gt;</p>");

    let r = phai_http::get(&a, "/big").unwrap();
    assert_eq!(r.header("transfer-encoding"), Some("chunked"));
    let body = String::from_utf8(r.body).unwrap();
    assert_eq!(body.lines().count(), 10_000);
    assert!(body.ends_with("<tr><td>9999</td></tr>\n"));

    let r = phai_http::send(&a, "HEAD", "/big", &[], &[]).unwrap();
    assert_eq!((r.status, r.body.len()), (200, 0));
    s.stop();
}

#[test]
fn urls() {
    let (s, a) = start(Config::default());
    let r = phai_http::get(&a, "/p/%E0%B9%84%E0%B8%9C%E0%B9%88").unwrap();
    assert_eq!(String::from_utf8(r.body).unwrap(), "ไผ่");
    assert_eq!(phai_http::get(&a, "/p/%3Cb%3E").map(|r| r.body).unwrap(), b"&lt;b&gt;");
    for (path, status) in [("/missing", 404), ("/nothing/here", 404), ("/../etc/passwd", 400), ("/%2e%2e/x", 400), ("/a%00", 400), ("/a%5cb", 400)] {
        assert_eq!(phai_http::get(&a, path).unwrap().status, status, "{path}");
    }
    let r = phai_http::get(&a, "/p/1/?x=1").unwrap();
    assert_eq!((r.status, r.header("location")), (308, Some("/p/1?x=1")));
    s.stop();
}

#[test]
fn a_page_that_panics_answers_500_and_the_rest_go_on() {
    let (s, a) = start(Config { threads: 2, ..Config::default() });
    for _ in 0..5 {
        let r = phai_http::get(&a, "/panic").unwrap();
        assert_eq!(r.status, 500);
        assert!(!String::from_utf8_lossy(&r.body).contains("a page that fails"), "the reason stays in the log, not on the page");
    }
    assert_eq!(phai_http::get(&a, "/").unwrap().status, 200);
    // after the head went out, the answer is cut short: the asker sees an error, not a page
    assert!(phai_http::get(&a, "/panic-late").is_err());
    assert_eq!(phai_http::get(&a, "/").unwrap().status, 200);
    s.stop();
}

#[test]
fn dev_shows_the_reason() {
    let (s, a) = start(Config { dev: true, ..Config::default() });
    let r = phai_http::get(&a, "/panic").unwrap();
    assert!(String::from_utf8_lossy(&r.body).contains("a page that fails"));
    let r = phai_http::get(&a, "/").unwrap();
    assert!(String::from_utf8_lossy(&r.body).ends_with("<script src=\"/__phs/dev.js\"></script>\n"));
    assert_eq!(phai_http::get(&a, "/__phs/id").unwrap().status, 200);
    s.stop();
    let (s, a) = start(Config::default());
    assert_eq!(phai_http::get(&a, "/__phs/id").unwrap().status, 404);
    s.stop();
}

#[test]
fn a_page_that_never_ends_is_cut_and_replaced() {
    let (s, a) = start(Config { threads: 1, page_limit: Duration::from_secs(1), ..Config::default() });
    let t = Instant::now();
    let r = phai_http::get(&a, "/slow?ms=4000").unwrap();
    assert_eq!(r.status, 503);
    assert!(t.elapsed() < Duration::from_secs(3), "{:?}", t.elapsed());
    // the one thread was stuck; a new one answers
    assert_eq!(phai_http::get(&a, "/").unwrap().status, 200);
    assert_eq!(s.replaced.load(std::sync::atomic::Ordering::SeqCst), 1);
    s.stop();
}

#[test]
fn a_full_queue_answers_503_at_once() {
    let (s, a) = start(Config { threads: 1, queue: 1, page_limit: Duration::from_secs(30), ..Config::default() });
    let a1 = a.clone();
    let a2 = a.clone();
    let busy = std::thread::spawn(move || phai_http::get(&a1, "/slow?ms=1500").map(|r| r.status));
    std::thread::sleep(Duration::from_millis(200));
    let queued = std::thread::spawn(move || phai_http::get(&a2, "/slow?ms=10").map(|r| r.status));
    std::thread::sleep(Duration::from_millis(200));
    let t = Instant::now();
    let r = phai_http::get(&a, "/").unwrap();
    assert_eq!(r.status, 503);
    assert!(t.elapsed() < Duration::from_millis(500));
    assert_eq!(busy.join().unwrap().unwrap(), 200);
    assert_eq!(queued.join().unwrap().unwrap(), 200);
    s.stop();
}

#[test]
fn forms_come_back_with_their_errors() {
    let (s, a) = start(Config::default());
    let form = [("Content-Type", "application/x-www-form-urlencoded")];
    let r = phai_http::send(&a, "POST", "/buy", &form, b"qty=%E0%B9%95").unwrap();
    assert_eq!((r.status, r.header("location")), (303, Some("/p/5")));
    let r = phai_http::send(&a, "POST", "/buy", &form, b"qty=abc").unwrap();
    assert_eq!(r.status, 422);
    assert_eq!(String::from_utf8(r.body).unwrap(), "ต้องเป็นจำนวนเต็มไม่ติดลบ");
    s.stop();
}

#[test]
fn many_requests_one_after_another_keep_nothing() {
    let (s, a) = start(Config { threads: 4, ..Config::default() });
    let t = Instant::now();
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let a = a.clone();
            std::thread::spawn(move || {
                for _ in 0..250 {
                    assert_eq!(phai_http::get(&a, "/").unwrap().status, 200);
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    let n = s.served.load(std::sync::atomic::Ordering::SeqCst);
    assert!(n >= 2000, "{n}");
    eprintln!("2000 requests from 8 askers in {:?} ({:.0}/s)", t.elapsed(), 2000.0 / t.elapsed().as_secs_f64());
    s.stop();
}
