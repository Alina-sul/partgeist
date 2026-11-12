use partgeist_core::images::sanitise_svg;

const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 600 600\"><rect width=\"600\" height=\"600\" fill=\"#fff\"/><path d=\"M10 10h100\" stroke=\"#000\"/></svg>";

#[test]
fn extracts_the_svg_from_a_chatty_reply() {
    let raw = format!("Here is the blueprint:\n```svg\n{SVG}\n```\nLet me know!");
    assert_eq!(sanitise_svg(&raw).unwrap(), SVG);
}

#[test]
fn rejects_active_content() {
    for bad in [
        "<svg><script>alert(1)</script></svg>",
        "<svg><image href=\"http://x/y.png\"/></svg>",
        "<svg><rect onclick=\"x()\"/></svg>",
        "<svg><a href=\"javascript:void(0)\"><rect/></a></svg>",
        "<svg><foreignObject/></svg>",
    ] {
        assert!(sanitise_svg(bad).is_err(), "{bad}");
    }
}

#[test]
fn rejects_replies_without_an_svg_or_too_large() {
    assert!(sanitise_svg("sorry, no").is_err());
    let huge = format!("<svg>{}</svg>", "x".repeat(70_000));
    assert!(sanitise_svg(&huge).is_err());
}
