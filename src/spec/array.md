# Array

An array contains zero or more elements in order.
All elements must have the same type.
The type of an array is `Array<T>`, where `T` is the type of the elements.

```rust
[
    1,
    2,
    -3,
    4 - 4,
]
```

The type of this array is `Array<Int>`.

## Element Access

`xs[i]` is the element of `xs` at the index `i`. The first index is 0.

```rust
let xs = [10, 20, 30];
let servers = [
    {{ host = "a", ports = [80, 443] }},
    {{ host = "b", ports = [8080] }},
];

{{
    first = xs[0],
    last = xs[3 - 1],
    port = servers[0].ports[1],
}}
```

```json
{"first": 10, "last": 30, "port": 443}
```

It is an error if the index is out of range or negative.

```rust
[10, 20, 30][3]  // Error: Index Nat(3) is out of range of Array with 3 elements
```

## Functions for Arrays

`concat` joins arrays. The operator `++` does the same for two arrays.
`reverse` reverses an array.

```rust
{{
    a = concat([1], [2, 3], [4]),
    b = [1] ++ [2, 3],
    c = reverse([1, 2, 3]),
}}
```

```json
{"a": [1, 2, 3, 4], "b": [1, 2, 3], "c": [3, 2, 1]}
```
