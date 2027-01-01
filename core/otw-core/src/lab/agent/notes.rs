//! Markdown to Editor JSON and back, over the node set the Editor's StarterKit writes, and the
//! section edits of a study's `Notes` page.
//!
//! The Editor stores a ProseMirror document (`{"type": "doc", "content": [...]}`). The agent
//! reads and writes markdown; this is the bridge. Supported: headings 1 to 3, paragraphs,
//! bullet and ordered lists (one level), code blocks, blockquotes, horizontal rules, hard
//! breaks, and the marks bold, italic, code and link. Any other node reads as its text.
//! A section edit replaces or extends the nodes under one H2 and leaves every other node of
//! the page as it is, so what the user wrote elsewhere keeps its formatting.

use serde_json::{json, Value};

/// The sections of a study's notes, in page order: (tool key, heading).
pub const SECTIONS: &[(&str, &str)] = &[
    ("goal", "Goal"),
    ("plan", "Plan"),
    ("decisions", "Decisions"),
    ("progress", "Progress"),
    ("findings", "Findings"),
    ("open", "Open questions"),
];

/// The heading of a section key.
pub fn heading_of(key: &str) -> Option<&'static str> {
    SECTIONS.iter().find(|(k, _)| *k == key).map(|(_, h)| *h)
}

/// The page a study's notes start from: every section, empty but the goal, written as plain
/// text (what the user typed is not markdown).
pub fn template(goal: &str) -> Value {
    let mut md = String::new();
    for (_, title) in SECTIONS {
        md.push_str(&format!("## {title}\n\n"));
    }
    let doc = md_to_doc(&md);
    if goal.trim().is_empty() {
        return doc;
    }
    write_section_plain(&doc, heading_of("goal").unwrap_or("Goal"), goal)
}

/// Plain text as paragraphs: a blank line starts a new one, a line break stays one; nothing
/// in it is read as markdown.
pub fn plain_blocks(text: &str) -> Vec<Value> {
    text.trim()
        .split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut content = Vec::new();
            for (k, line) in p.lines().enumerate() {
                if k > 0 {
                    content.push(json!({ "type": "hardBreak" }));
                }
                if !line.is_empty() {
                    content.push(text_node(line, &[]));
                }
            }
            json!({ "type": "paragraph", "content": content })
        })
        .collect()
}

/// Replace the section `heading` with `text` as plain text ([`plain_blocks`]).
pub fn write_section_plain(doc: &Value, heading: &str, text: &str) -> Value {
    write_blocks(doc, heading, plain_blocks(text), false)
}

// ── Markdown to doc ──────────────────────────────────────────────────────────

fn text_node(text: &str, marks: &[Value]) -> Value {
    if marks.is_empty() {
        json!({ "type": "text", "text": text })
    } else {
        json!({ "type": "text", "text": text, "marks": marks })
    }
}

/// Inline markdown to text nodes: `**bold**`, `*italic*` / `_italic_`, `` `code` ``,
/// `[text](url)`. Unclosed markers stay as written.
fn inline(src: &str) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let mut plain = String::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let flush = |plain: &mut String, out: &mut Vec<Value>| {
        if !plain.is_empty() {
            out.push(text_node(plain, &[]));
            plain.clear();
        }
    };
    let find = |from: usize, pat: &[char]| -> Option<usize> {
        (from..chars.len().saturating_sub(pat.len() - 1)).find(|&j| chars[j..j + pat.len()] == *pat)
    };
    while i < chars.len() {
        let c = chars[i];
        if c == '`' {
            if let Some(end) = find(i + 1, &['`']) {
                flush(&mut plain, &mut out);
                let t: String = chars[i + 1..end].iter().collect();
                if !t.is_empty() {
                    out.push(text_node(&t, &[json!({ "type": "code" })]));
                }
                i = end + 1;
                continue;
            }
        }
        if c == '*' && chars.get(i + 1) == Some(&'*') {
            if let Some(end) = find(i + 2, &['*', '*']) {
                let t: String = chars[i + 2..end].iter().collect();
                if !t.is_empty() {
                    flush(&mut plain, &mut out);
                    out.push(text_node(&t, &[json!({ "type": "bold" })]));
                    i = end + 2;
                    continue;
                }
            }
        }
        // `_` follows the CommonMark intraword rule: an opener is not preceded by a letter or
        // a digit, a closer is not followed by one, so `big_down` and `signal_scan` stay words.
        let word = |j: usize| chars.get(j).is_some_and(|x| x.is_alphanumeric());
        let opens = c == '*' || (c == '_' && (i == 0 || !word(i - 1)));
        if opens && chars.get(i + 1).is_some_and(|n| !n.is_whitespace()) {
            let end = if c == '_' {
                (i + 1..chars.len()).find(|&j| chars[j] == '_' && !word(j + 1) && j > i + 1 && !chars[j - 1].is_whitespace())
            } else {
                find(i + 1, &[c])
            };
            if let Some(end) = end {
                let t: String = chars[i + 1..end].iter().collect();
                if !t.is_empty() && !t.ends_with(' ') {
                    flush(&mut plain, &mut out);
                    out.push(text_node(&t, &[json!({ "type": "italic" })]));
                    i = end + 1;
                    continue;
                }
            }
        }
        if c == '[' {
            if let Some(close) = find(i + 1, &[']']) {
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(end) = find(close + 2, &[')']) {
                        let label: String = chars[i + 1..close].iter().collect();
                        let href: String = chars[close + 2..end].iter().collect();
                        if !label.is_empty() && !href.trim().is_empty() {
                            flush(&mut plain, &mut out);
                            out.push(text_node(&label, &[json!({ "type": "link", "attrs": { "href": href.trim() } })]));
                            i = end + 1;
                            continue;
                        }
                    }
                }
            }
        }
        plain.push(c);
        i += 1;
    }
    flush(&mut plain, &mut out);
    out
}

/// Lines of one paragraph: inline content with a hard break between lines.
fn paragraph(lines: &[&str]) -> Value {
    let mut content: Vec<Value> = Vec::new();
    for (n, l) in lines.iter().enumerate() {
        if n > 0 {
            content.push(json!({ "type": "hardBreak" }));
        }
        content.extend(inline(l.trim()));
    }
    if content.is_empty() {
        json!({ "type": "paragraph" })
    } else {
        json!({ "type": "paragraph", "content": content })
    }
}

fn list_marker(line: &str) -> Option<(bool, &str)> {
    let t = line.trim_start();
    if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("+ ")) {
        return Some((false, rest));
    }
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && digits <= 9 {
        let rest = &t[digits..];
        if let Some(r) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some((true, r));
        }
    }
    None
}

/// Markdown to an Editor document.
pub fn md_to_doc(md: &str) -> Value {
    json!({ "type": "doc", "content": md_blocks(md) })
}

/// Markdown to the block nodes of a document.
pub fn md_blocks(md: &str) -> Vec<Value> {
    let lines: Vec<&str> = md.lines().collect();
    let mut out: Vec<Value> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim();
        if t.is_empty() {
            i += 1;
            continue;
        }
        if let Some(lang) = t.strip_prefix("```") {
            let mut body: Vec<&str> = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                body.push(lines[i]);
                i += 1;
            }
            i += 1; // the closing fence (or the end)
            let text = body.join("\n");
            let lang = lang.trim();
            let mut node = json!({ "type": "codeBlock", "attrs": { "language": if lang.is_empty() { Value::Null } else { json!(lang) } } });
            if !text.is_empty() {
                node["content"] = json!([text_node(&text, &[])]);
            }
            out.push(node);
            continue;
        }
        let hashes = t.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && t[hashes..].starts_with(' ') {
            let level = hashes.min(3);
            let text = t[hashes..].trim();
            let mut node = json!({ "type": "heading", "attrs": { "level": level } });
            let content = inline(text);
            if !content.is_empty() {
                node["content"] = json!(content);
            }
            out.push(node);
            i += 1;
            continue;
        }
        if t == "---" || t == "***" || t == "___" {
            out.push(json!({ "type": "horizontalRule" }));
            i += 1;
            continue;
        }
        if t.starts_with('>') {
            let mut quoted: Vec<String> = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                let q = lines[i].trim_start().trim_start_matches('>');
                quoted.push(q.strip_prefix(' ').unwrap_or(q).to_string());
                i += 1;
            }
            out.push(json!({ "type": "blockquote", "content": md_blocks(&quoted.join("\n")) }));
            continue;
        }
        if let Some((ordered, _)) = list_marker(line) {
            let mut items: Vec<Value> = Vec::new();
            while i < lines.len() {
                match list_marker(lines[i]) {
                    Some((o, rest)) if o == ordered => {
                        items.push(json!({ "type": "listItem", "content": [paragraph(&[rest])] }));
                        i += 1;
                    }
                    // A continuation line (indented, not a new item) joins the last item.
                    None if !lines[i].trim().is_empty() && lines[i].starts_with("  ") => {
                        if let Some(last) = items.last_mut() {
                            if let Some(p) = last["content"][0]["content"].as_array_mut() {
                                p.push(json!({ "type": "hardBreak" }));
                                p.extend(inline(lines[i].trim()));
                            }
                        }
                        i += 1;
                    }
                    _ => break,
                }
            }
            let node = if ordered {
                json!({ "type": "orderedList", "attrs": { "start": 1 }, "content": items })
            } else {
                json!({ "type": "bulletList", "content": items })
            };
            out.push(node);
            continue;
        }
        let mut para: Vec<&str> = Vec::new();
        while i < lines.len() {
            let l = lines[i];
            let lt = l.trim();
            if lt.is_empty()
                || lt.starts_with("```")
                || lt.starts_with('>')
                || list_marker(l).is_some()
                || (lt.starts_with('#') && lt.trim_start_matches('#').starts_with(' '))
            {
                break;
            }
            para.push(l);
            i += 1;
        }
        out.push(paragraph(&para));
    }
    out
}

// ── Doc to markdown ──────────────────────────────────────────────────────────

/// The plain text of any node.
pub fn text_of(node: &Value) -> String {
    match node.get("type").and_then(Value::as_str) {
        Some("text") => node.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
        Some("hardBreak") => "\n".to_string(),
        _ => node
            .get("content")
            .and_then(Value::as_array)
            .map(|c| c.iter().map(text_of).collect::<Vec<_>>().join(""))
            .unwrap_or_default(),
    }
}

fn inline_md(nodes: &[Value]) -> String {
    let mut out = String::new();
    for n in nodes {
        match n.get("type").and_then(Value::as_str) {
            Some("text") => {
                let mut t = n.get("text").and_then(Value::as_str).unwrap_or("").to_string();
                let marks: Vec<&Value> = n.get("marks").and_then(Value::as_array).map(|m| m.iter().collect()).unwrap_or_default();
                for m in &marks {
                    match m.get("type").and_then(Value::as_str) {
                        Some("code") => t = format!("`{t}`"),
                        Some("bold") => t = format!("**{t}**"),
                        Some("italic") => t = format!("*{t}*"),
                        _ => {}
                    }
                }
                if let Some(href) = marks
                    .iter()
                    .find(|m| m.get("type").and_then(Value::as_str) == Some("link"))
                    .and_then(|m| m.pointer("/attrs/href"))
                    .and_then(Value::as_str)
                {
                    t = format!("[{t}]({href})");
                }
                out.push_str(&t);
            }
            Some("hardBreak") => out.push('\n'),
            _ => out.push_str(&text_of(n)),
        }
    }
    out
}

fn children(node: &Value) -> &[Value] {
    node.get("content").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// One block node as markdown, without the blank line that separates blocks.
fn block_md(node: &Value) -> String {
    match node.get("type").and_then(Value::as_str) {
        Some("heading") => {
            let level = node.pointer("/attrs/level").and_then(Value::as_u64).unwrap_or(1).clamp(1, 6) as usize;
            format!("{} {}", "#".repeat(level), inline_md(children(node)))
        }
        Some("paragraph") => inline_md(children(node)),
        Some("codeBlock") => {
            let lang = node.pointer("/attrs/language").and_then(Value::as_str).unwrap_or("");
            format!("```{lang}\n{}\n```", text_of(node))
        }
        Some("blockquote") => children(node)
            .iter()
            .map(block_md)
            .collect::<Vec<_>>()
            .join("\n\n")
            .lines()
            .map(|l| format!("> {l}"))
            .collect::<Vec<_>>()
            .join("\n"),
        Some(kind @ ("bulletList" | "orderedList")) => children(node)
            .iter()
            .enumerate()
            .map(|(n, item)| {
                let body = children(item).iter().map(block_md).collect::<Vec<_>>().join("\n").replace('\n', "\n  ");
                if kind == "orderedList" { format!("{}. {body}", n + 1) } else { format!("- {body}") }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Some("horizontalRule") => "---".to_string(),
        _ => text_of(node),
    }
}

/// Block nodes as markdown.
pub fn blocks_md(nodes: &[Value]) -> String {
    nodes.iter().map(block_md).filter(|b| !b.trim().is_empty()).collect::<Vec<_>>().join("\n\n")
}

/// An Editor document as markdown (an empty or missing document is empty text).
pub fn doc_to_md(doc: &Value) -> String {
    blocks_md(children(doc))
}

// ── Sections ─────────────────────────────────────────────────────────────────

fn is_h2_or_above(node: &Value) -> bool {
    node.get("type").and_then(Value::as_str) == Some("heading")
        && node.pointer("/attrs/level").and_then(Value::as_u64).unwrap_or(1) <= 2
}

/// The node range `[start, end)` under the H2 titled `heading` (start is the heading).
fn section_range(nodes: &[Value], heading: &str) -> Option<(usize, usize)> {
    let start = nodes.iter().position(|n| {
        n.get("type").and_then(Value::as_str) == Some("heading")
            && n.pointer("/attrs/level").and_then(Value::as_u64) == Some(2)
            && text_of(n).trim().eq_ignore_ascii_case(heading)
    })?;
    let end = nodes[start + 1..].iter().position(is_h2_or_above).map_or(nodes.len(), |p| start + 1 + p);
    Some((start, end))
}

/// The markdown under one section, `None` when the page has no such heading.
pub fn read_section(doc: &Value, heading: &str) -> Option<String> {
    let nodes = children(doc);
    let (start, end) = section_range(nodes, heading)?;
    Some(blocks_md(&nodes[start + 1..end]))
}

/// Replace or extend the section `heading` with `md`, creating it at the end when missing.
/// Every node outside the section is kept as it was.
pub fn write_section(doc: &Value, heading: &str, md: &str, append: bool) -> Value {
    write_blocks(doc, heading, md_blocks(md), append)
}

fn write_blocks(doc: &Value, heading: &str, new: Vec<Value>, append: bool) -> Value {
    let mut nodes: Vec<Value> = children(doc).to_vec();
    match section_range(&nodes, heading) {
        Some((start, end)) => {
            if append {
                nodes.splice(end..end, new);
            } else {
                nodes.splice(start + 1..end, new);
            }
        }
        None => {
            nodes.push(json!({ "type": "heading", "attrs": { "level": 2 }, "content": [text_node(heading, &[])] }));
            nodes.extend(new);
        }
    }
    let mut out = if doc.is_object() { doc.clone() } else { json!({ "type": "doc" }) };
    out["type"] = json!("doc");
    out["content"] = json!(nodes);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_round_trips_on_the_subset() {
        let md = "# Title\n\nA **bold** and *italic* word, `code` and [a link](https://example.com).\nNext line\n\n## Plan\n\n- one\n- two\n\n1. first\n2. second\n\n> quoted\n\n```python\nprint(1)\n```\n\n---";
        let doc = md_to_doc(md);
        assert_eq!(doc_to_md(&doc), md);
        assert_eq!(doc["content"][1]["content"][1]["marks"][0]["type"], "bold");
        assert_eq!(doc["content"][1]["content"][7]["marks"][0]["attrs"]["href"], "https://example.com");
        assert_eq!(doc["content"][1]["content"][9]["type"], "hardBreak");
        assert_eq!(doc["content"][4]["type"], "orderedList");
        assert_eq!(doc["content"][6]["attrs"]["language"], "python");
    }

    #[test]
    fn snake_case_words_are_never_italic_and_the_goal_is_plain_text() {
        let line = "Run big_down, then signal_scan and lab_run_action_batch.";
        let doc = md_to_doc(line);
        let nodes = doc["content"][0]["content"].as_array().unwrap();
        assert_eq!(nodes.len(), 1, "{nodes:?}");
        assert!(nodes[0].get("marks").is_none());
        assert_eq!(doc_to_md(&doc), line);
        // A real emphasis still reads as one.
        let doc = md_to_doc("a _word_ here");
        assert_eq!(doc["content"][0]["content"][1]["marks"][0]["type"], "italic");
        // The goal keeps every character as typed, markdown or not.
        let goal = "Test big_down, then signal_scan and lab_run_action_batch with *stars* and `ticks`";
        let doc = template(goal);
        let para = &doc["content"][1];
        assert_eq!(para["type"], "paragraph");
        assert_eq!(para["content"][0]["text"], goal);
        assert!(para["content"][0].get("marks").is_none());
    }

    #[test]
    fn a_section_edit_leaves_the_rest_alone() {
        let doc = template("Is BTC volatility mean reverting?");
        // Something the user added by hand, with a node the converter does not know.
        let mut doc = write_section(&doc, "Findings", "user finding", false);
        doc["content"].as_array_mut().unwrap().push(json!({ "type": "table", "content": [{ "type": "text", "text": "cells" }] }));
        let before_findings = read_section(&doc, "Findings").unwrap();
        let doc2 = write_section(&doc, "Plan", "- load data\n- run stats", false);
        assert_eq!(read_section(&doc2, "Plan").unwrap(), "- load data\n- run stats");
        assert_eq!(read_section(&doc2, "Findings").unwrap(), before_findings);
        assert_eq!(read_section(&doc2, "Goal").unwrap(), "Is BTC volatility mean reverting?");
        // The unknown node is kept as a node, and reads as its text.
        assert!(doc2["content"].as_array().unwrap().iter().any(|n| n["type"] == "table"));
        let doc3 = write_section(&doc2, "Plan", "- check gaps", true);
        assert_eq!(read_section(&doc3, "Plan").unwrap(), "- load data\n- run stats\n\n- check gaps");
        let doc4 = write_section(&doc3, "Extra", "new", false);
        assert_eq!(read_section(&doc4, "Extra").unwrap(), "new");
    }

    #[test]
    fn unknown_nodes_read_as_text() {
        let doc = json!({ "type": "doc", "content": [
            { "type": "image", "attrs": { "src": "x" } },
            { "type": "mystery", "content": [{ "type": "text", "text": "kept text" }] }
        ]});
        assert_eq!(doc_to_md(&doc), "kept text");
        assert_eq!(doc_to_md(&Value::Null), "");
    }
}
