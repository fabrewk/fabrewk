//! The compact form of the reading commands for agents (formula 1f point 2): `--compact` gives, instead of the human
//! text or the JSON document, the document's schema on the first line, then one line per entry, its tag and its fields
//! in a fixed order, separated by tabs. The layout of each schema is declared here once, so the reference prints it
//! and a change of it is a change of the schema. A field is a bare text, or a JSON string when it is empty, holds a
//! control character, starts with `"` or is `-`; `-` is a value that is absent, null or an empty list; a list is its
//! items joined by commas, an item that holds a comma being a JSON string; a number or a boolean is written as JSON,
//! and an object as compact JSON. Texts a reading command shows a person (a reason, an about) are left out.

use serde_json::Value;

/// One kind of line: its tag, the path of the entries it is written for (`*` is each item of a list, the empty path the
/// document), and the paths of its fields from each entry (a path through `*` is a list, `.` is the entry itself).
pub type Line = (&'static str, &'static str, &'static [&'static str]);

/// The layout of every document a reading command gives, and of the refusals and usage errors any command gives.
pub const LAYOUTS: &[(&str, &[Line])] = &[
    (
        "fabrewk.status/7",
        &[
            ("record", "", &["record", "mode"]),
            ("problem", "problems/*", &["code", "path", "detail", "run"]),
            ("policy", "policy", &["digest", "pending"]),
            ("formula", "formula", &["approved", "unapproved"]),
            ("cut", "formula/cut", &["id", "reported", "at", "audit/verdict"]),
            ("stage", "stages/*", &["id", "state", "tasks/*/id"]),
            ("task", "stages/*/tasks/*", &["id", "state"]),
            ("waiting", "waiting/*", &["who", "what", "id", "since"]),
            ("local", "local", &["evidence", "tmp"]),
            ("skills", "skills/*", &["tool", "listed", "names/*", "shadows/*"]),
            ("detected", "host/values/*", &["name", "value", "how", "at", "why"]),
            ("limit", "host/limits/*", &["kind", "name", "value", "source", "detected", "declared"]),
            ("next", "next/*", &["."]),
        ],
    ),
    (
        "fabrewk.subject/4",
        &[
            ("subject", "", &["id", "subject", "state", "stage", "lang", "allowed/*"]),
            ("goal", "", &["goal"]),
            ("event", "events/*", &["seq", "kind", "actor", "at"]),
            ("shown", "shown", &["digest"]),
            ("accepting", "accepting", &["digest"]),
            ("halt", "halt", &["code", "reason"]),
            ("next", "next/*", &["."]),
        ],
    ),
    (
        "fabrewk.config/6",
        &[
            ("config", "", &["policy", "person", "backend", "tools/*"]),
            ("value", "values/*", &["key", "source", "from", "value"]),
            ("pending", "pending/*", &["key", "effect", "place"]),
            ("key", "keys/*", &["alias", "kind", "touch"]),
            ("machine", "machine/*", &["space", "name", "present", "how", "version", "path"]),
            ("extension", "extensions/*", &["name", "path", "digest"]),
            ("control", "controls/*", &["subject", "at", "guard", "control"]),
            ("residual", "residual/*", &["from", "risk"]),
            ("detected", "host/values/*", &["name", "value", "how", "at", "why"]),
            ("limit", "host/limits/*", &["kind", "name", "value", "source", "detected", "declared"]),
        ],
    ),
    (
        "fabrewk.assessment/1",
        &[
            ("assessment", "", &["digest", "plan/verdict", "plan/incomplete/*"]),
            ("reason", "plan/reasons/*", &["reason", "blocks", "path", "detail"]),
            ("effect", "plan/effects/*", &["kind", "file", "key", "count"]),
            ("file", "plan/files/*", &["path", "action"]),
            ("warning", "plan/warning", &["title"]),
            ("next", "plan/next/*", &["shell", "command", "text"]),
            ("apply", "apply/*", &["shell", "command"]),
        ],
    ),
    ("fabrewk.value/1", &[("value", "", &["key", "source", "from", "value"])]),
    (
        "fabrewk.check/4",
        &[
            ("check", "", &["errors", "warnings"]),
            ("finding", "findings/*", &["check", "severity", "code", "path", "detail", "run"]),
            ("skills", "skills/*", &["tool", "listed", "names/*", "shadows/*"]),
            ("detected", "host/values/*", &["name", "value", "how", "at", "why"]),
            ("limit", "host/limits/*", &["kind", "name", "value", "source", "detected", "declared"]),
        ],
    ),
    ("fabrewk.refused/1", &[("refused", "refusals/*", &["code", "path", "detail", "run"])]),
    ("fabrewk.usage/1", &[("usage", "", &["message", "run"])]),
    ("fabrewk.internal/1", &[("internal", "", &["path"])]),
];

/// The values at `path` from `v`, in order; a step that is not there gives none.
fn at<'a>(v: &'a Value, path: &str) -> Vec<&'a Value> {
    let mut found = vec![v];
    for step in path.split('/').filter(|s| !s.is_empty() && *s != ".") {
        found = found
            .into_iter()
            .flat_map(|v| {
                if step == "*" {
                    v.as_array().into_iter().flatten().collect()
                } else {
                    v.get(step).into_iter().collect::<Vec<_>>()
                }
            })
            .collect();
    }
    found
}

/// A character a reader of lines may break a line at, or that a terminal does not show as it is.
fn odd(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

/// A field, or an item of a list when `item`.
fn atom(v: &Value, item: bool) -> String {
    match v {
        Value::Null => "-".into(),
        Value::Array(a) if a.is_empty() => "-".into(),
        Value::Array(a) => a.iter().map(|v| atom(v, true)).collect::<Vec<_>>().join(","),
        Value::String(s)
            if !s.is_empty()
                && s != "-"
                && !s.starts_with('"')
                && !s.chars().any(odd)
                && !(item && s.contains(',')) =>
        {
            s.clone()
        }
        // JSON leaves some of them as they are: each is escaped, so that no reader breaks a line at it (F1F-2).
        other => other
            .to_string()
            .chars()
            .map(|c| if odd(c) { format!("\\u{:04x}", c as u32) } else { c.to_string() })
            .collect(),
    }
}

/// `doc` in its compact form, or `None` for a document of a schema with no layout.
pub fn render(doc: &Value) -> Option<String> {
    let (schema, lines) = LAYOUTS.iter().find(|(s, _)| doc["schema"] == *s)?;
    let mut out = format!("{schema}\n");
    for (tag, path, fields) in *lines {
        for entry in at(doc, path).into_iter().filter(|e| !e.is_null()) {
            let field = |f: &&str| match f.contains('*') {
                true => atom(&Value::Array(at(entry, f).into_iter().cloned().collect()), false),
                false => at(entry, f).first().map_or_else(|| "-".to_owned(), |v| atom(v, false)),
            };
            out += &format!("{tag}\t{}\n", fields.iter().map(field).collect::<Vec<_>>().join("\t"));
        }
    }
    Some(out)
}
