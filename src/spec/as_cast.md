# as-cast

The `as` keyword converts a value to another type.

```rust
{{
    // Between numbers
    a = 1.9 as Int,  // Float -> Int
    b = 2 as Float,  // Nat -> Float

    // Number to String
    c = 1.5 as String,
    d = -2 as String,

    // String to others
    e = "1.5" as Float,
    f = "-2" as Int,
    g = "true" as Bool,
}}
```

```json
{"a": 1, "b": 2, "c": "1.5", "d": "-2", "e": 1.5, "f": -2, "g": true}
```

| From | To | |
|------|----|-|
| `Nat` | `Int`, `Float`, `String` | |
| `Int` | `Nat`, `Float`, `String` | It is an error to convert negative numbers to `Nat` |
| `Float` | `Nat`, `Int`, `String` | Digits after the period are discarded |
| `String` | `Nat`, `Int`, `Float`, `Bool` | It is an error if the string does not represent the value |

All [natural casts](typing/natural-cast.md) are also available.

Whether the conversion succeeds depends on the value.

```rust
"abc" as Int  // Error: Cannot convert "abc" to Int: invalid digit found in string
```

```rust
-1 as Nat  // Error: No ways to cast Int(-1) => Nat
```
