# if

`if` は、2 つの値から 1 つを選ぶ式です。

```rust
let workers = if $STAGE == "production" { 16 } else { 1 };
workers
```

```
<if> ::= `if` <condition> <block> `else` <block>
       | `if` <condition> <block> `else` <if>
```

条件の型は `Bool` です。`else` は省略できません。
`else if` を続けて書けます。

```rust
fn size(x: Nat) =
    if x < 10 { "small" }
    else if x < 100 { "medium" }
    else { "large" };

[size(5), size(50), size(500)]
```

```json
["small", "medium", "large"]
```

分岐の中身は[ブロック](blocks.md)なので、文も書けます。
中身が辞書だけなら、外側の波括弧は不要です。

```rust
if true {{ x = 1 }} else {{ x = 2 }}
```

## 評価

選ばれた側だけを評価します。

```rust
let n = 0;
if n == 0 { 0 } else { 100 / n }  // ゼロ除算にならない
```

```json
0
```

## 型検査

評価の前に両側の型を検査します。両側の型は同じでなければなりません。
そのため、本番環境用の設定の間違いが、開発環境でも見つかります。

```rust
if true { 1 } else { "one" }  // Error: Branches have different types: Nat and String
```

分岐の中の未定義の名前や、引数の間違いもエラーになります。

関数の中の `if` は、関数を宣言した時点で検査します。一度も呼ばない関数も対象です。

```rust
fn f(x: Int) = if x == 0 { 0 } else { [x] };  // Error: Branches have different types: Nat and Array(Int)
```

両側が異なる種類の数の場合、結果は範囲の広いほうの型に[変換](typing/natural-cast.md)されます。
違う型の値を返したいときは、[Union 型](typing/union-types.md)を使います。

```rust
type Limit = Nat | String;
if $STAGE == "production" { Limit("unlimited") } else { Limit(10) }
```

`Any` の値と、[辞書](dict.md)のフィールドは、型が分からないため検査しません。

## 注意：条件の中の構造体

条件の中に `S { ... }` を直接書くことはできません。
`{` が分岐の始まりとして扱われるためです。
`S( ... )` と書くか、括弧で囲みます。

```rust
struct S { x: Int }
let s = S(1);

[
    if s == S(1) { "same" } else { "different" },
    if s == (S { x = 2 }) { "same" } else { "different" },
]
```

```json
["same", "different"]
```
