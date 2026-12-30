# let

## let 文

`let` は値に名前を付けます。

```rust
let x: Int = 1 + 2;
```

型注釈は省略できます。

```rust
let x = 1 + 2;
```

この文は式 `1 + 2` を計算し、結果に `x` という名前を付けます。
以降の部分では、`x` を値として使えます。

最後の `;` は省略できません。

```
<let> ::= `let` <name> `=` <expression> `;`
        | `let` <name> `:` <type> `=` <expression> `;`

<name> ::= <identifier>
```

## 再宣言

同じ名前を、もう一度宣言できます。
以降は新しい値が使われます。型が違ってもかまいません。

```rust
let x = 1;
// ここでは、x は Nat の 1

let x = "hoge";
// ここでは、x は String の "hoge"

x
```

```json
"hoge"
```
