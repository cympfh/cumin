# 辞書

辞書は、任意の名前と型のフィールドを持てる値です。
`{{` と `}}` で囲みます。

```rust
{{
    x = 1,
    y = -2.3,
    s = "yellow",
}}
```

フィールドには型注釈を付けられます。

```rust
{{
    x: Int = 1,
    y = -2.3,
    s: String = "yellow",
}}
```

`.` でフィールドの値を参照します。

```rust
let config = {{
    server = {{ host = "localhost", port = 80 }},
}};
config.server.port
```

```json
80
```

辞書は手軽ですが、型安全ではありません。
同じフィールドを持つ辞書が 2 つ以上あるときは、[構造体](struct.md)の利用を検討してください。
