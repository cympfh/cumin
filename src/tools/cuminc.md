# cuminc

**cuminc** is the compiler for cumin.

## Installation

### Binaries

Download the binary for your platform from [GitHub Releases](https://github.com/cympfh/cumin/releases).
There are ones for Linux (x86_64), macOS (arm64 and x86_64) and Windows (x86_64).

### From crates.io

**cargo** is required.
It is recommended to use [rustup](https://www.rust-lang.org/tools/install) to install cargo.

```bash
$ cargo install cumin
```

### From GitHub

```bash
$ git clone https://github.com/cympfh/cumin
$ cd cumin
$ make install
$ export PATH=$PATH:$HOME/.cargo/bin/
$ which cuminc
```

## Usage

**cuminc** compiles cumin data into JSON or YAML. The default is JSON.

```bash
$ cuminc <file.cumin>
$ cat <file.cumin> | cuminc
```

| Option | |
|--------|-|
| `-T`, `--type` | Output format: `json` or `yaml` |
| `-h`, `--help` | Print help |
| `-V`, `--version` | Print version |

### Example

```bash
$ echo '{{three = 1 + 2}}' | cuminc
{"three":3}
```

```bash
$ echo '{{three = 1 + 2}}' | cuminc -T yaml
three: 3
```
