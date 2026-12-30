# ブロック

`{}` は新しいスコープを作ります。
ブロックの中には、cumin のデータ全体と同じものを書けます。

```
<block> ::= `{` <statements> <expression> `}`
<statements> ::= <empty> | <statement> <statements>
```

たとえば、次のコードは正しい cumin のデータです。

```rust
let x = 1;
x + 1
```

そのため、次のように書けます。

```rust
let z = {
    let x = 1;
    x + 1
};
z
```

```json
2
```

`z` の値は `2` で、`x` はブロックの外から見えません。
ブロックは、外に見せたくない変数を作るときや、長い[関数](fn.md)を書くときに便利です。

```rust
fn distance2(x1: Int, y1: Int, x2: Int, y2: Int) = {
    let dx = x1 - x2;
    let dy = y1 - y2;
    dx * dx + dy * dy
};

distance2(0, 0, 3, 4)
```

```json
25
```
