//! Big tool results leave the context: past the study's threshold, a result is saved as a
//! piece of the study and the model gets its head plus a reference it can read slices of.
//!
//! Deterministic in the content: the same result always gives the same text, so the cached
//! prompt prefix survives the rounds that re-send it.

/// How much of an offloaded result stays in the context.
pub const HEAD_CHARS: usize = 1500;

/// Tools whose results are never offloaded: explicit reads with their own slicing (offloading
/// them would loop), and the catalog, whose ceiling is deliberate.
pub const EXEMPT: &[&str] = &[
    "otw_catalog",
    "load_skill",
    "memory_read",
    "lab_notes_read",
    "lab_piece_read",
    "lab_run_result",
    "lab_table_read",
    "lab_study",
    "lab_action_schema",
];

/// True when this result goes to a piece.
pub fn wanted(name: &str, output: &str, is_error: bool, threshold: usize) -> bool {
    !is_error && output.len() > threshold && !EXEMPT.contains(&name)
}

/// The piece's name and whether the result is JSON.
pub fn piece_name(name: &str, tool_use_id: &str, output: &str) -> (String, bool) {
    let json = serde_json::from_str::<serde_json::Value>(output).is_ok();
    let id: String = tool_use_id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(48).collect();
    let ext = if json { "json" } else { "txt" };
    (format!("tool-{name}-{id}.{ext}"), json)
}

/// What the model, the feed and the transcript get in place of the result.
pub fn reference(output: &str, piece_id: uuid::Uuid, mime: &str) -> String {
    format!(
        "{}\n[full result: piece {piece_id}, {} chars, {mime}. Read it with lab_piece_read \
         {{piece_id, offset, limit}} or {{piece_id, pick, head}}.]",
        crate::agent::truncate_plain(output, HEAD_CHARS),
        output.chars().count()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_exemptions_and_a_stable_reference() {
        let big = "x".repeat(9000);
        assert!(wanted("otw_read", &big, false, 8000));
        assert!(!wanted("otw_read", &big, true, 8000), "an error stays as is");
        assert!(!wanted("otw_read", "small", false, 8000));
        assert!(!wanted("lab_piece_read", &big, false, 8000), "a read of a piece never loops");
        assert!(!wanted("otw_catalog", &big, false, 8000));
        let id = uuid::Uuid::nil();
        let r = reference(&big, id, "text/plain");
        assert_eq!(r, reference(&big, id, "text/plain"));
        assert!(r.starts_with(&"x".repeat(HEAD_CHARS)));
        assert!(r.contains("piece 00000000-0000-0000-0000-000000000000, 9000 chars"));
        assert!(r.len() < 1700);
        assert_eq!(piece_name("otw_read", "toolu_01/A", "{}"), ("tool-otw_read-toolu_01A.json".into(), true));
        assert_eq!(piece_name("x", "t", "plain").0, "tool-x-t.txt");
    }
}
