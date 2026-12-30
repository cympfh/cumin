# Option

`Option` is for nullable values.
For any type `T`, `Option<T>` is a type, and `None` is its null value.

```rust
let name: Option<String> = None;
name
```

```json
null
```

Values which are not null are written as `Some(_)`.

```rust
let name: Option<String> = Some("MGR");
name
```

```json
"MGR"
```

A `T` value is not casted to `Option<T>` implicitly.

```rust
let name: Option<String> = "MGR";  // Error: No ways to cast Str("MGR") => Option(String)
```
