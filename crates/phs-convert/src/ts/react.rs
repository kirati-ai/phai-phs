//! React `.tsx` / `.jsx` component scanner for PHS-ท7 (convert-blueprint 10.7).
//!
//! Lists exported and local components (capitalized functions returning JSX), the hooks they use
//! (`useState`, `useEffect`, `useContext`...), and notes anything that needs manual Studio `.phf`
//! form design.

/// One React component discovered in a `.tsx`/`.jsx` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReactComponent {
    pub name: String,
    pub line: u32,
    pub hooks: Vec<String>,
    pub notes: Vec<String>,
}

/// Scans a `.tsx`/`.jsx` source file for React function components.
pub fn scan_components(src: &str) -> Vec<ReactComponent> {
    let mut comps = Vec::new();
    let lines: Vec<&str> = src.lines().collect();

    for (idx, &raw) in lines.iter().enumerate() {
        let t = raw.trim();
        let name = extract_component_name(t);
        let Some(name) = name else { continue };
        let mut hooks = Vec::new();
        let mut notes = Vec::new();

        // Look ahead inside the next ~40 lines for hooks or browser-only APIs.
        let end = (idx + 40).min(lines.len());
        let mut saw_jsx = false;
        for &l in &lines[idx..end] {
            if l.contains('<') && (l.contains("/>") || l.contains("</")) {
                saw_jsx = true;
            }
            for hook in ["useState", "useEffect", "useRef", "useMemo", "useCallback", "useContext", "useReducer"] {
                if l.contains(hook) && !hooks.iter().any(|h| h == hook) {
                    hooks.push(hook.to_string());
                }
            }
            if l.contains("dangerouslySetInnerHTML") && !notes.iter().any(|n: &String| n.contains("dangerously")) {
                notes.push("uses dangerouslySetInnerHTML".into());
            }
            if idx + 1 < end && l.trim() == "}" && saw_jsx {
                break;
            }
        }
        if saw_jsx {
            comps.push(ReactComponent {
                name,
                line: (idx + 1) as u32,
                hooks,
                notes,
            });
        }
    }
    comps
}

fn extract_component_name(line: &str) -> Option<String> {
    let s = line
        .strip_prefix("export default ")
        .or_else(|| line.strip_prefix("export "))
        .unwrap_or(line);
    let rest = if let Some(r) = s.strip_prefix("function ") {
        r
    } else if let Some(r) = s.strip_prefix("const ") {
        r
    } else {
        return None;
    };
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    let first = name.chars().next()?;
    if first.is_ascii_uppercase() {
        Some(name)
    } else {
        None
    }
}
