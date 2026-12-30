# Type Annotation

## Typed Let

`let` statements may have type annotations.

```rust
let x: Int = 100;
```

`cuminc` evaluates this in the following steps:

1. eval `100`
    - The type is inferred as `Nat`, because it is a natural number.
2. natural cast
    - `x` is annotated as `Int`.
    - `Nat` can be casted to `Int` [naturally](natural-cast.md).
    - get `100` as `Int`.
3. name it `x`

The natural cast does not coerce values forcibly.
For example, `String` to `Int` and `Int` to `Nat` are errors.
If you need them, use [`as`](../as_cast.md).

```rust
let x: Int = "100";  // Error: No ways to cast Str("100") => Int
```

The type annotation is optional.
If it is omitted, step 2 is skipped.

```rust
let x = 100;
```

In this example, `x` is `Nat`.

## Typed Struct

The fields of structs should be annotated.

```rust
struct S {
    x: Nat,
    y: Int,
    z: Array<String>,
}

S {
    x = 1,
    y = -2,
    z = ["cumin"],
}
```

When a struct is applied, `cuminc` checks the types of the given values.
See [Struct](../struct.md) for fields without annotations.

## Typed Function

The arguments of [functions](../fn.md) must be annotated.
