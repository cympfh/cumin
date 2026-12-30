# Option

`Option` は、null になる場合がある値の型です。
任意の型 `T` に対して `Option<T>` という型があり、その null は `None` と書きます。

```rust
let name: Option<String> = None;
name
```

```json
null
```

null でない値は `Some(_)` と書きます。

```rust
let name: Option<String> = Some("MGR");
name
```

```json
"MGR"
```

`T` の値が、自動で `Option<T>` に変換されることはありません。

```rust
let name: Option<String> = "MGR";  // Error: No ways to cast Str("MGR") => Option(String)
```
