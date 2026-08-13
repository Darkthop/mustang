use mustang_macro::simple_json;

simple_json! {
  pub struct TestUser {
    pub id: i64                  "json:user_id",
    pub email: Option<String>    "json:email,omitempty",
    pub password: String         "json:-",
    pub active: bool             "json:is_active",
  }
}

fn main() {
  let user = TestUser {
    id: 42,
    email: None,
    password: "secret".to_string(),
    active: true,
  };

  let serialized = serde_json::to_string(&user).unwrap();

  assert!(serialized.contains(r#""user_id":42"#));
  assert!(serialized.contains(r#""is_active":true"#));
  
  // Assert that 'email' was omitted due to omitempty
  assert!(!serialized.contains("email"));
  
  // Assert that 'password' was ignored due to "-"
  assert!(!serialized.contains("password"));

  let json_input = r#"{"user_id":100,"email":"test@example.com","is_active":false}"#;
  let deserialized: TestUser = serde_json::from_str(json_input).unwrap();

  assert_eq!(deserialized.id, 100);
  assert_eq!(deserialized.email, Some("test@example.com".to_string()));
  assert_eq!(deserialized.active, false);
  
  // The skipped password field gets deserialized into String's Default (empty string)
  assert_eq!(deserialized.password, ""); 
}