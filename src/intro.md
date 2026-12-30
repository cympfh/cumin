# Introduction

[日本語版](https://cympfh.cc/cumin/ja/)

**Cumin** is a configuration language like JSON, YAML or TOML,
but it is mini-programmable, structured and typed.

Cumin has [Rust](https://www.rust-lang.org/)-like syntax.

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

The compiler **cuminc** generates JSON from cumin.

```bash
$ cuminc ./example.cumin
[{"id":1,"name":"cympfh"},{"id":2,"name":"Taro"},{"id":3,"name":"John"}]
```

Cumin is **not** a Turing-complete programming language.
It has functions and `if`, but neither loops nor recursion,
so compilation always terminates.
