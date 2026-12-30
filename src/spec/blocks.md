# blocks

`{}` makes a new scope.
In a block, you can write whole cumin data.

```
<block> ::= `{` <statements> <expression> `}`
<statements> ::= <empty> | <statement> <statements>
```

For example, the following code is valid cumin data.

```rust
let x = 1;
x + 1
```

So, you can write

```rust
let z = {
    let x = 1;
    x + 1
};
z
```

```json
2
```

Here, `z` is `2`, and `x` is invisible from the outside.
Blocks are useful to make private variables, and to write long [functions](fn.md).

```rust
fn distance2(x1: Int, y1: Int, x2: Int, y2: Int) = {
    let dx = x1 - x2;
    let dy = y1 - y2;
    dx * dx + dy * dy
};

distance2(0, 0, 3, 4)
```

```json
25
```
