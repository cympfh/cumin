# operators

## Number Operators

| Name      | cumin | Example       | Math        |
|:---------:|:-----:|:-------------:|:-----------:|
| Addition  |  `+`  | `x + y`       | \\( x+y \\) |
| Subtract  |  `-`  | `x - y`       | \\( x-y \\) |
| Minus     |  `-`  | `-x`          | \\( -x \\)  |
| Multiply  |  `*`  | `x * y`       | \\( xy \\)  |
| Division  |  `/`  | `x / y`       | \\( x/y \\) |
| Modulo    |  `%`  | `x % y`       | \\( x \bmod y \\) |
| Power     |  `**` | `x ** y`      | \\( x^y \\) |

There are three types for numbers: `Nat`, `Int` and `Float`.
If the types are different, both are [casted](typing/natural-cast.md) to the wider one.
For example, `Nat + Float` is `Float`.

- `Nat - Nat` is `Int` if the result is negative.
- The division of integers discards the remainder; `7 / 2` is `3`, and `7 / 2.0` is `3.5`.
- `Nat` and `Int` to the power of a negative integer is `Float`; `2 ** -1` is `0.5`.
- Overflow and division by zero of `Nat` and `Int` are errors.
- It is an error if the final result contains infinity or NaN, because JSON cannot represent them.

## String Operators

| Name   | cumin | Example       |
|--------|-------|---------------|
| Concat | `+`   | `"a" + "b"`   |

To join a number, convert it by [`as`](as_cast.md): `"port:" + 80 as String`.

## Bool Operators

| Name      | cumin   | Example     | Math               |
|:---------:|:-------:|:-----------:|:------------------:|
| And       |  `and`  | `x and y`   | \\( x \land y \\)  |
| Or        |  `or`   | `x or y`    | \\( x \lor y \\)   |
| Xor       |  `xor`  | `x xor y`   | \\( x \oplus y \\) |
| Not       |  `not`  | `not x`     | \\( \lnot x \\)    |

Both sides are always evaluated. To avoid that, use [`if`](if.md).

## Equality

| Name    | cumin | Example                   | Math            |
|---------|-------|---------------------------|-----------------|
| Equal   | `==`  | `1 == 2` `[1,2] == [1,2]` | \\( x = y \\)   |
| Inequal | `!=`  | `1 != 2` `[1,2] != [1,2]` | \\( x \ne y \\) |

All values, including those of structs, can be compared with `==` and `!=`.
It is an error to compare values of different types.

## Order of Numbers

| Name         | cumin | Example  | Math             |
|--------------|-------|----------|------------------|
| LessThan     | `<`   | `x < y`  | \\( x < y \\)    |
| LessEqual    | `<=`  | `x <= y` | \\( x \leq y \\) |
| GreaterThan  | `>`   | `x > y`  | \\( x > y \\)    |
| GreaterEqual | `>=`  | `x >= y` | \\( x \geq y \\) |

Only numbers can be compared.

## Array Operators

| Name   | cumin | Example         |
|--------|-------|-----------------|
| Concat | `++`  | `[1] ++ [2, 3]` |

## Precedence

From the highest to the lowest:

| Operators | |
|-----------|-|
| `x.y` `xs[i]` | |
| `x as T` | |
| `*` `/` `%` `**` | from left to right |
| `+` `-` `++` `and` `or` `xor` | from left to right |
| `==` `!=` `<` `<=` `>` `>=` | cannot be chained |

`-x` is applied before `*`, `/` and `%`, but after `**`.
`-2` is a literal, so `-2 ** 2` is `4`, while `-x ** 2` is `-4` when `x` is `2`.

`not x` is applied before `and`, `or` and comparisons.

This is different from many languages. When in doubt, use parentheses.

```rust
{{
    a = 2 ** 3 ** 2,               // (2 ** 3) ** 2
    b = true or false and false,   // (true or false) and false
    c = (1 < 2) and (2 < 3),       // These parentheses are required
    d = not (1 == 2),              // These too
}}
```

```json
{"a": 64, "b": false, "c": true, "d": true}
```
