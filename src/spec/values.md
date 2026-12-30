# Primitive Values

## Numbers

There are 3 types for numbers.

| Type | | Range |
|------|-|-------|
| `Nat` | Natural numbers; zero or positive integers | 128 bits, unsigned |
| `Int` | Integers | 128 bits, signed |
| `Float` | Floating point numbers | 64 bits |

A literal without a sign is `Nat`, and one with `-` is `Int`.

```rust
123  // Nat
```

```rust
-100_000  // Int. `_` can separate digits
```

A literal with a period (`.`) is `Float`.

```rust
-0.1
```

You can omit the leading zero; `.1` is `0.1`.
The digits after the period are required; `1.` is an error.

## Strings

Strings are quoted by double-quotation (`"`). The type is `String`.

```rust
"Hello, World"
```

These escape sequences are available: `\\`, `\"`, `\'`, `\n`, `\r` and `\t`.

```rust
"\n\r\t\""
```

## Booleans

There are `true` and `false`. The type is `Bool`.

## Null

There is `Null`. The type is also `Null`.

```rust
let x: Null = Null;
x
```

```json
null
```

If you want nullable values, use [`Option`](option.md).
