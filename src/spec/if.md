# if

`if` is an expression, which selects one of two values.

```rust
let workers = if $STAGE == "production" { 16 } else { 1 };
workers
```

```
<if> ::= `if` <condition> <block> `else` <block>
       | `if` <condition> <block> `else` <if>
```

The condition must be `Bool`, and `else` is required.
You can continue with `else if`.

```rust
fn size(x: Nat) =
    if x < 10 { "small" }
    else if x < 100 { "medium" }
    else { "large" };

[size(5), size(50), size(500)]
```

```json
["small", "medium", "large"]
```

Branches are [blocks](blocks.md), so they can have statements.
When a branch is only a dictionary, you don't need another pair of braces.

```rust
if true {{ x = 1 }} else {{ x = 2 }}
```

## Evaluation

Only the selected branch is evaluated.

```rust
let n = 0;
if n == 0 { 0 } else { 100 / n }  // no division by zero
```

```json
0
```

## Type Checking

Both branches are type-checked before evaluation, and must have the same type.
So a mistake in the settings for production is found in development too.

```rust
if true { 1 } else { "one" }  // Error: Branches have different types: Nat and String
```

Undefined names and wrong arguments in the branches are errors as well.

In functions, `if` is checked where the function is declared, even if it is never called.

```rust
fn f(x: Int) = if x == 0 { 0 } else { [x] };  // Error: Branches have different types: Nat and Array(Int)
```

If the types are different kinds of numbers, the result is [casted](typing/natural-cast.md) to the wider one.
When you need values of different types, use [union types](typing/union-types.md).

```rust
type Limit = Nat | String;
if $STAGE == "production" { Limit("unlimited") } else { Limit(10) }
```

Values of `Any` and fields of [dictionaries](dict.md) are not checked, because their types are unknown.

## NOTE: Structs in the Condition

`S { ... }` cannot be written directly in the condition,
because `{` is regarded as the beginning of the branch.
Use `S( ... )`, or parentheses.

```rust
struct S { x: Int }
let s = S(1);

[
    if s == S(1) { "same" } else { "different" },
    if s == (S { x = 2 }) { "same" } else { "different" },
]
```

```json
["same", "different"]
```
