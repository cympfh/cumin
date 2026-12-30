# Union Types

## `type` Statement

Union types are declared with the `type` keyword.
The variants are one or more types separated by `|`.

```rust
type T = Int | String;

let xs: Array<T> = [T(1), T("one")];
xs
```

```json
[1, "one"]
```

`T(1)` and `T("one")` have the same type `T`,
so an array can contain both of them.

You can represent more complicated types with `struct`.

```rust
struct A { a: Nat }
struct B { b: String }
struct C { c: Array<String> }
type T = A | B | C;
```

## Casting for Union Types

The name of a union type is a **casting function** (or injection).

```rust
# struct A { a: Nat }
# struct B { b: String }
# struct C { c: Array<String> }
type T = A | B | C;

let t = T(A(1));  // A -> T
let u = T(C { c = [] });  // C -> T
```

Values are not casted to union types implicitly.

```rust
type T = Int | String;
let x: T = 1;  // Error: No ways to cast Nat(1) => UserTyping("T")
```

If a value can be casted to two or more variants, the first one is used.

## Composite Applying Syntax

There is a syntax sugar to reduce parentheses.

`A.B(x)` is `A(B(x))`, and `A.B{x = y}` is `A(B{x = y})`.

```rust
# struct A { a: Nat }
# struct B { b: String }
# struct C { c: Array<String> }
type T = A | B | C;

let t = T.A(1);  // T(A(1))
let u = T.C{c=[]};  // T(C { c = [] })
```

## Recursive Types

Union types can refer to structs which refer to the union type.

```rust
type List = Node | Nil;
struct Node { data: Any, next: List }
struct Nil {}

List.Node(1, List.Node(2, List.Nil()))
```

```json
{"data": 1, "next": {"data": 2, "next": {}}}
```

## NOTE

Union types are like unions of sets, and **not** sum types (or disjoint unions).
For example, `type T = Int | Int;` has the same values as `Int`,
because nobody can distinguish the left `Int` from the right one.
