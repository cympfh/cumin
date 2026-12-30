# Function

## Declaration

Functions are declared with the `fn` keyword or the `let` keyword.

```
<function> ::=
      `fn` <name> `(` <args> `)` `=` <expr> `;`
    | `let` <name> `(` <args> `)` `=` <expr> `;`

<name> ::= <identifier>

<args> ::= <empty> | <arg> | <arg> `,` <args>
<arg> ::= <var> `:` <type>
        | <var> `:` <type> `=` <expr>
```

The types of arguments are required. The type of the result is not written.

```rust
fn doubled(x: Nat) = x * 2;
doubled(10)
```

```json
20
```

```rust
struct S { x: Int }

fn inc(x: Int) = S { x = x + 1 };
let dec(x: Int) = S(x-1);

[inc(2), dec(2)]
```

```json
[{"x": 3}, {"x": 1}]
```

## Default Values and Named Arguments

They are the same as those of [structs](struct.md).

```rust
fn address(host: String, port: Nat = 80) = host + ":" + port as String;

[
    address("a"),
    address("b", 8080),
    address("c", port = 443),
    address(port = 22, host = "d"),
]
```

```json
["a:80", "b:8080", "c:443", "d:22"]
```

## Lexical Scopes

A function uses the variables at the point where it is declared.
So do the default values of the arguments.

```rust
let z = 1;
fn one() = z;  // This `z` is 1.

let z = "2";
fn two() = z;  // This `z` is "2".

{{
    a = one(),
    b = two(),
}}
```

```json
{"a": 1, "b": "2"}
```

A function cannot be used before its declaration.

```rust
let x = two();  // Error: Cannot resolve name `two`.
fn two() = 2;
```

## No Recursion

The definition of `f` cannot refer to `f` itself.

```rust
fn f(x: Int) = f(x - 1);
f(1)  // Error: Cannot resolve name `f`.
```

This is because of cumin's NO-LOOP policy.
