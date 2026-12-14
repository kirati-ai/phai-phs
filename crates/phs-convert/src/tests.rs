use super::ast::*;
use super::*;

fn p(src: &str) -> Vec<Stmt> {
    match parse::parse(src) {
        Ok(s) => s,
        Err(e) => panic!("{e}\n{src}"),
    }
}

fn e(code: &str) -> Expr {
    match &p(&format!("<?php {code};"))[0].s {
        S::Expr(x) => x.clone(),
        other => panic!("{other:?}"),
    }
}

fn bin(op: &'static str, l: Expr, r: Expr) -> Expr {
    Expr::Binary { op, l: Box::new(l), r: Box::new(r) }
}

fn v(n: &str) -> Expr {
    Expr::Var(n.into())
}

fn int(n: &str) -> Expr {
    Expr::Int(n.into())
}

/// PHP's order of operators, as PHP reads them.
#[test]
fn the_order_of_operators() {
    assert_eq!(e("$a + $b * $c"), bin("+", v("a"), bin("*", v("b"), v("c"))));
    assert_eq!(e("$a . $b + $c"), bin(".", v("a"), bin("+", v("b"), v("c"))), "PHP 8: + before .");
    assert_eq!(e("-2 ** 2"), Expr::Unary { op: "-", e: Box::new(bin("**", int("2"), int("2"))) });
    assert_eq!(e("2 ** 3 ** 2"), bin("**", int("2"), bin("**", int("3"), int("2"))));
    assert_eq!(e("$a ?? $b ?? $c"), bin("??", v("a"), bin("??", v("b"), v("c"))));
    // !$a = f(): the assignment first
    let Expr::Unary { op: "!", e: inner } = e("!$a = f()") else { panic!() };
    assert!(matches!(*inner, Expr::Assign { op: "=", .. }));
    assert!(matches!(e("$a && $b = 1"), Expr::Binary { op: "&&", .. }));
    assert!(matches!(e("$x = $a and $b"), Expr::Binary { op: "and", .. }), "and is below =");
    assert!(matches!(e("!$a instanceof B"), Expr::Unary { op: "!", .. }));
    assert!(matches!(e("$a ?: $b"), Expr::Ternary { then: None, .. }));
    let Expr::Ternary { then: Some(t), .. } = e("$a ? $b : $c") else { panic!() };
    assert_eq!(*t, v("b"));
    assert!(matches!(e("$a = &$b"), Expr::AssignRef { .. }));
    assert!(matches!(e("$a ??= []"), Expr::Assign { op: "??=", .. }));
    assert!(matches!(e("(int) $a['x'] + 1"), Expr::Binary { op: "+", .. }));
    assert!(matches!(e("$i++ + ++$j"), Expr::Binary { op: "+", .. }));
    assert!(matches!(e("[$a, [, $b]] = $pair"), Expr::Assign { .. }));
    assert!(matches!(e("list(, $b) = $pair"), Expr::Assign { .. }));
}

#[test]
fn values_and_what_follows_them() {
    assert!(matches!(e("\\Phai\\Core\\View\\View::partial('x', ['a' => 1])"), Expr::StaticCall { .. }));
    assert!(matches!(e("$this->db?->one($sql, [...$p, 'k' => &$v])"), Expr::MethodCall { nullsafe: true, .. }));
    assert!(matches!(e("static::$cache[$k] ??= new static()"), Expr::Assign { .. }));
    assert!(matches!(e("Foo::class"), Expr::ClassConst { .. }));
    assert!(matches!(e("strlen(...)"), Expr::CallableRef(_)));
    assert!(matches!(e("f(name: 1, ...$rest)"), Expr::Call { .. }));
    assert!(matches!(e("(new Foo)->bar()"), Expr::MethodCall { .. }));
    assert!(matches!(e("new $this->classes['x']($a)"), Expr::New { .. }));
    assert!(matches!(e("new class($a) extends B implements C { public function f() {} }"), Expr::NewClass { .. }));
    assert!(matches!(e("fn($v) => number_format((float) $v, 2)"), Expr::ArrowFn { .. }));
    assert!(matches!(e("static function () use (&$x, $y): ?int { return 1; }"), Expr::Closure { is_static: true, .. }));
    assert!(matches!(e("match (true) { $a < 1, $a > 9 => 'out', default => 'in', }"), Expr::Match { .. }));
    assert!(matches!(e("isset($a['b'], $c)"), Expr::Isset(_)));
    assert!(matches!(e("ARRAY(1, 2)"), Expr::Array { short: false, .. }), "keywords in any case");
    assert!(matches!(e("$q->list"), Expr::Prop { .. }), "a keyword as a property's name");
    assert!(matches!(e("$$name"), Expr::VarVar(_)));
    assert!(matches!(e("$password .= $str{rand(0, $max - 1)}"), Expr::Assign { .. }), "PHP 7: $s{{i}}");
    p("<?php if ($a) { echo 1; } switch ($b) { } for (;;) { } foreach ($c as $d) { } while ($e) { }");
    assert!(matches!(e("$obj->{$name}()"), Expr::MethodCall { .. }));
    assert!(matches!(e("die('x')"), Expr::Exit(Some(_))));
    assert!(matches!(e("require dirname(__DIR__) . '/src/bootstrap.php'"), Expr::Include { .. }));
    assert!(matches!(e("throw new \\RuntimeException('x')"), Expr::Throw(_)));
    let Expr::Interp(parts) = e("\"a {$b['c']} ${d} $e->f\"") else { panic!() };
    assert!(matches!(&parts[1], Part::Expr(Expr::Index { .. })));
    assert_eq!(parts[3], Part::Expr(v("d")));
    assert!(matches!(&parts[5], Part::Expr(Expr::Prop { .. })));
}

#[test]
fn declarations() {
    let s = p(r#"<?php
declare(strict_types=1);
namespace Phai\Core\Db;
use InvalidArgumentException;
use Phai\Core\{App, Lang as L, function url};
#[Attribute(Attribute::TARGET_CLASS)]
final class Db extends Base implements A, B
{
    use Helper, Other { Helper::x insteadof Other; y as protected z; }
    public const int MAX = 5, MIN = 1;
    public readonly PDO $pdo;
    private int $txDepth = 0;
    protected static ?array $cache = null, $more;
    public function __construct(private readonly array $config, int|string &...$rest) { parent::__construct(); }
    abstract protected function list(): static;
    public static function print(?Foo $x = null): (A&B)|null { return null; }
}
interface I extends J, K { public function f(): void; }
trait T { public function g() {} }
enum Status: string implements HasLabel { case Open = 'O'; case Closed = 'C'; public function label(): string { return $this->value; } }
abstract class Base {}
function &helper(array $a = [], callable ...$f): ?array { static $n = 0, $m; global $db; return $a; }
const X = 1;
"#);
    let classes: Vec<&Class> = s.iter().filter_map(|x| if let S::Class(c) = &x.s { Some(c) } else { None }).collect();
    assert_eq!(classes.len(), 5);
    let db = classes[0];
    assert_eq!((db.name.as_str(), db.mods.clone(), db.attrs[0].name.as_str()), ("Db", vec!["final".to_string()], "Attribute"));
    assert_eq!(db.members.len(), 8);
    let Member::Method { func, .. } = &db.members[5] else { panic!("{:?}", db.members[5]) };
    assert_eq!(func.params[0].promote, vec!["private", "readonly"]);
    assert!(func.params[1].variadic && func.params[1].by_ref);
    assert_eq!(func.params[1].ty.as_deref(), Some("int|string"));
    let Member::Method { func, .. } = &db.members[7] else { panic!() };
    assert_eq!(func.ret.as_deref(), Some("(A&B)|null"));
    assert_eq!(classes[3].kind, ClassKind::Enum);
    let S::Use { items, .. } = &s[3].s else { panic!() };
    assert_eq!(items[1].name, "Phai\\Core\\Lang");
    assert_eq!(items[1].alias.as_deref(), Some("L"));
    assert_eq!(items[2].kind, UseKind::Function);
}

/// A template: HTML with `<?= ?>` and `if (): endif;`, as PHP's views are written.
#[test]
fn a_template() {
    let s = p("<?php\n$num = fn ($v) => number_format((float) $v, 2);\n?>\n<div class=\"x\">\n    <a href=\"<?= e(url('/billings')) ?>\">back</a>\n    <?php if ($canCancel && $head['bl_status'] === 'O'): ?>\n        <button>x</button>\n    <?php elseif ($x): ?>y<?php else: ?>z\n    <?php endif ?>\n    <?php foreach ($lines as $i => $line): ?><td><?= $line['a'] ?></td><?php endforeach; ?>\n    <?php switch ($k): ?>\n    <?php case 1: ?>one<?php break; ?>\n    <?php default: ?>other\n    <?php endswitch ?>\n</div>\n");
    assert!(matches!(s[0].s, S::Expr(Expr::Assign { .. })));
    assert!(s.iter().any(|x| matches!(&x.s, S::If { elifs, els: Some(_), .. } if elifs.len() == 1)));
    assert!(s.iter().any(|x| matches!(&x.s, S::Foreach { key: Some(_), .. })));
    assert!(s.iter().any(|x| matches!(&x.s, S::Switch { cases, .. } if cases.len() == 2)));
    let echo = s.iter().find(|x| matches!(x.s, S::Echo(_))).unwrap();
    assert_eq!(echo.line, 5, "lines kept");
    // statements of every kind
    p("<?php\ntry { f(); } catch (A|B $e) { g(); } catch (\\Throwable) { } finally { h(); }\nfor ($i = 0, $j = 1; $i < 3; $i++, $j--): endfor;\nfor (;;) { break 2; }\ndo { continue; } while (false);\nwhile ($x): endwhile;\nswitch ($a) { case 1; case 2: echo 1; break; default: }\nif ($a) echo 1; else if ($b) echo 2; else { echo 3; }\nunset($a['b'], $c);\nlabel:\ngoto label;\necho 1, 2 ?>\n");
}

#[test]
fn what_cannot_be_read_is_said_with_its_line() {
    let err = parse::parse("<?php\n$a = 1;\n$b = (2;\n").unwrap_err();
    assert_eq!(err.line, 3, "{err}");
    assert!(parse::parse("<?php class A { public function f() {").is_err());
    assert!(parse::parse("<?php if ($a): echo 1;").is_err());
    // nested deeper than real code: said, not a crash, from a thread of a small stack
    let deep = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let parens = format!("<?php $a = {}1{};", "(".repeat(100_000), ")".repeat(100_000));
            let blocks = format!("<?php {}{}", "if ($a) {".repeat(50_000), "}".repeat(50_000));
            let arrays = format!("<?php $a = {}{};", "[".repeat(100_000), "]".repeat(100_000));
            let string = format!("<?php $a = \"{}$b{}\";", "{$x[".repeat(3_000), "]}".repeat(3_000));
            [parens, blocks, arrays, string].map(|s| parse::parse(&s).map(|_| ()).unwrap_err().msg)
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(deep[..3].iter().all(|m| m.contains("nested")), "{deep:?}");
    assert!(!deep[3].is_empty(), "a string nested in itself: said");
    // as deep as real code goes, read
    p(&format!("<?php {}$a = {}1{};{}", "if ($a) {".repeat(60), "(".repeat(60), ")".repeat(60), "}".repeat(60)));
    p(&format!("<?php $a = {}1{};", "(".repeat(100), ")".repeat(100)));
}

/// What the converter cannot make by itself is found, with its line.
#[test]
fn what_is_hard_is_found() {
    let dir = std::env::temp_dir().join(format!("phs-convert-hard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("vendor/x")).unwrap();
    // what code.rs writes and runs is not said: extract (the usual ways), global, include $page,
    // new $class, ->$p, ->$m(), compact('a'); what it cannot is
    std::fs::write(dir.join("a.php"), "<?php\n$x = 1;\neval($code);\n$$name = 2;\nextract($row);\n$f();\nglobal $db;\ninclude $page;\ninclude __DIR__ . '/b.php';\n$o = new $class();\n$o->$p = 1;\n$o->$m();\n$c = compact('x');\nextract($row, EXTR_PREFIX_ALL, 'r');\n$d = compact($names);\n").unwrap();
    std::fs::write(dir.join("vendor/x/skip.php"), "<?php this is not read").unwrap();
    // TIS-620: "ไทย" in Windows-874
    std::fs::write(dir.join("t.php"), [b"<p>".as_slice(), &[0xe4, 0xb7, 0xc2], b"</p>"].concat()).unwrap();
    let r = read_site(&dir, None, false);
    assert_eq!(r.files.len(), 2, "vendor left out");
    let a = &r.files[0];
    let lines: Vec<u32> = a.hard.iter().map(|h| h.line).collect();
    assert_eq!(lines, vec![3, 4, 14, 15], "only what is not converted: {:?}", a.hard);
    assert_eq!(a.hard[0].code, "eval($code);", "the code shown with it");
    let t = &r.files[1];
    assert!(t.tis620 && t.template && t.error.is_none());
    assert_eq!(text_of(&[0xe4, 0xb7, 0xc2]).0, "ไทย");
    assert_eq!(r.platform, platform::Platform::Pure);
    let _ = std::fs::remove_dir_all(dir);
}

/// A real site read whole: PHS_CONVERT_SITE=folder (Phai ERP, a Yii site) - every file read, none
/// with an error. Not run unless the folder is given.
#[test]
fn a_real_site_reads_whole() {
    let Ok(site) = std::env::var("PHS_CONVERT_SITE") else { return };
    let with_vendor = std::env::var("PHS_CONVERT_VENDOR").is_ok();
    for root in site.split(';') {
        let r = read_site(Path::new(root), None, with_vendor);
        let bad: Vec<String> = r.files.iter().filter_map(|f| f.error.as_ref().map(|e| format!("{}: {e}", f.path.display()))).collect();
        eprintln!("{root}: {} ({:?}), {} files, {} lines, {} read, {} hard", r.platform.title(), r.why, r.files.len(), r.lines(), r.read_ok(), r.files.iter().map(|f| f.hard.len()).sum::<usize>());
        // what is hard, by kind, the most first
        let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
        for h in r.files.iter().flat_map(|f| f.hard.iter()) {
            *kinds.entry(h.what.split(':').next().unwrap_or("").to_string()).or_default() += 1;
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
        for (k, n) in kinds.iter().take(12) {
            eprintln!("  {n:>5} {k}");
        }
        for b in bad.iter().take(30) {
            eprintln!("  {b}");
        }
        assert!(bad.is_empty(), "{} of {} files not read", bad.len(), r.files.len());
    }
}

/// A command-line script's `#!/usr/bin/env php`: skipped as PHP's CLI skips it (never sent out),
/// the lines after it keep their numbers, and the file's `use` lines are in force for all of it,
/// so named arguments find the constructor they name (Phai ERP's bin/phai, 2026-12-14).
#[test]
fn a_scripts_first_line_is_skipped_and_its_names_hold() {
    let bin = "#!/usr/bin/env php\n<?php\n\ndeclare(strict_types=1);\nuse P\\I\\In;\nswitch ($a) {\n    case 'x':\n        $in = new In(\n            p: 2, h: 'y',\n        );\n}\n";
    let st = parse::parse(bin).unwrap();
    assert!(!format!("{st:?}").contains("usr/bin"), "the #! line is not the page's: {st:?}");
    assert!(lex::lex(bin).unwrap().iter().any(|t| t.line == 8), "lines keep their numbers");
    let a = "<?php\nnamespace P\\I;\nfinal class In {\n    public function __construct(\n        #[L(max: 2)]\n        public string $h = 'x',\n        public int $p = 1,\n    ) {}\n}\n";
    let files = vec![("src/In.php".to_string(), parse::parse(a).unwrap()), ("bin/x".to_string(), st)];
    let src: std::collections::HashMap<String, String> = [("src/In.php".to_string(), a.to_string()), ("bin/x".to_string(), bin.to_string())].into();
    let out = code::write(&files, &src);
    assert!(out.spots.is_empty(), "{:?}", out.spots);
    let x = &out.files.iter().find(|(p, _)| p.contains("bin")).unwrap().1;
    assert!(!x.contains("usr/bin"), "{x}");
}
