use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
fn links(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut fence = None;
    let visible = text
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            if let Some((c, n)) = fence {
                if t.chars().take_while(|x| *x == c).count() >= n
                    && t.trim_end().trim_matches(c).is_empty()
                {
                    fence = None
                }
                return false;
            }
            if t.starts_with("~~~") || t.starts_with("```") {
                let c = t.chars().next().unwrap();
                fence = Some((c, t.chars().take_while(|x| *x == c).count()));
                return false;
            }
            true
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut rest = visible.as_str();
    while let Some(start) = rest.find("](") {
        rest = &rest[start + 2..];
        if let Some(end) = rest.find(')') {
            let raw = rest[..end].trim();
            let target = raw
                .strip_prefix('<')
                .and_then(|s| s.split_once('>'))
                .map(|pair| pair.0)
                .or_else(|| raw.split_whitespace().next())
                .unwrap_or("")
                .to_string();
            if !target.is_empty() {
                out.push(target)
            }
            rest = &rest[end + 1..]
        } else {
            break;
        }
    }
    out
}
fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}
fn anchors(text: &str) -> HashSet<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut out = HashSet::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let t = line.trim_start();
        let n = t.chars().take_while(|c| *c == '#').count();
        if n > 0 && n <= 6 && t.as_bytes().get(n) == Some(&b' ') {
            let base = slug(t[n..].trim().trim_end_matches('#').trim());
            let count = counts.entry(base.clone()).or_insert(0);
            out.insert(if *count == 0 {
                base
            } else {
                format!("{base}-{}", *count)
            });
            *count += 1;
        }
    }
    out
}
fn decode(s: &str) -> Result<String, String> {
    let b = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() {
                return Err("Bad escape".into());
            }
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).map_err(|_| "Bad escape")?;
            out.push(u8::from_str_radix(hex, 16).map_err(|_| "Bad escape")?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1
        }
    }
    String::from_utf8(out).map_err(|_| "Non-UTF8 path".into())
}
fn files(root: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            continue;
        }
        let path = entry.path();
        if kind.is_dir() {
            if entry.file_name() != ".git" && entry.file_name() != "target" {
                files(&path, out)?
            }
        } else if path.extension().is_some_and(|x| x == "md") {
            out.push(path)
        }
    }
    Ok(())
}
fn check(root: &Path) -> Result<Vec<String>, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let mut pages = vec![];
    files(&root, &mut pages)?;
    pages.sort();
    let mut issues = vec![];
    let mut checked = 0;
    for page in &pages {
        let text = fs::read_to_string(page).map_err(|e| e.to_string())?;
        for link in links(&text) {
            if link.contains(":") || link.starts_with("//") {
                continue;
            }
            checked += 1;
            let (path, fragment) = link.split_once('#').unwrap_or((&link, ""));
            let path = decode(path)?;
            let target = if path.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(path)
            };
            let target = if target.is_dir() {
                target.join("README.md")
            } else {
                target
            };
            let label = page.strip_prefix(&root).unwrap().display();
            match target.canonicalize() {
                Err(_) => issues.push(format!("{label}: missing {link}")),
                Ok(target) => {
                    if !target.starts_with(&root) {
                        issues.push(format!("{label}: outside supplied root: {link}"));
                        continue;
                    }
                    if !fragment.is_empty() && target.extension().is_some_and(|x| x == "md") {
                        let source = fs::read_to_string(&target).map_err(|e| e.to_string())?;
                        if !anchors(&source).contains(&decode(fragment)?) {
                            issues.push(format!("{label}: missing anchor {link}"));
                        }
                    }
                }
            }
        }
    }
    println!(
        "Scanned {} Markdown files and {checked} local links",
        pages.len()
    );
    Ok(issues)
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: markdown-link-health-map docs-directory");
        std::process::exit(2)
    }
    match check(Path::new(&args[1])) {
        Ok(issues) => {
            for issue in &issues {
                println!("{issue}")
            }
            println!("Issues: {}", issues.len());
            if !issues.is_empty() {
                std::process::exit(1)
            }
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parsing() {
        assert_eq!(
            links("[a](notes.md#hello) [web](https://example.test)"),
            vec!["notes.md#hello", "https://example.test"]
        );
        let a = anchors("# Hello, World!\n# Hello, World!\n```\n# hidden\n```");
        assert!(a.contains("hello-world"));
        assert!(a.contains("hello-world-1"));
        assert!(!a.contains("hidden"));
        assert_eq!(decode("a%20b.md").unwrap(), "a b.md");
        assert!(decode("%ZZ").is_err());
    }
}

#[test]
fn review_cases() {
    assert_eq!(links("~~~\n[x](gone)\n~~~\n[a](<a b.md>)"), vec!["a b.md"]);
    assert!(decode("a%2").is_err());
}
