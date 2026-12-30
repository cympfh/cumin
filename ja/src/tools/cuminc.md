# cuminc

**cuminc** は cumin のコンパイラです。

## インストール

### 実行ファイル

[GitHub Releases](https://github.com/cympfh/cumin/releases) から、環境に合う実行ファイルをダウンロードします。
Linux（x86_64）、macOS（arm64 と x86_64）、Windows（x86_64）用があります。

### crates.io から

**cargo** が必要です。
cargo のインストールには [rustup](https://www.rust-lang.org/tools/install) を勧めます。

```bash
$ cargo install cumin
```

### GitHub から

```bash
$ git clone https://github.com/cympfh/cumin
$ cd cumin
$ make install
$ export PATH=$PATH:$HOME/.cargo/bin/
$ which cuminc
```

## 使い方

**cuminc** は cumin のデータを JSON または YAML に変換します。指定しなければ JSON になります。

```bash
$ cuminc <file.cumin>
$ cat <file.cumin> | cuminc
```

| オプション | |
|------------|-|
| `-T`, `--type` | 出力形式。`json` または `yaml` |
| `-h`, `--help` | ヘルプを表示する |
| `-V`, `--version` | バージョンを表示する |

### 例

```bash
$ echo '{{three = 1 + 2}}' | cuminc
{"three":3}
```

```bash
$ echo '{{three = 1 + 2}}' | cuminc -T yaml
three: 3
```
