# Tuple

Tuples can have values of different types.

```rust
let x: (Nat, String) = (1, "str");
x
```

```json
[1, "str"]
```

`x` is a pair of `Nat` and `String`, and its type is `(Nat, String)`.
Tuples become arrays in the output.

A tuple is a kind of struct which has no field names.
There is no way to take an element of a tuple.
If you need it, use a [struct](struct.md).
