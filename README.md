# mustang 🐎

>You no longer need to Stack Serde attributes above every field now!
Go-style struct tags for Rust. Say goodbye to verbose `#[serde(...)]` attributes!

`mustang` lets you define Rust structs using familiar, concise Go `json:"..."` struct tags, automatically expanding them into idiomatic `serde` attributes under the hood.

## 🚀 Features

- **Go-style syntax:** Use familiar `json:"field_name,omitempty"` field tags.
- **Zero boilerplate:** No more stacking 2-3 `#[serde(...)]` lines above every single field.
- **Foolproof parsing:** Handles both clean Rust syntax (`"json:name"`) and copy-pasted Go syntax (`"json:\"name\""`).

## 📊 Comparison

| Go-Style (`mustang`) | Traditional Serde Syntax |
|---|---|
| `name: String "json:display_name"` | `#[serde(rename = "display_name")]`<br>`name: String` |
| `age: Option<u32> "json:age,omitempty"` | `#[serde(rename = "age", skip_serializing_if = "Option::is_none")]`<br>`age: Option<u32>` |
| `secret: String "json:-"` | `#[serde(skip)]`<br>`secret: String` |

---

## 📦 Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
mustang = { git = "[https://github.com/Darkthop/mustang](https://github.com/Darkthop/mustang)" }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

🛠️ Usage
```rust
use mustang::simple_json!;

simple_json! {
    pub struct User {
        pub id: i64 "json:id",
        pub username: String "json:display_name,omitempty",
        pub password_hash: String "json:-",
    }
}

fn main() {
    let user = User {
        id: 1,
        username: "Darkthop".to_string(),
        password_hash: "supersecret".to_string(),
    };

    let json = serde_json::to_string(&user).unwrap();
    println!("{}", json);
    // Output: {"id":1,"display_name":"Darkthop"}
}
```