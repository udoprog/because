// The expected errors mention `Box`.
#![cfg(feature = "alloc")]

#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
