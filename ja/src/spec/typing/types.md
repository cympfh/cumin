# 型の一覧

## 基本の型

| 型 | |
|----|-|
| `Any` | 任意の値 |
| `Nat` | 自然数（0 以上の整数） |
| `Int` | 整数 |
| `Float` | 浮動小数点数 |
| `Bool` | `true` と `false` |
| `String` | 文字列 |
| `Null` | `Null` |

`Any` はすべての値を含む型で、型を徐々に付けていくときに便利です。
`_` は `Any` の別名です。

## 複合型

| 型 | |
|----|-|
| `Array<T>` | `T` の[配列](../array.md) |
| `Option<T>` | `T` または [`None`](../option.md) |
| `(S, T)` | `S` と `T` の[タプル](../tuple.md) |

入れ子にできます。
たとえば `Array<Option<Int>>` は、`Option<Int>` の配列です。

## 定義した型

[`struct`](../struct.md)、[`enum`](../enum.md)、[`type`](union-types.md) で宣言した名前は、型として使えます。

```rust
struct X {}

// ここからは X が型になる

let x: X = X();
```
