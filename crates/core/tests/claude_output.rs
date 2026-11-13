use partgeist_core::claude::{analysis_prompt, analysis_schema, ask_prompt, parse_cli_output, partial_text};
use partgeist_core::models::{Category, ItemSummary};
use serde::Deserialize;

#[derive(Deserialize)]
struct Shape {
    title: String,
    used_for: Option<String>,
}

#[test]
fn parses_structured_output_and_usage() {
    let raw = r#"{"type":"result","is_error":false,"result":"{\"title\":\"x\"}","session_id":"abc",
        "total_cost_usd":0.0123,"usage":{"input_tokens":12,"output_tokens":40,"cache_read_input_tokens":9000},
        "structured_output":{"title":"NE555 timer IC","used_for":null}}"#;
    let out = parse_cli_output(raw).unwrap();
    assert_eq!(out.session_id.as_deref(), Some("abc"));
    assert_eq!(out.usage.total_input(), 9012);
    let s: Shape = out.structured().unwrap();
    assert_eq!(s.title, "NE555 timer IC");
    assert!(s.used_for.is_none());
}

#[test]
fn falls_back_to_fenced_text_result() {
    let raw = "{\"result\":\"```json\\n{\\\"title\\\":\\\"LM7805\\\"}\\n```\"}";
    let s: Shape = parse_cli_output(raw).unwrap().structured().unwrap();
    assert_eq!(s.title, "LM7805");
}

#[test]
fn stream_json_log_yields_partial_text_then_final_result() {
    let log = concat!(
        "{\"type\":\"system\",\"subtype\":\"init\"}\n",
        "{\"type\":\"stream_event\",\"event\":{\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"A resistor \"}}}\n",
        "{\"type\":\"stream_event\",\"event\":{\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"limits current.\"}}}\n",
        "{\"type\":\"assistant\",\"message\":{\"content\":[{\"type\":\"text\",\"text\":\"A resistor limits current.\"}]}}\n",
    );
    assert_eq!(partial_text(log), "A resistor limits current.");
    assert!(parse_cli_output(log).is_err(), "no result line yet");

    let done = format!("{log}{{\"type\":\"result\",\"is_error\":false,\"result\":\"A resistor limits current.\",\"session_id\":\"s1\",\"usage\":{{\"output_tokens\":5}}}}\n");
    let out = parse_cli_output(&done).unwrap();
    assert_eq!(out.result, "A resistor limits current.");
    assert_eq!(out.session_id.as_deref(), Some("s1"));
}

#[test]
fn ask_prompt_truncates_descriptions() {
    let items = vec![ItemSummary {
        id: "i".into(),
        category_id: "c".into(),
        title: "LM386".into(),
        part_number: Some("LM386N".into()),
        count: 2,
        sketch_path: None,
        color: None,
        excerpt: "x".repeat(300),
    }];
    let p = ask_prompt("something to amplify a speaker", &items, 40);
    assert!(p.contains("i | LM386 | LM386N | 2 | "));
    assert!(!p.contains(&"x".repeat(41)));
    assert!(p.ends_with("Respond with the JSON object only."));
}

#[test]
fn error_results_and_garbage_are_errors() {
    assert!(parse_cli_output(r#"{"is_error":true,"result":"budget exceeded"}"#).is_err());
    assert!(parse_cli_output("claude: command not found").is_err());
}

#[test]
fn analysis_prompt_is_compact_and_lists_catalogue() {
    let cats = vec![
        Category {
            id: "r".into(),
            parent_id: None,
            name: "Electronics".into(),
            name_he: None,
            sort: 0,
            item_count: 0,
        },
        Category {
            id: "c".into(),
            parent_id: Some("r".into()),
            name: "Resistors".into(),
            name_he: None,
            sort: 0,
            item_count: 0,
        },
    ];
    let existing = vec![ItemSummary {
        id: "item-1".into(),
        category_id: "c".into(),
        title: "10 kΩ resistor".into(),
        part_number: None,
        count: 4,
        sketch_path: None,
        color: None,
        excerpt: String::new(),
    }];
    let p = analysis_prompt(&cats, &existing, 1, None);
    assert!(p.contains("- Electronics > Resistors"));
    assert!(p.contains("item-1 | 10 kΩ resistor | -"));
    assert!(p.len() < 600, "prompt should stay small: {}", p.len());
    assert!(analysis_schema()["required"].as_array().unwrap().iter().all(|r| r != "used_for"));
}

#[test]
fn hebrew_mode_adds_one_rule_and_english_adds_nothing() {
    use partgeist_core::claude::language_rule;
    use partgeist_core::models::Language;
    assert_eq!(language_rule(Language::En), "");
    let he = language_rule(Language::He);
    assert!(he.contains("Hebrew") && he.contains("part numbers"), "{he}");
}

#[test]
fn translation_output_keeps_used_for() {
    // The CLI returns snake_case keys; the ingest must not parse them as camelCase.
    let raw = r#"{"type":"result","is_error":false,"result":"{}","structured_output":{"title":"ט","description":"ד","used_for":"ש"}}"#;
    let out = partgeist_core::claude::parse_cli_output(raw).unwrap();
    #[derive(serde::Deserialize)]
    struct Raw {
        used_for: Option<String>,
    }
    assert_eq!(out.structured::<Raw>().unwrap().used_for.as_deref(), Some("ש"));
}

#[test]
fn item_text_prompts_share_the_style_rule_and_schema() {
    use partgeist_core::claude::{analysis_system_prompt, rewrite_system_prompt, STYLE_RULE};
    assert!(analysis_system_prompt().ends_with(STYLE_RULE));
    assert!(rewrite_system_prompt().ends_with(STYLE_RULE));
    assert!(STYLE_RULE.contains("[[ripple|"), "the UI parses [[term|hint]] markers");
}

#[test]
fn strip_markers_keeps_only_the_term() {
    use partgeist_core::claude::strip_markers;
    assert_eq!(strip_markers("a [[ripple|wobble]] and [[coupling]] [[open"), "a ripple and coupling [[open");
}

#[test]
fn a_correction_is_quoted_in_the_prompt() {
    use partgeist_core::jobs::Correction;
    let c = Correction { previous_title: "47 µF cap".into(), note: "these are black, not blue".into() };
    let p = analysis_prompt(&[], &[], 2, Some(&c));
    assert!(p.contains("these 2 photos"));
    assert!(p.contains("rejected the previous answer \"47 µF cap\""));
    assert!(p.contains("these are black, not blue"));
}

#[test]
fn local_match_needs_the_same_numbers() {
    use partgeist_core::jobs::local_match;
    use partgeist_core::models::ItemSummary;
    let cap = |id: &str, title: &str| ItemSummary {
        id: id.into(),
        title: title.into(),
        part_number: None,
        category_id: "c".into(),
        count: 1,
        sketch_path: None,
        color: None,
        excerpt: String::new(),
    };
    let existing = vec![cap("blue", "קבל אלקטרוליטי 47 µF 63 V"), cap("ne", "NE555 timer IC")];
    assert_eq!(local_match("קבל אלקטרוליטי 1 µF 100 V", None, &existing), None, "same words, other values");
    assert_eq!(local_match("קבל אלקטרוליטי 47 µF 63 V", None, &existing).as_deref(), Some("blue"));
    assert_eq!(local_match("NE555 timer chip", None, &existing).as_deref(), Some("ne"));
}
