# Environment Variables

`$X` or `${X}` is the value of the environment variable `X`.
The type is always `String`.

```rust
$USER
```

```json
"cympfh"
```

It is an error if the variable is not defined.
`${X:-default}` gives a default value for that case.
The default value is a string without quotations.

```rust
{{
    host = ${CUMIN_HOST:-localhost},
    port = ${CUMIN_PORT:-80} as Nat,
}}
```

```json
{"host": "localhost", "port": 80}
```

If you need another type, convert it by [`as`](as_cast.md).
