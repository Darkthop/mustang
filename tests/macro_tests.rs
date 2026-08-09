#[test]

fn test_go_struct_macro() {
  let t = trybuild::TestCases::new();

  t.pass("tests/pass.rs");
}