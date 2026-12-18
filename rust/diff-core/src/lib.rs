use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

const MAX: u64 = 9_007_199_254_740_991;
const MISMATCH: &str = "Full file content does not match provider patch";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    path: String,
    previous_path: Option<String>,
    change: String,
    patch: Option<String>,
    #[serde(default)]
    too_large: bool,
    #[serde(default)]
    collapsed: bool,
    #[serde(default)]
    binary: bool,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    HunkHeader,
    Context,
    Removed,
    Added,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row<'a> {
    kind: Kind,
    text: &'a str,
    hunk_index: usize,
    commentable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    old_line: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    new_line: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<&'static str>,
}

impl<'a> Row<'a> {
    fn new(
        kind: Kind,
        text: &'a str,
        hunk_index: usize,
        old_line: Option<u64>,
        new_line: Option<u64>,
    ) -> Self {
        Self {
            kind,
            text,
            hunk_index,
            old_line,
            new_line,
            commentable: kind != Kind::HunkHeader,
            source: None,
        }
    }
}

fn header(text: &str) -> Result<([u64; 2], [u64; 2]), &'static str> {
    const MALFORMED: &str = "Malformed hunk header";
    let ranges = text.strip_prefix("@@ -").ok_or(MALFORMED)?;
    let (ranges, suffix) = ranges.split_once(" @@").ok_or(MALFORMED)?;
    if suffix.contains(['\u{2028}', '\u{2029}']) {
        return Err(MALFORMED);
    }
    let (old, new) = ranges.split_once(" +").ok_or(MALFORMED)?;
    fn range(value: &str) -> [&str; 2] {
        let (start, count) = value.split_once(',').unwrap_or((value, "1"));
        [start, count]
    }
    let [old_start, old_count] = range(old);
    let [new_start, new_count] = range(new);
    if [old_start, old_count, new_start, new_count]
        .iter()
        .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err(MALFORMED);
    }
    let number = |part: &str| {
        part.parse::<u64>()
            .ok()
            .filter(|&n| n <= MAX)
            .ok_or("Hunk line number exceeds safe integer range")
    };
    Ok((
        [number(old_start)?, number(new_start)?],
        [number(old_count)?, number(new_count)?],
    ))
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn parse(patch: &str) -> Result<Vec<Row<'_>>, &'static str> {
    let mut rows = Vec::new();
    let mut start = [0, 0];
    let mut expected = [0, 0];
    let mut seen = [0, 0];
    let mut end: Option<[u64; 2]> = None;
    let mut hunks = 0;
    for line in patch.split('\n') {
        if line.starts_with("@@") {
            if end.is_some() && seen != expected {
                return Err("Hunk line counts do not match its header");
            }
            (start, expected) = header(line)?;
            if (0..2).any(|i| expected[i] > 0 && start[i] == 0) {
                return Err("Non-empty hunk ranges must start at a positive line");
            }
            if end.is_some_and(|prev| (0..2).any(|i| start[i] < prev[i])) {
                return Err("Hunks overlap or are out of order");
            }
            let ends = [start[0] + expected[0], start[1] + expected[1]];
            if ends.into_iter().any(|n| n > MAX) {
                return Err("Hunk range exceeds safe integer range");
            }
            end = Some(ends);
            seen = [0, 0];
            rows.push(Row::new(Kind::HunkHeader, line, hunks, None, None));
            hunks += 1;
        } else if end.is_some() && !line.starts_with("\\ No newline at end of file") {
            if seen == expected {
                if line.is_empty() {
                    continue;
                }
                return Err("Unexpected content after hunk line counts were satisfied");
            }
            let (kind, sides) = match line.as_bytes().first() {
                Some(b' ') => (Kind::Context, [true, true]),
                Some(b'-') => (Kind::Removed, [true, false]),
                Some(b'+') => (Kind::Added, [false, true]),
                _ => return Err("Malformed hunk body line"),
            };
            rows.push(Row::new(
                kind,
                &line[1..],
                hunks - 1,
                sides[0].then_some(start[0] + seen[0]),
                sides[1].then_some(start[1] + seen[1]),
            ));
            for i in 0..2 {
                seen[i] += u64::from(sides[i]);
            }
            if (0..2).any(|i| seen[i] > expected[i]) {
                return Err("Hunk contains more lines than declared");
            }
        }
    }
    if hunks == 0 {
        return Err("Patch contains no unified diff hunks");
    }
    if seen != expected {
        return Err("Hunk line counts do not match its header");
    }
    Ok(rows)
}

fn lines(text: &str) -> Vec<&str> {
    let mut parts: Vec<_> = text.split('\n').collect();
    if parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

fn expand<'a>(rows: Vec<Row<'a>>, contents: [&'a str; 2]) -> Option<Vec<Row<'a>>> {
    let full = contents.map(lines);
    let mut out = Vec::new();
    let mut next = [1, 1];
    let mut hunk = 0;
    let gap = |out: &mut Vec<Row<'a>>, next: &mut [u64; 2], end: [u64; 2], hunk| {
        let count = end[0].checked_sub(next[0])?;
        if end[1].checked_sub(next[1])? != count
            || (0..2).any(|i| end[i] > full[i].len() as u64 + 1)
        {
            return None;
        }
        for offset in 0..count {
            let text = full[0][(next[0] + offset - 1) as usize];
            if text != full[1][(next[1] + offset - 1) as usize] {
                return None;
            }
            let mut row = Row::new(
                Kind::Context,
                text,
                hunk,
                Some(next[0] + offset),
                Some(next[1] + offset),
            );
            row.source = Some("full-file");
            out.push(row);
        }
        *next = end;
        Some(())
    };
    for row in rows {
        if row.kind == Kind::HunkHeader {
            hunk = row.hunk_index;
            let (start, count) = header(row.text).ok()?;
            gap(
                &mut out,
                &mut next,
                [
                    start[0] + u64::from(count[0] == 0),
                    start[1] + u64::from(count[1] == 0),
                ],
                hunk,
            )?;
        } else {
            for (i, line) in [row.old_line, row.new_line].into_iter().enumerate() {
                if let Some(line) = line {
                    if line != next[i]
                        || full[i].get(usize::try_from(line - 1).ok()?) != Some(&row.text)
                    {
                        return None;
                    }
                    next[i] += 1;
                }
            }
        }
        out.push(row);
    }
    gap(
        &mut out,
        &mut next,
        [full[0].len() as u64 + 1, full[1].len() as u64 + 1],
        hunk,
    )?;
    Some(out)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Parsed<'a> {
    path: &'a str,
    change: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    previous_path: Option<&'a str>,
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
    rows: &'a [Row<'a>],
}

fn parsed(file: File, contents: Option<[Option<&str>; 2]>) -> serde_json::Result<String> {
    let patch = file.patch.as_deref().unwrap_or_default();
    let binary = patch
        .split(['\n', '\r', '\u{2028}', '\u{2029}'])
        .any(|s| s.starts_with("Binary files ") || s.starts_with("GIT binary patch"));
    let unavailable = if file.too_large {
        Some("too-large")
    } else if file.collapsed {
        Some("collapsed")
    } else if file.binary || binary {
        Some("binary")
    } else if patch.is_empty() {
        Some("missing")
    } else {
        None
    };
    let encode = |status, reason, rows: &[Row<'_>]| {
        serde_json::to_string(&Parsed {
            path: &file.path,
            change: &file.change,
            previous_path: file.previous_path.as_deref(),
            status,
            reason,
            rows,
        })
    };
    if let Some(reason) = unavailable {
        return encode("unavailable", Some(reason), &[]);
    }
    let normal = normalize(patch);
    let rows = match parse(&normal) {
        Ok(rows) => rows,
        Err(reason) => return encode("invalid", Some(reason), &[]),
    };
    if let Some([old, new]) = contents {
        let old = old.or_else(|| (file.change == "added").then_some(""));
        let new = new.or_else(|| (file.change == "removed").then_some(""));
        if let (Some(old), Some(new)) = (old, new) {
            let normalized = [normalize(old), normalize(new)];
            return match expand(rows, [&normalized[0], &normalized[1]]) {
                Some(rows) => encode("available", None, &rows),
                None => encode("invalid", Some(MISMATCH), &[]),
            };
        }
    }
    encode("available", None, &rows)
}

fn anchor(data: &Value, github: bool) -> Option<Value> {
    let row = &data["row"];
    if row["commentable"].as_bool() != Some(true) {
        return None;
    }
    let field = |key: &str| data[key].as_str().filter(|s| !s.is_empty());
    let number = |key: &str| {
        row[key]
            .as_f64()
            .filter(|n| *n >= 1.0 && *n <= MAX as f64 && n.fract() == 0.0)
            .map(|n| n as u64)
    };
    let kind = row["kind"].as_str()?;
    if github {
        let (line, side) = match kind {
            "added" | "context" => (number("newLine")?, "RIGHT"),
            "removed" => (number("oldLine")?, "LEFT"),
            _ => return None,
        };
        Some(
            json!({"provider":"github","path":field("path")?,"commitSha":field("commitSha")?,"line":line,"side":side}),
        )
    } else {
        let mut result = json!({"provider":"gitlab","oldPath":field("oldPath")?,"newPath":field("newPath")?,
            "baseSha":field("baseSha")?,"startSha":field("startSha")?,"headSha":field("headSha")?});
        if !matches!(kind, "context" | "removed" | "added") {
            return None;
        }
        if kind != "added" {
            result["oldLine"] = json!(number("oldLine")?);
        }
        if kind != "removed" {
            result["newLine"] = json!(number("newLine")?);
        }
        Some(result)
    }
}

/// JSON wire adapter, also callable without a WebAssembly runtime.
pub fn run_diff_json(operation: &str, input_json: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|error| error.to_string())?;
    let decode = |file| serde_json::from_value(file).map_err(|error| error.to_string());
    match operation {
        "parse" => parsed(decode(value)?, None),
        "expand" => parsed(
            decode(value["file"].clone())?,
            Some([value["oldContent"].as_str(), value["newContent"].as_str()]),
        ),
        "github" => serde_json::to_string(&anchor(&value, true)),
        "gitlab" => serde_json::to_string(&anchor(&value, false)),
        _ => return Err(format!("Unknown diff operation: {operation}")),
    }
    .map_err(|error| error.to_string())
}

#[wasm_bindgen]
pub fn run_diff(operation: &str, input_json: &str) -> Result<String, JsValue> {
    run_diff_json(operation, input_json).map_err(|error| JsValue::from_str(&error))
}
