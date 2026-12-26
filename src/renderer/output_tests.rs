use super::*;

#[test]
fn raw_code_block_preserves_plantuml_fence() {
    assert_eq!(
        RenderOutputFactory::raw_code_block("Alice -> Bob\n"),
        "```plantuml\nAlice -> Bob\n```"
    );
}
