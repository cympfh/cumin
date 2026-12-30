<p align="center">
    <img src="https://user-images.githubusercontent.com/2749629/108620455-ad24e400-746f-11eb-85b9-dfec1b8f8457.png" alt="Cumin" />
</p>

<p align="center">
    <a href="https://crates.io/crates/cumin"><img src="https://img.shields.io/crates/v/cumin.svg" alt="crates.io" /></a>
    <a href="https://github.com/cympfh/cumin/actions"><img src="https://github.com/cympfh/cumin/workflows/test/badge.svg" /></a>
    <a href="https://github.com/cympfh/cumin/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/cumin.svg" /></a>
</p>

<p align="center">
    <a href="https://cympfh.cc/try-cumin-online/">
      <img src="https://img.shields.io/static/v1?label=+&message=Try%20Cumin%20Online&color=green" />
    </a>
</p>

[日本語](./README.ja.md)

Cumin is a Structured, Typed and Mini-Programmable Configuration Language.
It is compiled to JSON or YAML.

## Documents

- [Language spec](https://cympfh.cc/cumin/) ([日本語](https://cympfh.cc/cumin/ja/))
- [CHANGELOG](./CHANGELOG.md)
- [Examples](./examples)

You can [try cumin online](https://cympfh.cc/try-cumin-online/) without installation.

## Features

- Rust-like Syntax
- Structured
    - struct, enum
- Typed
    - Validated Data
- Mini-Programmable
    - functions, `if`, modules

## Language Example

```rust
struct UserRecord {
    id: Int,
    name: Option<String> = None,
    region: Region = Region::Unknown,
}

enum Region {
    Unknown,
    East,
    West,
}

[
    UserRecord(1, Some("cympfh"), Region::East),
    UserRecord { id = 2, name = Some("Alan"), region = Region::West, },
    UserRecord { id = 3, name = Some("Bob") },
    UserRecord { id = 4, region = Region::East },
]
```

This is [examples/names.cumin](./examples/names.cumin). The compiler `cuminc` converts it to JSON.

```bash
$ cuminc ./examples/names.cumin | jq .
[
  {
    "id": 1,
    "name": "cympfh",
    "region": "East"
  },
  {
    "id": 2,
    "name": "Alan",
    "region": "West"
  },
  {
    "id": 3,
    "name": "Bob",
    "region": "Unknown"
  },
  {
    "id": 4,
    "name": null,
    "region": "East"
  }
]
```

### Functions, properties and elements

```rust
struct Server { host: String, port: Nat = 80 }

fn url(s: Server) = "http://" + s.host + ":" + s.port as String;

let servers = [
    Server("a.example.com"),
    Server("b.example.com", port = 8080),
];

{{
    first = url(servers[0]),
    second = url(servers[1]),
}}
```

### `if` expression

```rust
let workers = if $STAGE == "production" { 16 } else { 1 };

fn size(x: Nat) =
    if x < 10 { "small" }
    else if x < 100 { "medium" }
    else { "large" };

{{
    workers = workers,
    size = size(workers),
}}
```

`$STAGE` is an environment variable.

Only the selected branch is evaluated, but both are type-checked.
So a mistake in the settings for production is found in development too.

```rust
if $STAGE == "production" { 16 } else { "one" }
// Error: TypeError: Branches have different types: Nat and String
```

See [the document](https://cympfh.cc/cumin/spec/if.html) for details.

### Where is `for` loop?

No. Functions cannot be recursive, either.

Cumin is **not** Turing-Complete Programming Language.
Just (mini-Programmable) Configuration Language.

## Installation

### cuminc command as a compiler

Download a binary from [Releases](https://github.com/cympfh/cumin/releases), or build it with cargo.

```bash
# Install from crates.io
$ cargo install cumin

# from this Repository HEAD
$ git clone https://github.com/cympfh/cumin
$ cd cumin
$ make install
```

```bash
$ cuminc data.cumin           # JSON
$ cuminc -T yaml data.cumin   # YAML
$ cat data.cumin | cuminc     # from stdin
```

### wasm

The wasm package is in [Releases](https://github.com/cympfh/cumin/releases) too. To build it,

- Install `wasm-pack`,
  - https://wasm-bindgen.github.io/wasm-pack/installer/
- Run `make wasm`,
- Package `pkg/` produced.

### Python bind

See [cympfh/cumin-py](https://github.com/cympfh/cumin-py).
It uses an old version of cumin, and does not support newer features such as `if`.

## For Vim Users

```vim
Plugin 'rust-lang/rust.vim'
au BufRead,BufNewFile *.cumin set filetype=cumin
au FileType cumin set syntax=rust
```
