//! The view writer (phs_blueprint พ4 ก3): each PHP template written as a `.phs`, each value where it
//! lands as phs build reads it.

use super::*;
use crate::parse::parse;

/// The site every test's view belongs to: `e()` escapes, `View::partial` renders `views/`.
const SITE: &str = r#"<?php
function e($v): string { return htmlspecialchars((string) $v, ENT_QUOTES, 'UTF-8'); }
function t(string $k): string { return $k; }
function asset(string $p): string { return '/' . $p . '?v=1'; }
class View {
    public static function partial(string $template, array $data = []): string {
        return self::render_file(PHAI_ROOT . "/views/{$template}.php", $data);
    }
}
"#;

fn site() -> SiteIndex {
    let mut s = SiteIndex::default();
    s.learn(&parse(SITE).expect("the site reads"));
    s.public.insert("js/app.js".into());
    s
}

fn part(php: &str) -> Written {
    write(&parse(php).expect("the view reads"), php, Kind::Part, &site())
}

fn phs(php: &str) -> String {
    let w = part(php);
    w.phs.unwrap_or_else(|| panic!("not written: {:?}", w.cannot))
}

/// PHP's functions rt keeps itself (preg_replace, ob_get_clean) are called by name; one that
/// writes into its argument (preg_match's `$m`) is still for a person to look at.
#[test]
fn rt_s_own_functions_are_called_by_name() {
    let p = phs("<p><?= preg_replace('/\\D/', '', $tax) ?></p>");
    assert!(p.contains("phs::php::rt::fcall(\"preg_replace\", &mut [") && !p.contains("f::todo"), "{p}");
    let w = part("<?php if (preg_match('/^a/', $x, $m)): ?><b>a</b><?php endif ?>");
    assert!(format!("{:?}", w.look).contains("preg_match"), "{:?}", w.look);
}

#[test]
fn the_site_is_learned() {
    let s = site();
    assert!(s.escapes.contains("e"), "{:?}", s.escapes);
    assert!(s.functions.contains("t") && s.functions.contains("asset"));
    assert_eq!(s.renderers.get(&("View".into(), "partial".into())).map(String::as_str), Some("views"));
}

#[test]
fn values_where_they_land() {
    // text: e() is what ภาษาไผ่ does by itself
    let p = phs("<p><?= e($name) ?></p>");
    assert!(p.contains("<?phs let name = part.at(\"name\"); ?>"), "{p}");
    assert!(p.contains("<p><?= name ?></p>"), "{p}");
    // an attribute: e() too
    assert!(phs("<a title=\"<?= e($tt) ?>\">x</a>").contains("title=\"<?= tt ?>\""));
    // a part of an address, rawurlencode'd by PHP: ภาษาไผ่ encodes it the same way
    let p = phs("<a href=\"/p?id=<?= rawurlencode($id) ?>\">x</a>");
    assert!(p.contains("href=\"/p?id=<?= id ?>\""), "{p}");
    // a number in a script: as JSON; json_encode is what ภาษาไผ่ does there
    let p = phs("<script>var n = <?= (int) $n ?>; var d = <?= json_encode($d) ?>;</script>");
    assert!(p.contains("var d = <?= d ?>;"), "{p}");
    // unknown text: sent as PHP sent it, and said
    let w = part("<div><?= $html ?></div>");
    assert!(w.phs.as_deref().unwrap().contains("<?raw f::raw(&html) ?>"), "{:?}", w.phs);
    assert_eq!(w.look.len(), 1, "{:?}", w.look);
    // in an attribute ภาษาไผ่ escapes it: said, since PHP did not
    let w = part("<div class=\"<?= $cls ?>\"></div>");
    assert!(w.phs.as_deref().unwrap().contains("class=\"<?= cls ?>\""));
    assert_eq!(w.look.len(), 1, "{:?}", w.look);
    // escaped by a closure of the view, in an attribute: read back, then escaped again
    let p = phs("<?php $T = fn ($k) => e(t($k)); ?><b title=\"<?= $T('x') ?>\"><?= $T('y') ?></b>");
    assert!(p.contains("title=\"<?= f::htmlspecialchars_decode(&[T.call(&[v(\"x\")]).page()]) ?>\""), "{p}");
}

#[test]
fn html_chosen_by_a_condition() {
    let p = phs("<option value=\"1\"<?= $on ? ' selected' : '' ?>>a</option>");
    assert!(p.contains("<option value=\"1\"<?phs if on.truthy() { ?> selected<?phs } ?>>"), "{p}");
    // a closure that writes attributes: its body where it is called
    let p = phs("<?php $tip = fn (string $l) => ' title=\"' . e($l) . '\"'; ?><button<?= $tip(t('x')) ?>>b</button>");
    assert!(p.contains("<button<?phs let l_1 = app::t_(&[v(\"x\")]).page(); ?> title=\"<?= l_1 ?>\">b</button>"), "{p}");
    // a concatenation: each piece where it lands
    let p = phs("<svg><?php foreach ($ps as $p) { echo '<circle cx=\"' . $p . '\"/>'; } ?></svg>");
    assert!(p.contains("<circle cx=\"<?= p ?>\"/>"), "{p}");
}

#[test]
fn parts_layouts_and_files() {
    let p = phs("<div><?= View::partial('doc/head', ['a' => 1]) ?></div>");
    assert!(p.contains("<?part \"doc__head\" arr([(Some(v(\"a\")), v(1))]) ?>"), "{p}");
    assert!(part("<div><?= View::partial('doc/head') ?></div>").parts.contains("doc__head"));
    let l = "<html><body><?= $content ?></body></html>";
    let w = write(&parse(l).unwrap(), l, Kind::Layout, &site());
    assert_eq!(w.phs.as_deref(), Some("<html><body><?slot ?></body></html>"));
    // a file of the site's public folder: its address with its version
    let p = phs("<script src=\"<?= e(asset('js/app.js')) ?>\"></script>");
    assert!(p.contains("<script src=\"<?= BUILD.asset(\"/js/app.js\") ?>\"></script>"), "{p}");
    // a file that is not there stays the site's call, which phs build refuses in <script src>
    assert!(part("<script src=\"<?= e(asset('js/gone.js')) ?>\"></script>").phs.is_none());
}

#[test]
fn what_a_page_cannot_do_is_said_with_its_line() {
    for (php, why) in [
        ("<?php $s = ''; $s .= 'x'; ?>", "`.=`"),
        ("<?php for ($i = 0; $i < 3; $i++) { echo $i; } ?>", "for"),
        ("<?php $a['k'] = 1; ?>", "ช่องของ array"),
        ("<div style=\"width: <?= $w ?>px\"></div>", "style"),
        ("<a onclick=\"go(<?= $id ?>)\">x</a>", "on..."),
        ("<input <?= $attrs ?>>", "attribute"),
        ("<script>var s = '<?= e($s) ?>';</script>", "JSON"),
    ] {
        let w = part(php);
        assert!(w.phs.is_none(), "{php}: {:?}", w.phs);
        assert!(w.cannot.iter().any(|c| c.what.contains(why)), "{php}: {:?}", w.cannot);
    }
    // the line of each
    let w = part("<p>\n<?php\n$x .= 'a';\n?>");
    assert_eq!(w.cannot.first().map(|c| c.line), Some(3), "{:?}", w.cannot);
}

#[test]
fn each_branch_starts_where_the_if_stood() {
    // after the then-branch's `<a href="`, the else-branch is in text again
    let p = phs("<?php if ($a): ?><b><?= e($x) ?></b><?php else: ?><i><?= e($y) ?></i><?php endif ?>");
    assert!(p.contains("<b><?= x ?></b>") && p.contains("<i><?= y ?></i>"), "{p}");
}

#[test]
fn copies_only_where_a_value_is_kept() {
    assert_eq!(tidy("x.clone().at(v(\"a\"))"), "x.at(v(\"a\"))");
    assert_eq!(tidy("<?= x.clone() ?>"), "<?= x ?>");
    assert_eq!(tidy("<?raw f::raw(&x.clone()) ?>"), "<?raw f::raw(&x) ?>");
    assert_eq!(tidy("a.same(&b.clone())"), "a.same(&b)");
    assert_eq!(tidy("x.clone().or(v(1))"), "x.clone().or(v(1))");
    assert_eq!(tidy("arr([(None, x.clone())])"), "arr([(None, x.clone())])");
    assert_eq!(tidy("v(\"a.clone().b \\\" x.clone().y\")"), "v(\"a.clone().b \\\" x.clone().y\")");
}

#[test]
fn php_functions_are_found_where_they_are() {
    assert_eq!(phs::php::f::rust_path("strlen").as_deref(), Some("f::strlen"));
    assert_eq!(phs::php::f::rust_path("ADDCSLASHES").as_deref(), Some("text::addcslashes"));
    assert_eq!(phs::php::f::rust_path("sha1").as_deref(), Some("hash::sha1_fn"));
    assert!(phs::php::f::throws("array_map") && phs::php::f::throws("intdiv") && !phs::php::f::throws("strlen"));
    assert!(phs::php::f::rust_path("no_such_function").is_none());
}
