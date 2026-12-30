# Types

## Primitive Types

| Type | |
|------|-|
| `Any` | any value |
| `Nat` | natural numbers; 0 or positive integers |
| `Int` | integers |
| `Float` | floating point numbers |
| `Bool` | `true` and `false` |
| `String` | strings |
| `Null` | `Null` |

`Any` is the top type for all values.
This is convenient for gradual typing.
`_` is an alias for `Any`.

## Composite Types

| Type | |
|------|-|
| `Array<T>` | [arrays](../array.md) of `T` |
| `Option<T>` | `T` or [`None`](../option.md) |
| `(S, T)` | [tuples](../tuple.md) of `S` and `T` |

They can be nested.
For example, `Array<Option<Int>>` is an array of options of `Int`.

## Custom Types

The names declared by [`struct`](../struct.md), [`enum`](../enum.md) and [`type`](union-types.md) are types.

```rust
struct X {}

// `X` is a type now.

let x: X = X();
```
