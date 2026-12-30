# Dictionary

A dictionary is a value which can have any fields of any types.
It is enclosed by `{{` and `}}`.

```rust
{{
    x = 1,
    y = -2.3,
    s = "yellow",
}}
```

Each field can have a type annotation.

```rust
{{
    x: Int = 1,
    y = -2.3,
    s: String = "yellow",
}}
```

`.` takes the value of a field.

```rust
let config = {{
    server = {{ host = "localhost", port = 80 }},
}};
config.server.port
```

```json
80
```

Dictionaries are convenient, but not type-safe.
If two or more dictionaries have the same fields, consider defining a [struct](struct.md).
