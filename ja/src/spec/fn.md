# 関数

## 宣言

関数は `fn` または `let` で宣言します。

```
<function> ::=
      `fn` <name> `(` <args> `)` `=` <expr> `;`
    | `let` <name> `(` <args> `)` `=` <expr> `;`

<name> ::= <identifier>

<args> ::= <empty> | <arg> | <arg> `,` <args>
<arg> ::= <var> `:` <type>
        | <var> `:` <type> `=` <expr>
```

引数の型は必須です。戻り値の型は書きません。

```rust
fn doubled(x: Nat) = x * 2;
doubled(10)
```

```json
20
```

```rust
struct S { x: Int }

fn inc(x: Int) = S { x = x + 1 };
let dec(x: Int) = S(x-1);

[inc(2), dec(2)]
```

```json
[{"x": 3}, {"x": 1}]
```

## 既定値と名前付き引数

[構造体](struct.md)と同じように使えます。

```rust
fn address(host: String, port: Nat = 80) = host + ":" + port as String;

[
    address("a"),
    address("b", 8080),
    address("c", port = 443),
    address(port = 22, host = "d"),
]
```

```json
["a:80", "b:8080", "c:443", "d:22"]
```

## スコープ

関数の中では、関数を宣言した時点の変数が使われます。
引数の既定値も同じです。

```rust
let z = 1;
fn one() = z;  // この z は 1

let z = "2";
fn two() = z;  // この z は "2"

{{
    a = one(),
    b = two(),
}}
```

```json
{"a": 1, "b": "2"}
```

宣言より前で関数を使うことはできません。

```rust
let x = two();  // Error: Cannot resolve name `two`.
fn two() = 2;
```

## 再帰はできない

関数 `f` の定義の中で、`f` 自身は使えません。

```rust
fn f(x: Int) = f(x - 1);
f(1)  // Error: Cannot resolve name `f`.
```

Cumin にはループを持たせない方針のためです。
