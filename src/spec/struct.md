# Struct

## Declaration

You can introduce new types with `struct`.

```rust
struct X {
    x: Int,
    n: Nat,
    s: String,
}
```

Cumin always allows a trailing comma.

```
<struct> ::= `struct` <id> `{` <fields> `}`
<fields> ::= <empty> | <field> | <field> `,` <fields>
<field> ::= <id>
          | <id> `:` <type>
          | <id> `=` <expression>
          | <id> `:` <type> `=` <expression>
```

## Values

After you declare a struct, you can apply it to values.
The values can be any expressions.

```rust
struct X { x: Int, n: Nat, s: String }

let n = 3;
X(12 * 3, n, "yel" + "low")
```

```json
{"x": 36, "n": 3, "s": "yellow"}
```

You can also name the fields. Then they can be in any order.

```rust
struct X { x: Int, n: Nat, s: String }

X { s = "yellow", n = 123, x = 0 }
```

`X( )` and `X{ }` have the same meaning, and both styles can be mixed.
Named ones must come after the others.

```rust
struct X { x: Int, n: Nat, s: String }

X(0, s = "yellow", n = 123)
```

It is an error to give an unknown field, to give a field twice, or to lack a field.

```rust
struct X { x: Int, n: Nat, s: String }

X(0, 123, name = "yellow")  // Error: Not supplied Argument `s` for `X`
```

## Default Values

Fields can have default values, and then you can omit them.

```rust
struct X {
    x: Int,
    n: Nat = 0,
    s: String,
}

X { s = "yellow", x = 0 }
```

```json
{"x": 0, "n": 0, "s": "yellow"}
```

Default values can use other structs and enums, even if they are declared later.
They cannot use variables and functions.

```rust
struct Server { address: Address = Address("localhost") }
struct Address { host: String, port: Nat = 80 }

Server()
```

```json
{"address": {"host": "localhost", "port": 80}}
```

## Types of Fields

The type of a field can be omitted.
If the field has a default value, the type is inferred from it.

```rust
struct X { n = 0 }

X("zero")  // Error: No ways to cast Str("zero") => Nat
```

If it does not, the field accepts any value.
`x: Any` also accepts any value, regardless of the default value.

## Properties

`.` takes the value of a field.

```rust
struct Point { x: Int, y: Int }
struct Line { from: Point, to: Point }

let line = Line(Point(0, 0), Point(3, 4));
line.to.x + Point(1, 2).y
```

```json
5
```
