//! Study templates: the five ways a study usually starts. A static list; the page turns it
//! into cards, asks for what the template `needs` (one dataset, a universe, a ticker or
//! nothing), then pins the suggested actions and pre-fills the agent goal (never started for
//! the user).

use serde_json::{json, Value};

pub struct Template {
    pub id: &'static str,
    pub tags: &'static [&'static str],
    pub suggested_actions: &'static [&'static str],
    /// `one`, `universe`, `ticker` or `none`.
    pub needs: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub question: &'static str,
    pub goal: &'static str,
}

pub const TEMPLATES: &[Template] = &[
    Template {
        id: "idea",
        tags: &["idea"],
        suggested_actions: &["events", "signal_scan", "backtest"],
        needs: "one",
        title: "Test an idea",
        desc: "Check whether a pattern or a rule held up in the history of an asset.",
        question: "Does this idea hold up in the history of this asset?",
        goal: "Test the idea of this study on the chosen asset: measure what followed the condition, scan its signal over the history, backtest it, and write down whether the evidence supports it.",
    },
    Template {
        id: "profile",
        tags: &["profile"],
        suggested_actions: &["profile", "stats", "volatility", "regimes"],
        needs: "one",
        title: "Discover an asset",
        desc: "Return and risk, distribution, regimes, trend and seasonality of one asset.",
        question: "What are the characteristics of this asset?",
        goal: "Profile the chosen asset: return and risk, distribution, dependence, volatility regimes, trend and seasonality, and summarise what sets it apart.",
    },
    Template {
        id: "similar",
        tags: &["similarity"],
        suggested_actions: &["similar", "pairs", "basket"],
        needs: "one",
        title: "Find assets that behave alike",
        desc: "Rank the assets that move with this one or share its profile.",
        question: "Which assets behave like this one?",
        goal: "Find the assets that behave like the chosen one: rank them by correlation and by profile, check the closest pairs, and explain how alike they really are.",
    },
    Template {
        id: "fundamentals",
        tags: &["fundamentals"],
        suggested_actions: &["fundamentals_company", "fundamentals_compare", "fundamentals_macro"],
        needs: "ticker",
        title: "Fundamental research",
        desc: "Ratios, revenue, margins and growth of a company, and its peers.",
        question: "What do the fundamentals of this company say?",
        goal: "Study the fundamentals of the chosen company: ratios, revenue, margins and growth over the years, compare it with its peers, and summarise its strengths and weaknesses.",
    },
    Template {
        id: "scan",
        tags: &["scan"],
        suggested_actions: &["signal_scan", "profile", "backtest"],
        needs: "universe",
        title: "Scan a set of assets",
        desc: "Run a signal or a profile over every asset of a universe and compare.",
        question: "Which assets of this set stand out?",
        goal: "Scan the chosen universe: run the signal and the profile over every asset, compare them side by side, and list the ones that stand out.",
    },
];

pub fn find(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.id == id)
}

/// The list as the page reads it.
pub fn list() -> Vec<Value> {
    TEMPLATES
        .iter()
        .map(|t| {
            json!({
                "id": t.id,
                "title_key": format!("lab.template.{}.title", t.id),
                "desc_key": format!("lab.template.{}.desc", t.id),
                "question_key": format!("lab.template.{}.question", t.id),
                "agent_goal_key": format!("lab.template.{}.goal", t.id),
                "title": t.title,
                "desc": t.desc,
                "question": t.question,
                "agent_goal": t.goal,
                "tags": t.tags,
                "suggested_actions": t.suggested_actions,
                "needs": t.needs,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_suggest_catalog_actions_only() {
        assert_eq!(TEMPLATES.len(), 5);
        for t in TEMPLATES {
            assert!(matches!(t.needs, "one" | "universe" | "ticker" | "none"), "{}", t.id);
            for a in t.suggested_actions {
                assert!(crate::lab::actions::find(a).is_some(), "{} suggests {a}", t.id);
            }
        }
        assert_eq!(list()[0]["title_key"], "lab.template.idea.title");
        assert!(find("scan").is_some() && find("nope").is_none());
    }
}
