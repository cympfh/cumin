# 配列

配列は、0 個以上の要素を順に並べた値です。
要素の型は、すべて同じでなければなりません。
要素の型が `T` のとき、配列の型は `Array<T>` です。

```rust
[
    1,
    2,
    -3,
    4 - 4,
]
```

この配列の型は `Array<Int>` です。

## 要素の参照

`xs[i]` は、`xs` の `i` 番目の要素です。最初の要素を 0 番目と数えます。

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

添字が範囲外のとき、または負のときはエラーになります。

```rust
[10, 20, 30][3]  // Error: Index Nat(3) is out of range of Array with 3 elements
```

## 配列の関数

`concat` は配列を連結します。2 つの配列なら、演算子 `++` も使えます。
`reverse` は要素の順序を逆にします。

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
