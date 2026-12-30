# Modules

## Importing Modules

`use` imports all names defined in another file.

```rust
use "./path/to/module.cumin";

User("cympfh")
```

A module is a cumin file. If it has an expression at the end, the value is ignored.

It is an error if the file is not found, or if it has an error.

## Paths

A relative path is searched from

1. the directory of the module, if `use` is in a module
2. the current directory
3. the directory of the file given to `cuminc`

and the first file found is used.

Each file is loaded only once, so modules can import each other.
