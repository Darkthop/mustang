# Mustang Macro Tests

This directory contains tests for the `mustang-macro` procedural macro crate.

## Test Files

- `macro_tests.rs` — Trybuild compilation tests. Ensures that valid macro invocations compile successfully.
- `integration_tests.rs` — Comprehensive integration tests covering all macro features.

## Integration Test Coverage

### Structs Under Test

| Struct | Features Exercised |
|--------|--------------------|
| `BasicRename` | Simple JSON field renaming via `json:"name"` tags |
| `SkipAndOmitempty` | Skip serialization with `json:"-"`, omit empty with `json:"name,omitempty"`, untagged fields |
| `EmptyTag` | Empty tag string `json:""` |
| `MultipleStructs` | Multiple struct declarations in a single macro invocation |
| `MixedVisibility` | `pub`, `pvt` (private), and inherited visibility fields |
| `WithOuterAttr` | Outer attributes preserved on generated structs |
| `ComplexTypes` | `Vec<T>`, `HashMap<K,V>`, nested struct types |
| `OnlyOmitempty` | Tag containing only `omitempty` |

### Test Functions

| Test | What It Verifies |
|------|------------------|
| `test_basic_rename_serialization` | Serialized keys match renamed tags; original field names absent |
| `test_basic_rename_deserialization` | JSON keys map back to renamed fields |
| `test_skip_field_serialization` | Fields tagged `json:"-"` are omitted from output |
| `test_omitempty_field_serialization` | `Option<T>` with `omitempty` is omitted when `None`, included when `Some` |
| `test_empty_tag_serialization` | Empty tag string preserves field with original name |
| `test_empty_tag_deserialization` | Empty tag string round-trips correctly |
| `test_multiple_structs_compile_and_roundtrip` | Two structs in one invocation compile and serialize/deserialize |
| `test_mixed_visibility_fields` | `pub` and `pvt` visibility correctly applied; private fields not serialized |
| `test_outer_attributes_preserved` | Outer attributes (e.g. `#[derive(PartialEq)]`) remain on generated struct |
| `test_complex_types_serialization` | `Vec`, `HashMap`, and nested structs serialize correctly with tags |
| `test_only_omitempty` | Tag with only `omitempty` works independently |
| `test_roundtrip_preserves_data` | Serialize then deserialize yields identical struct values |
| `test_skip_field_deserialization_defaults` | Skipped fields deserialize to type defaults (`String` → `""`) |
| `test_structs_are_independent` | Multiple macro-generated structs do not conflict at compile time |

## Running Tests

```bash
cargo test
```

## Tag Format Reference

The macro parses Go-style struct tags placed after the type:

```
"json:name"              → rename to `name`
"json:name,omitempty"    → rename + skip if empty/None
"json:\"\""              → keep original name, no serde attrs
"json:-"                 → serde(skip) — excluded from serialization
"json:name,omitempty"    → serde(skip_serializing_if = Option::is_none)
```

Fields without a tag literal receive no serde attributes.

Visibility:
- `pub` — standard public field
- `pvt` — private field (not serialized)
- (no keyword) — defaults to `pub`
