# はじめに

[English](https://cympfh.cc/cumin/)

**Cumin** は、JSON や YAML、TOML のような設定記述言語です。
構造体と型があり、簡単なプログラムも書けます。

構文は [Rust](https://www.rust-lang.org/) に似ています。

```rust
/// example.cumin

struct User {
    id: Int,
    name: String,
}

let users = [
    User(1, "cympfh"),
    User(2, "Taro"),
    User(3, "John"),
];

users
```

コンパイラ **cuminc** が、cumin から JSON を生成します。

```bash
$ cuminc ./example.cumin
[{"id":1,"name":"cympfh"},{"id":2,"name":"Taro"},{"id":3,"name":"John"}]
```

Cumin はチューリング完全なプログラミング言語では**ありません**。
関数と `if` はありますが、ループと再帰がないため、コンパイルは必ず終了します。
