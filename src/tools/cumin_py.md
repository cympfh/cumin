# cumin-py

**cumin-py** is a Python binding for cumin.

__NOTE__:
The latest version of cumin-py is 0.0.5, released in 2021.
It does not support the newer features in this document, such as `if`.
To use them from Python, run [cuminc](cuminc.md) and load the JSON.

```python
import json
import subprocess

data = json.loads(subprocess.check_output(["cuminc", "./data.cumin"]))
```

## Installation

**cargo** is required.

### From PyPI

```bash
$ pip install cumin-py
```

### From GitHub

```bash
$ git clone https://github.com/cympfh/cumin-py
$ cd cumin-py
$ pip install .
```

## Usage

```python
import cumin

data = cumin.loads("{{three = 1 + 2}}")
# {'three': 3}

data = cumin.load("./data.cumin")
# import file `data.cumin`
```
