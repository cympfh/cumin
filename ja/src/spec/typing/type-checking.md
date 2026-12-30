# 型検査

型は、値を評価するときに検査します。
[`if`](../if.md) だけは、評価の前に両側の分岐を検査します。

## 配列

JSON の配列には、いろいろな型の値を混ぜられます。

```
[1, 3.14, ["cumin"]]
```

しかし、これは間違いのもとになります。
Cumin の配列には、同じ型の値だけを入れられます。

```rust
[1, 3.14, ["cumin"]]  // Error
```

次のエラーになります。

```
Error: Cannot infer type of Array([Nat(1), Float(3.14), Array(String, [Str("cumin")])]); Hint: Array cannot contain values with different types.
```

## Any 型

`Any` は、すべての値を含む型です。

```rust
let x: Any = 100;
```

`100` は `Nat` なので、`cuminc` はこの `x` を `Nat` として扱います。
型注釈を省略した `let` 文と同じ意味です。

`Array<Any>` は、何かの配列を表す型です。

```rust
let xs: Array<Any> = [
    1, 2, 3
];
```

`xs` は配列で、要素は `Nat` です。そのため、`xs` の型は `Array<Nat>` になります。
`_` は `Any` の別名なので、`Array<_>` とも書けます。

構造体のフィールドを `Any` にするのは**安全ではありません**。

```rust
struct Data {
    data: Any,
}

let x = Data(1);          // Nat
let y = Data(3.14);       // Float
let z = Data(["cumin"]);  // Array<String>

[x, y, z]
```

`cuminc` は、`x`、`y`、`z` がどれも `Data` であることだけを確かめ、`data` の型は無視します。
3 つは同じ型なので、1 つの配列に入れられます。

値の型の候補が決まっているなら、[Union 型](union-types.md)のほうが安全です。
