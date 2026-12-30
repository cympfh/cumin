# let

## let Statement

The `let` statement gives a name to a value.

```rust
let x: Int = 1 + 2;
```

The type annotation is optional.

```rust
let x = 1 + 2;
```

This statement computes the expression `1 + 2`, and we call the result `x`.
You can use `x` as a value after that.

The last `;` is required.

```
<let> ::= `let` <name> `=` <expression> `;`
        | `let` <name> `:` <type> `=` <expression> `;`

<name> ::= <identifier>
```

## Shadowing

You can declare the same name again.
The new value shadows the old one, and the type can be different.

```rust
let x = 1;
// Here, x is Nat 1.

let x = "hoge";
// Here, x is String "hoge".

x
```

```json
"hoge"
```
