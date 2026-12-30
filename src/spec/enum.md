# Enum

Cumin's enum is very simple, like that of the C language.

```rust
enum Z {
    A, B, C,
}

[Z::A, Z::C]
```

```json
["A", "C"]
```

This declaration introduces a new type `Z` and three values
`Z::A`, `Z::B` and `Z::C`.
They become strings in the output.
