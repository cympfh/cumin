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

[English](./README.md)

Cumin は、構造体と型があり、簡単なプログラムも書ける設定記述言語です。
JSON または YAML に変換して使います。

## ドキュメント

- [言語仕様](https://cympfh.cc/cumin/ja/)（[English](https://cympfh.cc/cumin/)）
- [変更履歴](./CHANGELOG.md)（英語）
- [例](./examples)

[Try Cumin Online](https://cympfh.cc/try-cumin-online/) を使うと、インストールせずに試せます。

## 特徴

- Rust に似た構文
- 構造体と列挙型
- 型によるデータの検査
- 関数、`if`、モジュール

## 例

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

これは [examples/names.cumin](./examples/names.cumin) の内容です。コンパイラ `cuminc` で JSON に変換します。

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

### 関数、プロパティ、配列の要素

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

### `if` 式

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

`$STAGE` は環境変数です。

評価するのは選ばれた側だけですが、型は両側を検査します。
そのため、本番環境用の設定の間違いが、開発環境でも見つかります。

```rust
if $STAGE == "production" { 16 } else { "one" }
// Error: TypeError: Branches have different types: Nat and String
```

詳しくは[ドキュメント](https://cympfh.cc/cumin/ja/spec/if.html)にあります。

### `for` ループは？

ありません。関数の再帰もできません。

Cumin はチューリング完全なプログラミング言語では**ありません**。
簡単なプログラムも書ける設定記述言語です。

## インストール

### コンパイラ cuminc

[Releases](https://github.com/cympfh/cumin/releases) から実行ファイルをダウンロードするか、cargo でビルドします。

```bash
# crates.io からインストールする
$ cargo install cumin

# このリポジトリの最新版をインストールする
$ git clone https://github.com/cympfh/cumin
$ cd cumin
$ make install
```

```bash
$ cuminc data.cumin           # JSON
$ cuminc -T yaml data.cumin   # YAML
$ cat data.cumin | cuminc     # 標準入力から読む
```

### wasm

wasm のパッケージも [Releases](https://github.com/cympfh/cumin/releases) にあります。自分でビルドする手順は次のとおりです。

1. [wasm-pack](https://wasm-bindgen.github.io/wasm-pack/installer/) をインストールする
2. `make wasm` を実行する
3. `pkg/` にパッケージができる

### Python

[cympfh/cumin-py](https://github.com/cympfh/cumin-py) を使います。
古いバージョンの cumin を使っているため、`if` などの新しい機能には対応していません。

## Vim の設定

```vim
Plugin 'rust-lang/rust.vim'
au BufRead,BufNewFile *.cumin set filetype=cumin
au FileType cumin set syntax=rust
```
