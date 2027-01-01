//! `alertcondition` and `alert`: hidden condition plots after every `plot`, 1 on a bar where
//! the alert fires, 0 elsewhere; `alert` plots carry the message per bar.
mod common;
use std::rc::Rc;

use common::*;
use otw_script::diag::DiagCode;
use otw_script::input::Bars;
use otw_script::output::{PlotMeta, PlotOut, PlotStyle, Taint};
use otw_script::session::Session;

fn errors(src: &str) -> Vec<(DiagCode, Vec<String>)> {
    match otw_script::compile(src) {
        Ok(_) => Vec::new(),
        Err(d) => d.into_iter().filter(|d| d.is_error()).map(|d| (d.code, d.args)).collect(),
    }
}

fn msgs(p: &PlotOut) -> Vec<Option<&str>> {
    p.messages.as_ref().expect("messages").iter().map(Option::as_deref).collect()
}

#[test]
fn alertcondition_true_false_na() {
    // v5: a bool may be na.
    let src = v5("c = bar_index == 1 ? na : close > 1.5\nalertcondition(c, \"Up\", \"went up\")\nplot(close)");
    let p = compile(&src);
    let out = p.run(&input(bars_close(&[1.0, 2.0, 3.0, 1.0]))).unwrap();
    assert_eq!(out.plots.len(), 2);
    let a = &out.plots[1];
    assert_eq!(a.index, 1);
    assert!(a.hidden);
    assert_eq!(a.values, some(&[0.0, 0.0, 1.0, 0.0]));
    assert_eq!(a.messages, None);
    let m = &p.meta().plots[1];
    assert_eq!((m.index, m.title.as_str(), m.condition), (1, "Up", true));
    assert_eq!(m.message.as_deref(), Some("went up"));
    assert_eq!(m.freq, None);
    assert!(m.causal);
    assert!(!p.meta().plots[0].condition);
}

#[test]
fn untitled_conditions_get_unique_titles() {
    let src = v6("alertcondition(close > 1)\nalertcondition(close < 1, \"Down\")\nalertcondition(close == 1, message = \"flat\")\nplot(close, \"Alert\")");
    let p = compile(&src);
    let titles: Vec<&str> = p.meta().plots.iter().map(|m| m.title.as_str()).collect();
    assert_eq!(titles, ["Alert", "Alert #2", "Down", "Alert #3"]);
    let idx: Vec<usize> = p.meta().plots.iter().map(|m| m.index).collect();
    assert_eq!(idx, [0, 1, 2, 3]);
    assert_eq!(p.meta().plots[3].message.as_deref(), Some("flat"));
    assert_eq!(p.meta().plots[1].message.as_deref(), Some(""));
}

#[test]
fn alertcondition_in_local_scope_refused() {
    let e = errors(&v6("if close > 1\n    alertcondition(true)\nplot(close)"));
    assert!(e.iter().any(|(c, a)| *c == DiagCode::Syntax && a[0].contains("alertcondition")), "{e:?}");
    let e = errors(&v6("f(x) =>\n    alertcondition(x > 1)\n    x\nplot(f(close))"));
    assert!(e.iter().any(|(c, _)| *c == DiagCode::Syntax), "{e:?}");
}

#[test]
fn alertcondition_strings_must_be_constant() {
    let e = errors(&v6("alertcondition(close > 1, str.tostring(close))\nplot(close)"));
    assert_eq!(e, vec![(DiagCode::ConstArg, vec!["alertcondition".to_string(), "title".to_string()])]);
    let e = errors(&v6("t = syminfo.ticker\nalertcondition(close > 1, \"T\", t)\nplot(close)"));
    assert_eq!(e, vec![(DiagCode::ConstArg, vec!["alertcondition".to_string(), "message".to_string()])]);
    let p = compile(&v6("alertcondition(close > 1, \"A\" + \"B\", \"m\" + \"n\")\nplot(close)"));
    assert_eq!((p.meta().plots[1].title.as_str(), p.meta().plots[1].message.as_deref()), ("AB", Some("mn")));
}

#[test]
fn constant_string_variables_are_constant() {
    let p = compile(&v6("name = \"BTE\"\nmsg = name + \" up\"\nalertcondition(close > 1, name, msg)\nplot(close)"));
    assert_eq!((p.meta().plots[1].title.as_str(), p.meta().plots[1].message.as_deref()), ("BTE", Some("BTE up")));
    // `var` or reassigned: not constant (Pine's rule).
    let e = errors(&v6("var string name = \"BTE\"\nalertcondition(close > 1, name)\nplot(close)"));
    assert_eq!(e, vec![(DiagCode::ConstArg, vec!["alertcondition".to_string(), "title".to_string()])]);
    let e = errors(&v6("name = \"A\"\nif close > 1\n    name := \"B\"\nalertcondition(close > 1, name)\nplot(close)"));
    assert_eq!(e, vec![(DiagCode::ConstArg, vec!["alertcondition".to_string(), "title".to_string()])]);
}

#[test]
fn alert_needing_an_unsupported_feature_is_skipped() {
    let src = v6("htf = request.security(syminfo.tickerid, \"D\", close)\nalertcondition(close > htf, \"Above\")\nif close > htf\n    alert(\"x\")\nalertcondition(close > 1, \"Up\")\nplot(close)");
    let p = compile(&src);
    assert!(p.warnings().iter().any(|d| d.code == DiagCode::SkippedVisual && d.args[0] == "request.security"), "{:?}", p.warnings());
    let titles: Vec<&str> = p.meta().plots.iter().map(|m| m.title.as_str()).collect();
    assert_eq!(titles, ["Plot", "Up"]);
    let out = p.run(&input(bars_close(&[1.0, 2.0]))).unwrap();
    assert_eq!(out.plots.len(), 2);
    assert_eq!(out.plots[1].values, some(&[0.0, 1.0]));
}

#[test]
fn alert_in_if_with_series_message() {
    let src = v6("if close > close[1]\n    alert(\"up \" + str.tostring(close))\nplot(close)");
    let p = compile(&src);
    let out = p.run(&input(bars_close(&[1.0, 3.0, 2.0, 5.5]))).unwrap();
    let a = &out.plots[1];
    assert!(a.hidden);
    assert_eq!(a.values, some(&[0.0, 1.0, 0.0, 1.0]));
    assert_eq!(msgs(a), [None, Some("up 3"), None, Some("up 5.5")]);
    let m = &p.meta().plots[1];
    assert_eq!((m.title.as_str(), m.condition, m.message.clone(), m.freq.as_deref()), ("alert #1", true, None, Some("once_per_bar")));
}

#[test]
fn alert_keeps_the_last_message_of_the_bar() {
    let src = v6("for i = 1 to 3\n    alert(str.tostring(i * bar_index), alert.freq_all)\nalert(\"b\", freq = alert.freq_once_per_bar_close)\nplot(close)");
    let p = compile(&src);
    let out = p.run(&input(bars_close(&[1.0, 2.0]))).unwrap();
    assert_eq!(out.plots[1].values, some(&[1.0, 1.0]));
    assert_eq!(msgs(&out.plots[1]), [Some("0"), Some("3")]);
    assert_eq!(msgs(&out.plots[2]), [Some("b"), Some("b")]);
    let freq: Vec<Option<&str>> = p.meta().plots.iter().map(|m| m.freq.as_deref()).collect();
    assert_eq!(freq, [None, Some("all"), Some("once_per_bar_close")]);
    let titles: Vec<&str> = p.meta().plots.iter().map(|m| m.title.as_str()).collect();
    assert_eq!(titles, ["Plot", "alert #1", "alert #2"]);
}

#[test]
fn alert_freq_must_be_a_constant() {
    let e = errors(&v6("f = input.string(\"all\")\nalert(\"x\", f)\nplot(close)"));
    assert_eq!(e, vec![(DiagCode::ConstArg, vec!["alert".to_string(), "freq".to_string()])]);
}

#[test]
fn alert_in_a_function_reached_from_top_level() {
    let src = v6("f(x) =>\n    if x > 1\n        alert(\"f\")\n    x\nwarn() =>\n    if close < 2\n        alert(\"low\")\nwarn()\nplot(f(close))");
    let p = compile(&src);
    let out = p.run(&input(bars_close(&[1.0, 3.0]))).unwrap();
    assert_eq!(out.plots[0].values, some(&[1.0, 3.0]));
    assert_eq!(out.plots[1].values, some(&[0.0, 1.0]));
    assert_eq!(out.plots[2].values, some(&[1.0, 0.0]));
    assert_eq!(msgs(&out.plots[2]), [Some("low"), None]);
}

#[test]
fn hidden_alert_plot_leaves_visible_plots_alone() {
    let plain = v6("plot(close, \"A\")\nplot(close * 2, \"B\")");
    let with = v6("if close > 1\n    alert(\"x\")\nplot(close, \"A\")\nalertcondition(close > 2)\nplot(close * 2, \"B\")");
    let bars = bars_close(&[1.0, 2.0, 3.0]);
    let (a, b) = (compile(&plain), compile(&with));
    let (oa, ob) = (a.run(&input(bars.clone())).unwrap(), b.run(&input(bars)).unwrap());
    assert_eq!(oa.plots[..], ob.plots[..2]);
    assert_eq!(a.meta().plots[..], b.meta().plots[..2]);
    // Alerts follow every plot, in source order.
    assert_eq!(ob.plots[2].index, 2);
    assert_eq!(ob.plots[3].index, 3);
    assert!(ob.plots[2].hidden && ob.plots[3].hidden);
    assert_eq!(ob.plots[2].values, some(&[0.0, 1.0, 1.0]));
    assert_eq!(ob.plots[3].values, some(&[0.0, 0.0, 1.0]));
    assert_eq!((b.meta().plots[2].title.as_str(), b.meta().plots[3].title.as_str()), ("alert #1", "Alert"));
}

#[test]
fn alert_taint_follows_conditions_and_callers() {
    let p = compile(&v6("if barstate.islast\n    alert(\"x\")\nalertcondition(bar_index == last_bar_index)\nplot(close)"));
    assert_eq!(p.meta().plots[1].taint, Some(Taint { feature: "barstate.islast".into(), line: 3 }));
    assert_eq!(p.meta().plots[2].taint, Some(Taint { feature: "last_bar_index".into(), line: 5 }));
    assert!(!p.meta().plots[1].causal && !p.meta().plots[2].causal);
    let p = compile(&v6("warn() =>\n    alert(\"x\")\nif barstate.islast\n    warn()\nplot(close)"));
    assert_eq!(p.meta().plots[1].taint, Some(Taint { feature: "barstate.islast".into(), line: 5 }));
}

/// Bar `i` of `b` with its close set to `c`.
fn with_close(b: &Bars, i: usize, c: f64) -> Bars {
    let mut one = sub(b, i, i + 1);
    one.close[0] = c;
    one.high[0] = one.high[0].max(c);
    one.low[0] = one.low[0].min(c);
    one
}

#[test]
fn forming_bar_alert_rolls_back() {
    let src = v6("if close > close[1]\n    alert(\"up \" + str.tostring(close))\nalertcondition(close > close[1])\nplot(close)");
    let all = bars_close(&[1.0, 2.0, 3.0, 2.5]);
    let mut s = Session::open(Rc::new(compile(&src)), input(sub(&all, 0, 3)), true).unwrap();
    assert_eq!(s.output().plots[1].values[2], Some(1.0));
    assert_eq!(msgs(&s.output().plots[1])[2], Some("up 3"));
    // The forming bar falls back: the alert it fired is gone.
    s.advance(with_close(&all, 2, 1.5), true).unwrap();
    assert_eq!(s.output().plots[1].values[2], Some(0.0));
    assert_eq!(s.output().plots[2].values[2], Some(0.0));
    assert_eq!(msgs(&s.output().plots[1])[2], None);
    // Then rises again, closes, and the next bar forms.
    s.advance(with_close(&all, 2, 3.0), true).unwrap();
    s.advance(sub(&all, 2, 4), true).unwrap();
    assert_eq!(s.committed(), 3);
    let full = compile(&src).run(&input(all)).unwrap();
    assert_eq!(s.output(), &full);
    assert_eq!(msgs(&full.plots[1]), [None, Some("up 2"), Some("up 3"), None]);
    let tail = s.output_from(2);
    assert_eq!(msgs(&tail.plots[1]), [Some("up 3"), None]);
}

#[test]
fn cut_moves_messages_with_values() {
    let src = v6("if close > 1\n    alert(str.tostring(close))\nplot(close)");
    let out = compile(&src).run(&input(bars_close(&[1.0, 2.0, 3.0]))).unwrap().cut(1);
    assert_eq!(out.plots[1].values, some(&[1.0, 1.0]));
    assert_eq!(msgs(&out.plots[1]), [Some("2"), Some("3")]);
}

#[test]
fn meta_serde_round_trip_and_old_metadata() {
    let m = PlotMeta {
        index: 2,
        title: "Alert".into(),
        style: PlotStyle::Line,
        causal: true,
        taint: None,
        range: Some([0.0, 1.0]),
        condition: true,
        message: Some("msg".into()),
        freq: Some("all".into()),
    };
    let back: PlotMeta = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
    assert_eq!(back, m);
    let old: PlotMeta = serde_json::from_str(r#"{"index":0,"title":"Plot","style":"Line","causal":true}"#).unwrap();
    assert!(!old.condition);
    assert_eq!((old.message.clone(), old.freq.clone()), (None, None));
    // A plain plot's JSON is unchanged: no alert field.
    let json = serde_json::to_string(&old).unwrap();
    assert!(!json.contains("condition") && !json.contains("message") && !json.contains("freq"), "{json}");

    let p = PlotOut { index: 0, values: vec![Some(1.0)], colors: vec![None], linewidth: 1, offset: 0, histbase: 0.0, hidden: false, messages: None };
    let json = serde_json::to_string(&p).unwrap();
    assert!(!json.contains("messages"), "{json}");
    assert_eq!(serde_json::from_str::<PlotOut>(&json).unwrap(), p);
    let a = PlotOut { messages: Some(vec![Some("x".into()), None]), values: vec![Some(1.0), Some(0.0)], colors: vec![None, None], hidden: true, ..p };
    assert_eq!(serde_json::from_str::<PlotOut>(&serde_json::to_string(&a).unwrap()).unwrap(), a);
}
