# cumin-py

**cumin-py** は、Python から cumin を使うためのライブラリです。

__注意__:
cumin-py の最新バージョンは、2021 年に公開された 0.0.5 です。
`if` など、このドキュメントにある新しい機能には対応していません。
新しい機能を Python から使うには、[cuminc](cuminc.md) を実行して JSON を読み込みます。

```python
import json
import subprocess

data = json.loads(subprocess.check_output(["cuminc", "./data.cumin"]))
```

## インストール

**cargo** が必要です。

### PyPI から

```bash
$ pip install cumin-py
```

### GitHub から

```bash
$ git clone https://github.com/cympfh/cumin-py
$ cd cumin-py
$ pip install .
```

## 使い方

```python
import cumin

data = cumin.loads("{{three = 1 + 2}}")
# {'three': 3}

data = cumin.load("./data.cumin")
# ファイル `data.cumin` を読み込む
```
