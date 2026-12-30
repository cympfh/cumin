# Overview

Cumin data is composed of statements and one expression.
It starts with zero or more statements, and ends with an expression.

```
<cumin> ::= <statements> <expression>
<statements> ::= <empty> | <statement> <statements>
```

The value of the expression is the result.
If the expression is omitted, the result is `Null`.

```rust
let x = 1;  // statement
let y = 2;  // statement
x + y       // expression
```

```json
3
```

## Statements

| Statement | |
|-----------|-|
| [`struct`](struct.md) | defines a new type which has fields |
| [`enum`](enum.md) | defines a new type which is one of names |
| [`type`](typing/union-types.md) | defines a union of types |
| [`let`](let.md) | gives a name to a value |
| [`fn`](fn.md) | defines a function |
| [`use`](modules.md) | imports a module |

## Expressions

An expression represents a value.
It can contain variables, types and functions which are already defined.
For example, number literals and arithmetic expressions such as `(1 + x) / 2` are expressions.

## Comments

`//` starts a comment, which continues to the end of the line.

```rust
// This is a comment.
1 // This is also a comment.
```
