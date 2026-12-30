# Type Checking

Types are checked when values are evaluated.
In addition, both branches of [`if`](../if.md) are checked before evaluation.

## Array

In JSON, arrays can contain various values.

```
[1, 3.14, ["cumin"]]
```

But this is error-prone.
In cumin, arrays must contain values of the same type.

```rust
[1, 3.14, ["cumin"]]  // Error
```

This is the message:

```
Error: Cannot infer type of Array([Nat(1), Float(3.14), Array(String, [Str("cumin")])]); Hint: Array cannot contain values with different types.
```

## Any Type

`Any` is the top type.

```rust
let x: Any = 100;
```

`cuminc` still knows that `x` is `Nat`, because `100` is `Nat`.
This is equivalent to the `let` statement without the type annotation.

`Array<Any>` is a type for arrays of something.

```rust
let xs: Array<Any> = [
    1, 2, 3
];
```

`xs` is an array, and the elements are `Nat`. So `xs` is `Array<Nat>`.
Because `_` is an alias for `Any`, you can write `Array<_>` too.

It is **unsafe** to declare struct fields as `Any`.

```rust
struct Data {
    data: Any,
}

let x = Data(1);          // Nat
let y = Data(3.14);       // Float
let z = Data(["cumin"]);  // Array<String>

[x, y, z]
```

`cuminc` knows only that `x`, `y` and `z` are `Data`, and ignores the types of `data`.
So they have the same type, and an array can contain them.

[Union types](union-types.md) are safer, when you know the possible types.
