use phs_convert::ts::react::scan_components;
use phs_convert::ts::view::{convert_ejs, convert_handlebars};

#[test]
fn converts_ejs_and_handlebars_templates() {
    let ejs = convert_ejs("<h1><%= title %></h1><% if (ok) { %><%- rawHtml %><% } %>");
    assert_eq!(
        ejs.phs,
        "<h1><?= title ?></h1><?phs if (ok) { ?><?= raw(rawHtml) ?><?phs } ?>"
    );
    assert_eq!(ejs.spots.len(), 1);

    let hbs = convert_handlebars("{{#if user}}Hi {{name}}{{/if}}");
    assert_eq!(hbs.phs, "<?phs if user { ?>Hi <?= name ?><?phs } ?>");
    assert!(hbs.spots.is_empty());
}

#[test]
fn scans_react_tsx_components_and_hooks() {
    let tsx = r#"
export function UserCard({ name }: { name: string }) {
    const [open, setOpen] = useState(false);
    useEffect(() => {}, [open]);
    return <div className="card">{name}</div>;
}
"#;
    let comps = scan_components(tsx);
    assert_eq!(comps.len(), 1);
    assert_eq!(comps[0].name, "UserCard");
    assert_eq!(comps[0].hooks, vec!["useState", "useEffect"]);
}
