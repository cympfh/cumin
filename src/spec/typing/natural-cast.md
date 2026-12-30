# Natural Cast

For types `S` and `T`,
`S -> T` denotes that `S` can be casted to `T` naturally.

It means that the following code is valid when `x` has type `S`:

```
let y: T = x;
```

`->` is transitive.
We write `S -> T -> U` for `S -> T`, `T -> U` and `S -> U`.

## Numbers

```
Nat -> Int -> Float
```

Any natural number can be regarded as an integer, and as a floating point number.
But the inverse doesn't hold.

`Nat` has larger numbers than `Int`. It is an error to cast them to `Int`.

## Any

For any type `S`, `S -> Any`.

## Composite Types

If `S -> T`,

- `Array<S> -> Array<T>`
- `Option<S> -> Option<T>`

Tuples of the same length are casted for each element.

```rust
let xs: Array<Float> = [1, 2];
let t: (Int, Float) = (1, 2);
```
