# Union 型

## `type` 文

Union 型は `type` で宣言します。
1 つ以上の型を `|` で区切って並べます。

```rust
type T = Int | String;

let xs: Array<T> = [T(1), T("one")];
xs
```

```json
[1, "one"]
```

`T(1)` と `T("one")` はどちらも型 `T` の値なので、1 つの配列に入れられます。

`struct` と組み合わせると、より複雑な型を表せます。

```rust
struct A { a: Nat }
struct B { b: String }
struct C { c: Array<String> }
type T = A | B | C;
```

## Union 型への変換

Union 型の名前は、その型へ変換する**関数**として使えます。

```rust
# struct A { a: Nat }
# struct B { b: String }
# struct C { c: Array<String> }
type T = A | B | C;

let t = T(A(1));  // A -> T
let u = T(C { c = [] });  // C -> T
```

自動で Union 型に変換されることはありません。

```rust
type T = Int | String;
let x: T = 1;  // Error: No ways to cast Nat(1) => UserTyping("T")
```

値を変換できる型が 2 つ以上あるときは、先に書いた型を使います。

## 続けて適用する構文

括弧を減らすための書き方があります。

`A.B(x)` は `A(B(x))`、`A.B{x = y}` は `A(B{x = y})` と同じ意味です。

```rust
# struct A { a: Nat }
# struct B { b: String }
# struct C { c: Array<String> }
type T = A | B | C;

let t = T.A(1);  // T(A(1))
let u = T.C{c=[]};  // T(C { c = [] })
```

## 再帰的な型

Union 型に含まれる構造体は、その Union 型をフィールドに持てます。

```rust
type List = Node | Nil;
struct Node { data: Any, next: List }
struct Nil {}

List.Node(1, List.Node(2, List.Nil()))
```

```json
{"data": 1, "next": {"data": 2, "next": {}}}
```

## 注意

Union 型は集合の和に近いもので、直和型では**ありません**。
たとえば `type T = Int | Int;` が表す値は、`Int` と同じです。
左の `Int` と右の `Int` は区別できません。
