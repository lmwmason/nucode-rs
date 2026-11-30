#[test]
fn entry_point_misuse_is_rejected_with_clear_errors() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
