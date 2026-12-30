# 構造体（struct）

## 宣言

`struct` で新しい型を定義します。

```rust
struct X {
    x: Int,
    n: Nat,
    s: String,
}
```

末尾のカンマは、付けても付けなくてもかまいません。これは cumin のどの構文でも同じです。

```
<struct> ::= `struct` <id> `{` <fields> `}`
<fields> ::= <empty> | <field> | <field> `,` <fields>
<field> ::= <id>
          | <id> `:` <type>
          | <id> `=` <expression>
          | <id> `:` <type> `=` <expression>
```

## 値を作る

宣言した構造体の名前に値を渡すと、その構造体の値を作れます。
渡す値には、任意の式を書けます。

```rust
struct X { x: Int, n: Nat, s: String }

let n = 3;
X(12 * 3, n, "yel" + "low")
```

```json
{"x": 36, "n": 3, "s": "yellow"}
```

フィールドの名前を指定して渡すこともできます。その場合、順序は自由です。

```rust
struct X { x: Int, n: Nat, s: String }

X { s = "yellow", n = 123, x = 0 }
```

`X( )` と `X{ }` の意味は同じです。2 つの渡し方は混ぜて使えます。
混ぜるときは、名前を指定する値を後ろに置きます。

```rust
struct X { x: Int, n: Nat, s: String }

X(0, s = "yellow", n = 123)
```

存在しないフィールドを渡した場合、同じフィールドを二度渡した場合、フィールドが足りない場合はエラーになります。

```rust
struct X { x: Int, n: Nat, s: String }

X(0, 123, name = "yellow")  // Error: Not supplied Argument `s` for `X`
```

## 既定値

フィールドには既定値を設定できます。既定値のあるフィールドは省略できます。

```rust
struct X {
    x: Int,
    n: Nat = 0,
    s: String,
}

X { s = "yellow", x = 0 }
```

```json
{"x": 0, "n": 0, "s": "yellow"}
```

既定値には、ほかの構造体と列挙型を使えます。後で宣言するものも使えます。
変数と関数は使えません。

```rust
struct Server { address: Address = Address("localhost") }
struct Address { host: String, port: Nat = 80 }

Server()
```

```json
{"address": {"host": "localhost", "port": 80}}
```

## フィールドの型

フィールドの型は省略できます。
既定値があれば、その値から型を推論します。

```rust
struct X { n = 0 }

X("zero")  // Error: No ways to cast Str("zero") => Nat
```

既定値もなければ、任意の値を受け取ります。
`x: Any` と書いた場合は、既定値の有無によらず任意の値を受け取ります。

## プロパティ

`.` でフィールドの値を参照します。

```rust
struct Point { x: Int, y: Int }
struct Line { from: Point, to: Point }

let line = Line(Point(0, 0), Point(3, 4));
line.to.x + Point(1, 2).y
```

```json
5
```
