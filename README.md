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

Cumin is a Structured, Typed and Mini-Programmable Configuration Language.

## Documents

- [cympfh.cc/cumin, English](https://cympfh.cc/cumin)
- [v0.9.10 マニュアル, 日本語](https://zenn.dev/cympfh/books/cumin-book-v0910)

## Features

- Rust-like Syntax
- Structured
    - struct, enum
- Typed
    - Validated Data
- Mini-Programmable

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

- `if` is an expression, so `else` is required.
- Only the selected branch is evaluated.
- Both branches are type-checked, and must have the same type.
  A mistake in the settings for production is found also in development.

```rust
if $STAGE == "production" { 16 } else { "one" }
// Error: TypeError: Branches have different types: Nat and String (in an `if` expression)
```

`fn` is checked where it is defined, even if it is never called.
Values of type `Any` and fields of `{{ ... }}` are not checked, because their types are unknown.
When you need values of different types, use a union type.

```rust
type Limit = Nat | String;
if $STAGE == "production" { Limit("unlimited") } else { Limit(10) }
```

### Where is `for` loop?

No. Functions cannot be recursive, either.

Cumin is **not** Turing-Complete Programming Language.
Just (mini-Programmable) Configuration Language.

## Installation

### cuminc command as a compiler

```bash
# Install from crates.io
$ cargo install cumin

# from this Repository HEAD
$ git clone https://github.com/cympfh/cumin
$ cd cumin
$ make install
```

### wasm

This code contains wasm bind.

- Install `wasm-pack`,
  - https://wasm-bindgen.github.io/wasm-pack/installer/
- Run `make wasm`,
- Package `pkg/` produced.

### Python bind

See [cympfh/cumin-py](https://github.com/cympfh/cumin-py).

## cuminc Compiler

Cumin Compiler `cuminc` converts to JSON from Cumin.

```bash
$ cuminc ./examples/names.cumin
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

## For Vim Users

```vim
Plugin 'rust-lang/rust.vim'
au BufRead,BufNewFile *.cumin set filetype=cumin
au FileType cumin set syntax=rust
```

