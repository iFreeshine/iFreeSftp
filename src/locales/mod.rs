use std::collections::HashMap;
use std::sync::OnceLock;

pub mod es;
pub mod ja;
pub mod ru;
pub mod zh_tw;

pub fn tr_for(lang: crate::i18n::Lang, zh: &str) -> Option<&'static str> {
    match lang {
        crate::i18n::Lang::ZhTw => zh_tw::tr(zh),
        crate::i18n::Lang::Ja => ja::tr(zh),
        crate::i18n::Lang::Ru => ru::tr(zh),
        crate::i18n::Lang::Es => es::tr(zh),
        _ => None,
    }
}

type ExternalMap =
    HashMap<&'static str, (Option<&'static str>, HashMap<&'static str, &'static str>)>;

static EXTERNAL: OnceLock<ExternalMap> = OnceLock::new();

pub fn external_get(code: &str, zh: &str) -> Option<&'static str> {
    external().get(code).and_then(|(_, m)| m.get(zh)).copied()
}

pub fn external_label(code: &str) -> Option<&'static str> {
    external().get(code).and_then(|(n, _)| *n)
}

pub fn external_codes() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = external().keys().copied().collect();
    v.sort_unstable();
    v
}

fn external() -> &'static ExternalMap {
    EXTERNAL.get_or_init(scan_external)
}

fn scan_external() -> ExternalMap {
    let mut out = HashMap::new();
    let dir = match std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.join("locales")))
    {
        Some(d) => d,
        None => return out,
    };
    let entries = match std::fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return out,
    };
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_file()
            || !p
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("toml"))
        {
            continue;
        }
        let stem = p
            .file_stem()
            .map(|s| &*Box::leak(s.to_string_lossy().into_owned().into_boxed_str()));
        let Some(text) = std::fs::read_to_string(&p).ok() else {
            continue;
        };
        let Some((code, name, pairs)) = parse_locale_toml(&text, stem) else {
            continue;
        };
        let pairs: HashMap<&'static str, &'static str> = pairs
            .into_iter()
            .map(|(k, v)| {
                (
                    &*Box::leak(k.into_boxed_str()),
                    &*Box::leak(v.into_boxed_str()),
                )
            })
            .collect();

        out.insert(code, (name, pairs));
    }
    out
}

struct Parsed {
    code: Option<String>,
    name: Option<String>,
    pairs: Vec<(String, String)>,
}

fn parse_locale_toml(
    text: &str,
    stem: Option<&'static str>,
) -> Option<(&'static str, Option<&'static str>, Vec<(String, String)>)> {
    let mut p = Parsed {
        code: None,
        name: None,
        pairs: Vec::new(),
    };
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with('[') {
            continue;
        }
        let Some(eq) = split_eq_outside_quotes(t) else {
            continue;
        };
        let (lhs, rhs) = (t[..eq].trim(), t[eq + 1..].trim());
        if lhs.starts_with('"') {

            if let (Some(k), Some(v)) = (parse_qstr(lhs), parse_qstr(rhs)) {
                p.pairs.push((k, v));
            }
        } else {

            let val = parse_qstr(rhs).or_else(|| {
                rhs.split_whitespace()
                    .next()
                    .map(|w| w.trim_end_matches(',').to_owned())
            });
            match lhs {
                "name" => p.name = val,
                "code" => p.code = val,
                _ => {}
            }
        }
    }
    if p.pairs.is_empty() {
        return None;
    }
    let code = match (p.code, stem) {

        (Some(c), _) => &*Box::leak(c.into_boxed_str()),
        (None, Some(s)) => s,
        (None, None) => return None,
    };
    Some((
        code,
        p.name.map(|n| &*Box::leak(n.into_boxed_str())),
        p.pairs,
    ))
}

fn split_eq_outside_quotes(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {

                i += 1;
                while i < b.len() {
                    match b[i] {
                        b'\\' => i += 2,
                        b'"' => {
                            i += 1;
                            break;
                        }
                        _ => i += 1,
                    }
                }
            }
            b'=' => return Some(i),
            _ => i += 1,
        }
    }
    None
}

fn parse_qstr(s: &str) -> Option<String> {
    let b = s.as_bytes();
    if b.first() != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut i = 1;
    while i < b.len() {
        match b[i] {
            b'\\' => {
                let n = *b.get(i + 1)?;
                out.push(match n {
                    b'n' => '\n',
                    b't' => '\t',
                    b'r' => '\r',
                    b'"' => '"',
                    b'\\' => '\\',
                    other => other as char,
                });
                i += 2;
            }
            b'"' => return Some(out),
            _ => {
                let l = utf8_len(b[i]);
                out.push_str(s.get(i..i + l)?);
                i += l;
            }
        }
    }
    None
}

fn utf8_len(b: u8) -> usize {
    match b {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        _ => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Option<(&'static str, Option<&'static str>, Vec<(String, String)>)> {
        parse_locale_toml(text, Some("de-DE"))
    }

    #[test]
    fn parses_meta_pairs_escapes_and_comments() {
        let (code, name, pairs) = parse(
            "# 社区语言包\n\
             [meta]\n\
             name = \"Deutsch\"   # 行尾注释\n\
             [translations]\n\
             \"设置\" = \"Einstellungen\"\n\
             \"重命名失败：{0}（{1}）\" = \"Umbenennen fehlgeschlagen: {0} ({1})\"\n\
             \"多行键\\n第二行\" = \"mehrzeilig\\nWert\"\n\
             \"带引号键\\\"x\\\"\" = \"quote\\\"in\\\"val\"\n",
        )
        .expect("valid pack");
        assert_eq!(code, "de-DE");
        assert_eq!(name, Some("Deutsch"));
        assert_eq!(pairs.len(), 4);
        assert_eq!(pairs[0], ("设置".into(), "Einstellungen".into()));
        assert_eq!(pairs[1].0, "重命名失败：{0}（{1}）");
        assert_eq!(pairs[2].0, "多行键\n第二行");
        assert_eq!(pairs[2].1, "mehrzeilig\nWert");
        assert_eq!(pairs[3].0, "带引号键\"x\"");
        assert_eq!(pairs[3].1, "quote\"in\"val");
    }

    #[test]
    fn bare_meta_values_and_stem_fallback() {
        let (code, name, pairs) = parse("name = Français\n\"打开\" = \"Ouvrir\"\n").unwrap();
        assert_eq!(name, Some("Français"));
        assert_eq!(code, "de-DE");
        assert_eq!(pairs.len(), 1);
    }

    #[test]
    fn empty_or_broken_pack_rejected() {
        assert!(parse("# 只有注释\n").is_none(), "无译文条目应拒绝");
        assert!(parse("name = \"X\"\n").is_none(), "只有 meta 应拒绝");
        assert!(parse("\"键\" = 缺引号值\n").is_none(), "值缺引号条目丢弃");
        assert!(
            parse("没有等号的行\n\"打开\" = \"O\"\n").is_some(),
            "坏行忽略不致命"
        );
    }

    #[test]
    fn key_containing_equals_splits_at_first_outside_quotes() {

        let (_, _, pairs) = parse("\"等=号键\" = \"Gleich\"\n").unwrap();
        assert_eq!(pairs[0], ("等=号键".into(), "Gleich".into()));
    }
}
