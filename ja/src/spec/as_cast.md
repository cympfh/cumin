# as による型変換

`as` は、値を別の型に変換します。

```rust
{{
    // 数どうし
    a = 1.9 as Int,  // Float -> Int
    b = 2 as Float,  // Nat -> Float

    // 数から文字列
    c = 1.5 as String,
    d = -2 as String,

    // 文字列からほかの型
    e = "1.5" as Float,
    f = "-2" as Int,
    g = "true" as Bool,
}}
```

```json
{"a": 1, "b": 2, "c": "1.5", "d": "-2", "e": 1.5, "f": -2, "g": true}
```

| 変換元 | 変換先 | |
|--------|--------|-|
| `Nat` | `Int`、`Float`、`String` | |
| `Int` | `Nat`、`Float`、`String` | 負の数を `Nat` に変換するとエラー |
| `Float` | `Nat`、`Int`、`String` | 整数にするときは小数点以下を切り捨てる |
| `String` | `Nat`、`Int`、`Float`、`Bool` | その型の値を表す文字列でなければエラー |

[自然な型変換](typing/natural-cast.md)も、すべて `as` で書けます。

変換できるかどうかは、値によって決まります。

```rust
"abc" as Int  // Error: Cannot convert "abc" to Int: invalid digit found in string
```

```rust
-1 as Nat  // Error: No ways to cast Int(-1) => Nat
```
