//! Lab: research studies over the app's existing tools. The HTTP side is `crate::lab_api`,
//! the rows are `otw_store::lab`.

pub mod actions;
pub mod agent;
pub mod batch;
pub mod compute;
pub mod envelope;
pub mod figure;
pub mod links;
pub mod prepare;
pub mod refs;
pub mod report;
pub mod sandbox;
pub mod sandbox_guard;
pub mod scope;
pub mod templates;
pub mod texts;
pub mod verdict;
pub mod view;

/// Longest study code.
pub const CODE_MAX: usize = 24;

/// Fold the accented Latin letters a title is likely to carry to their base letter, so
/// "Étude volatilité" reads `etude-volatilite`, not `tude-volatilit`.
fn fold(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'ç' | 'Ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => 'i',
        'ñ' | 'Ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' => 'y',
        _ => c,
    }
}

/// The code a title asks for: lowercase a-z, 0-9 and single dashes, at most [`CODE_MAX`]
/// characters. A title with nothing usable gives `study`.
pub fn code_base(title: &str) -> String {
    let folded: String = title.chars().map(fold).collect();
    let slug = crate::agent::slugify(&folded);
    let cut: String = slug.chars().take(CODE_MAX).collect();
    let cut = cut.trim_end_matches('-');
    if cut.is_empty() { "study".to_string() } else { cut.to_string() }
}

/// The first free code for `base` among `taken`: the base itself, else `base-2`, `base-3`,
/// the base shortened so the suffix still fits in [`CODE_MAX`].
pub fn free_code(base: &str, taken: &[String]) -> String {
    if !taken.iter().any(|t| t == base) {
        return base.to_string();
    }
    (2u32..)
        .map(|n| {
            let suffix = format!("-{n}");
            let head: String = base.chars().take(CODE_MAX - suffix.len()).collect();
            format!("{}{suffix}", head.trim_end_matches('-'))
        })
        .find(|c| !taken.iter().any(|t| t == c))
        .expect("an unbounded range always holds a free code")
}

/// A title without its copy suffix (` (copy)`, ` (copy 3)`), so a copy of a copy counts on.
pub fn copy_base(title: &str) -> &str {
    let t = title.trim_end();
    if let Some(head) = t.strip_suffix(" (copy)") {
        return head;
    }
    if let Some(open) = t.rfind(" (copy ") {
        let n = &t[open + " (copy ".len()..];
        if let Some(digits) = n.strip_suffix(')') {
            if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                return &t[..open];
            }
        }
    }
    t
}

/// The first free copy title of `base` among `taken`: ` (copy)`, then ` (copy 2)`, ` (copy 3)`.
pub fn copy_title(base: &str, taken: &[String]) -> String {
    let first = format!("{base} (copy)");
    if !taken.iter().any(|t| *t == first) {
        return first;
    }
    (2u32..)
        .map(|n| format!("{base} (copy {n})"))
        .find(|c| !taken.iter().any(|t| t == c))
        .expect("an unbounded range always holds a free title")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_gets_the_next_free_suffix() {
        assert_eq!(copy_base("Vol (copy)"), "Vol");
        assert_eq!(copy_base("Vol (copy 12)"), "Vol");
        assert_eq!(copy_base("Vol (copy x)"), "Vol (copy x)");
        assert_eq!(copy_base("Vol"), "Vol");
        let taken = vec!["Vol".to_string(), "Vol (copy)".to_string()];
        assert_eq!(copy_title("Vol", &taken), "Vol (copy 2)");
        assert_eq!(copy_title("Vol", &taken[..1]), "Vol (copy)");
    }

    #[test]
    fn codes_are_short_ascii_slugs() {
        assert_eq!(code_base("Étude volatilité BTC"), "etude-volatilite-btc");
        assert_eq!(code_base("  ***  "), "study");
        assert_eq!(code_base("A very long research title about pairs"), "a-very-long-research-tit");
        assert!(code_base("Momentum vs mean reversion, crypto").len() <= CODE_MAX);
        assert!(!code_base("abcdefghijklmnopqrstuvw xyz").ends_with('-'));
    }

    #[test]
    fn a_taken_code_gets_the_next_free_suffix() {
        let taken = vec!["btc".to_string(), "btc-2".to_string()];
        assert_eq!(free_code("btc", &taken), "btc-3");
        assert_eq!(free_code("eth", &taken), "eth");
        let long = "a".repeat(CODE_MAX);
        let next = free_code(&long, std::slice::from_ref(&long));
        assert_eq!(next.len(), CODE_MAX);
        assert!(next.ends_with("-2"));
    }
}
