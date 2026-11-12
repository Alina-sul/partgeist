use partgeist_core::claude::{analysis_prompt, analysis_schema, parse_cli_output};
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
fn error_results_and_garbage_are_errors() {
    assert!(parse_cli_output(r#"{"is_error":true,"result":"budget exceeded"}"#).is_err());
    assert!(parse_cli_output("claude: command not found").is_err());
}

#[test]
fn analysis_prompt_is_compact_and_lists_catalogue() {
    let cats = vec![
        Category { id: "r".into(), parent_id: None, name: "Electronics".into(), sort: 0, item_count: 0 },
        Category {
            id: "c".into(),
            parent_id: Some("r".into()),
            name: "Resistors".into(),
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
        primary_image_id: None,
        excerpt: String::new(),
    }];
    let p = analysis_prompt("/tmp/a.jpg", &cats, &existing);
    assert!(p.contains("- Electronics > Resistors"));
    assert!(p.contains("item-1 | 10 kΩ resistor | -"));
    assert!(p.len() < 600, "prompt should stay small: {}", p.len());
    assert!(analysis_schema()["required"].as_array().unwrap().iter().all(|r| r != "used_for"));
}
