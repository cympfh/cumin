# 環境変数

`$X` または `${X}` は、環境変数 `X` の値です。
型は必ず `String` です。

```rust
$USER
```

```json
"cympfh"
```

環境変数が定義されていなければエラーになります。
`${X:-default}` と書くと、定義されていないときの既定値を指定できます。
既定値は文字列で、引用符は付けません。

```rust
{{
    host = ${CUMIN_HOST:-localhost},
    port = ${CUMIN_PORT:-80} as Nat,
}}
```

```json
{"host": "localhost", "port": 80}
```

ほかの型の値が必要なときは、[`as`](as_cast.md) で変換します。
