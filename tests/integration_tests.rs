use mustang_macro::simple_json;
use serde_json::Value;

simple_json! {
   struct BasicRename {
    id: i64                "json:user_id",
    email: String          "json:email_address",
  }
   struct SkipAndOmitempty {
    pub password: String       "json:-",
    pub middle_name: Option<String> "json:middle_name,omitempty",
    pub nickname: Option<String> "json:nickname",
  }
   struct EmptyTag {
    pub data: String           "json:\"\"",
  }
}

simple_json! {
  pub struct MultipleStructs {
    pub name: String           "json:full_name",
    pub age: u32               "json:age",
  }

  pub struct Address {
    pub city: String           "json:city",
    pub zip: Option<String>    "json:zip,omitempty",
  }
}

simple_json! {
  pub struct MixedVisibility {
    pub public_field: i32,
    pvt secret_field: String     "json:-",
    pub another_public: bool     "json:active",
  }
}

simple_json! {
  #[derive(PartialEq)]
  pub struct WithOuterAttr {
    pub id: i64                "json:id",
  }
}

simple_json! {
  pub struct ComplexTypes {
    pub tags: Option<Vec<String>> "json:tags,omitempty",
    pub metadata: std::collections::HashMap<String, i64> "json:metadata",
    pub nested: BasicRename    "json:nested",
  }
}

simple_json! {
  pub struct OnlyOmitempty {
    pub maybe_value: Option<i32> "json:maybe_value,omitempty",
  }
}

simple_json! {
    struct Bad {
        pub id: i64 "json:id",
        pub label: Option<String> "json:label,omitempty",
    }
}

#[test]
fn plain_struct_parses_without_visibility() {
    let original = Bad {
        id: 20,
        label: Some("Thop".to_string()),
    };

    let json = serde_json::to_string(&original).unwrap();
    let recovered: Bad = serde_json::from_str(&json).unwrap();

    assert_eq!(recovered.id, original.id);
    assert_eq!(recovered.label, original.label);
}

simple_json! {
    struct Config {
        label: Option<String> "json:label,omitempty",
    }
}

#[test]
fn omitempty_skips_none() {
    let value = Config { label: None };

    let json = serde_json::to_string(&value).unwrap();

    assert_eq!(json, "{}");
}

#[test]
fn test_basic_rename_serialization() {
    let user = BasicRename {
        id: 42,
        email: "test@example.com".to_string(),
    };

    let json_str = serde_json::to_string(&user).unwrap();
    let parsed: Value = serde_json::from_str(&json_str).unwrap();

    assert!(parsed.get("user_id").is_some());
    assert_eq!(parsed["user_id"], 42);
    assert!(parsed.get("email_address").is_some());
    assert_eq!(parsed["email_address"], "test@example.com");
    assert!(parsed.get("id").is_none());
    assert!(parsed.get("email").is_none());
}

#[test]
fn test_basic_rename_deserialization() {
    let json_str = r#"{"user_id":100,"email_address":"foo@bar.com"}"#;
    let user: BasicRename = serde_json::from_str(json_str).unwrap();

    assert_eq!(user.id, 100);
    assert_eq!(user.email, "foo@bar.com".to_string());
}

#[test]
fn test_skip_field_serialization() {
    let data = SkipAndOmitempty {
        password: "secret".to_string(),
        middle_name: None,
        nickname: None,
    };

    let json_str = serde_json::to_string(&data).unwrap();
    let parsed: Value = serde_json::from_str(&json_str).unwrap();

    assert!(parsed.get("password").is_none());
    assert!(parsed.get("middle_name").is_none());
    assert!(parsed.get("nickname").is_some());
    assert_eq!(parsed["nickname"], Value::Null);
}

#[test]
fn test_omitempty_field_serialization() {
    let with_value = SkipAndOmitempty {
        password: "secret".to_string(),
        middle_name: Some("Lee".to_string()),
        nickname: None,
    };

    let json_str = serde_json::to_string(&with_value).unwrap();
    let parsed: Value = serde_json::from_str(&json_str).unwrap();

    assert!(parsed.get("middle_name").is_some());
    assert_eq!(parsed["middle_name"], "Lee");
    assert!(parsed.get("nickname").is_some());
    assert_eq!(parsed["nickname"], Value::Null);
}

#[test]
fn test_empty_tag_serialization() {
    let data = EmptyTag {
        data: "hello".to_string(),
    };

    let json_str = serde_json::to_string(&data).unwrap();
    let parsed: Value = serde_json::from_str(&json_str).unwrap();

    assert!(parsed.get("data").is_some());
    assert_eq!(parsed["data"], "hello");
}

#[test]
fn test_empty_tag_deserialization() {
    let json_str = r#"{"data":"world"}"#;
    let data: EmptyTag = serde_json::from_str(json_str).unwrap();
    assert_eq!(data.data, "world");
}

#[test]
fn test_multiple_structs_compile_and_roundtrip() {
    let addr = Address {
        city: "NYC".to_string(),
        zip: None,
    };

    let person = MultipleStructs {
        name: "Alice".to_string(),
        age: 30,
    };

    let addr_json = serde_json::to_string(&addr).unwrap();
    let person_json = serde_json::to_string(&person).unwrap();

    let addr_back: Address = serde_json::from_str(&addr_json).unwrap();
    let person_back: MultipleStructs = serde_json::from_str(&person_json).unwrap();

    assert_eq!(addr_back.city, "NYC");
    assert_eq!(person_back.name, "Alice");
    assert_eq!(person_back.age, 30);
}

#[test]
fn test_mixed_visibility_fields() {
    let data = MixedVisibility {
        public_field: 10,
        secret_field: "hidden".to_string(),
        another_public: true,
    };

    let json_str = serde_json::to_string(&data).unwrap();
    let parsed: Value = serde_json::from_str(&json_str).unwrap();

    assert!(parsed.get("public_field").is_some());
    assert!(parsed.get("active").is_some());
    assert!(parsed.get("secret_field").is_some());
    assert_eq!(parsed["secret_field"], "hidden");
}

#[test]
fn test_outer_attributes_preserved() {
    let a = WithOuterAttr { id: 1 };
    let b = WithOuterAttr { id: 1 };

    assert_eq!(a, b);
}

#[test]
fn test_complex_types_serialization() {
    let tags_vec = vec!["rust".to_string(), "wasm".to_string()];
    let mut metadata = std::collections::HashMap::new();
    metadata.insert("version".to_string(), 1);

    let nested = BasicRename {
        id: 7,
        email: "nested@example.com".to_string(),
    };

    let data = ComplexTypes {
        tags: Some(tags_vec.clone()),
        metadata: metadata.clone(),
        nested,
    };

    let json_str = serde_json::to_string(&data).unwrap();
    let recovered: ComplexTypes = serde_json::from_str(&json_str).unwrap();

    assert_eq!(recovered.tags, Some(tags_vec));
    assert_eq!(recovered.metadata.get("version"), Some(&1));
    assert_eq!(recovered.nested.id, 7);
    assert_eq!(recovered.nested.email, "nested@example.com");
}

#[test]
fn test_only_omitempty() {
    let present = OnlyOmitempty {
        maybe_value: Some(42),
    };

    let absent = OnlyOmitempty { maybe_value: None };

    let present_json = serde_json::to_string(&present).unwrap();
    let absent_json = serde_json::to_string(&absent).unwrap();

    assert!(present_json.contains("maybe_value"));
    assert!(!absent_json.contains("maybe_value"));
}

#[test]
fn test_roundtrip_preserves_data() {
    let original = BasicRename {
        id: 123456789,
        email: "roundtrip@test.com".to_string(),
    };

    let json_str = serde_json::to_string(&original).unwrap();
    let recovered: BasicRename = serde_json::from_str(&json_str).unwrap();

    assert_eq!(original.id, recovered.id);
    assert_eq!(original.email, recovered.email);
}

#[test]
fn test_skip_field_deserialization_defaults() {
    let json_str = r#"{"password":"ignored"}"#;
    let data: SkipAndOmitempty = serde_json::from_str(json_str).unwrap();

    assert_eq!(data.password, "");
    assert_eq!(data.middle_name, None);
    assert_eq!(data.nickname, None);
}

#[test]
fn test_structs_are_independent() {
    let _s1 = BasicRename { id: 1, email: "a".to_string() };
    let _s2 = SkipAndOmitempty { password: "p".to_string(), middle_name: None, nickname: None };
    let _s3 = ComplexTypes {
        tags: Some(vec![]),
        metadata: std::collections::HashMap::new(),
        nested: BasicRename { id: 0, email: "".to_string() },
    };

    // If this compiles, structs are independent and do not conflict.
}
