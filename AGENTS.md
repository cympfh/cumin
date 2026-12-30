# AGENTS.md

This file provides guidance to coding agents when working with code in this repository.

Cumin is a typed, mini-programmable configuration language that compiles to JSON/YAML. It is deliberately not Turing-complete: no loops, no recursion. The crate ships a library, the `cuminc` CLI, and a wasm binding.

## Commands

```bash
cargo build
cargo test                                   # unit, language and CLI tests
cargo test --test language power             # single test
cargo fmt -- --check                         # CI fails if this fails
cargo run -- examples/names.cumin            # compile a file; reads stdin if omitted
cargo run -- -T yaml examples/names.cumin    # YAML output
make wasm                                    # needs wasm-pack; outputs pkg/
```

### Documents

- `README.md` and `README.ja.md` have the same contents. `cargo test` compiles their ```` ```rust ```` blocks.
- The language spec (https://cympfh.cc/cumin/, English and Japanese) is in the branch `gh-pages`. `make check` there compiles the examples, and `make build` generates `docs/`.
- The playground is https://github.com/cympfh/try-cumin-online. `make build` there takes the wasm from `../cumin`.

Update them when the language changes.

### Release

Pushing a tag equal to `version` in `Cargo.toml` (no `v` prefix) runs `.github/workflows/release.yml`, which creates a GitHub release with `cuminc` binaries and the wasm package. It publishes to crates.io only if the repository variable `CRATES_IO_PUBLISH` is `true`.

### Tests

- `tests/language.rs`: black-box language tests (source in, JSON or error out). Prefer adding here.
- `tests/cuminc.rs`: the CLI, every file in `examples/`, and the examples in `README.md` and `README.ja.md`.
- `tests/wasm.js`: the package built by `make wasm` (`node tests/wasm.js`).
- `mod test_*` in `src/`: parser ASTs and evaluator internals.

In `examples/`, `X.cumin` + `X.json` is the expected output, `X.cumin` + `X.fail` must fail to compile, and `X.env` holds environment variables for the run.

`make test` also runs `examples/test.sh`, which needs `jq`, uses the `cuminc` installed on `PATH` (**not** the working tree) and exits 0 even when examples fail.

## Architecture

Pipeline: source → `parser::cumin::cumin` (nom 8) → `Cumin(Vec<Statement>, Expr)` → `eval::eval_cumin` → `Value` → `JSON::from_cumin` → `stringify`. YAML is produced by the CLI re-parsing the JSON string.

**Parser** (`src/parser/`)
- A program is statements followed by one optional final expression (`Null` if absent). `{ ... }` blocks are nested `Cumin` programs.
- Parsing stops at the first thing it cannot read and returns the remainder as `rest`; callers must check that `rest` is empty.
- Alternatives in `alt((...))` are order-sensitive (longer operators first, e.g. `**` before `*`; `apply_expr` before variables), and must not parse the same sub-expression twice: that is exponential in nesting depth.
- `factor` parses a `primary` followed by any number of `.name` and `[index]`, so they work on any expression.
- Use the helpers in `util.rs` (`keyword`, `symbol`, `lexeme`, `comma_list`); a bare `tag("true")` also matches the start of `trueish`.
- Struct application and function calls both parse to `Expr::Apply(name, args, kwargs)`; `x.f(y)` becomes nested `Apply`, not a method call. `!=`, `>`, `<=`, `>=` are desugared into `Equal`/`Less`/`Not`.

**Evaluator** (`src/eval.rs`)
- `eval_cumin` makes several passes: `type`/`enum`, then `struct` (defaults are evaluated here, in any order, by retrying those that use a not-yet-ready struct; they cannot use variables, functions or imports of the same scope), then `let`/`fn`/`use` in source order. Types are therefore hoisted, while variables and functions are not: a function captures a clone of `Environ` at its definition, so it cannot see itself or later definitions. Its default arguments are evaluated in that environment too.
- `Apply` resolves names in this order: builtins (`Some`, `not`, `concat`, `reverse`), structs, union types, functions. A new builtin needs an arm in `apply`, with the implementation in `src/builtins.rs`, and another in `infer_apply` (`src/typecheck.rs`); without the latter, using it in `if` is an `Cannot resolve name` error.
- `use "path"` evaluates the module into the same `Environ`, once per file. Paths are tried relative to the importing module's directory, then the working directory, then the input file's directory. A missing or unparsable module is an error.
- `Environ::wasm()` ignores imports (with a message on stderr) and has no environment variables. `compile` in `src/lib.rs` is the wasm entry point and returns errors as strings.

**Types** (`src/parser/typing.rs`, `src/parser/value.rs`)
- `Typing::unify` finds the common type (`Nat` → `Int` → `Float`; `Any` is the identity); used for arrays and equality.
- `Value::cast` is the implicit, safe conversion applied to annotations, fields and arguments. `Value::coerce` is the explicit `as` conversion, and falls back to `cast`. Out-of-range conversions and arithmetic overflow are errors, never wrapping.
- A struct field without a type (or with `_`) is parsed as `Typing::Infer` and takes the type of its default value; an explicit `Any` accepts anything.
- Union types (`type T = A | B`) are built by calling `T(x)`: the first variant that `x` casts to wins, giving `Value::Wrapped`.

**Type checking of `if`** (`src/typecheck.rs`)
- Only `if` is checked statically: `infer` runs on both branches before one is evaluated, and on function bodies at their definition. Mistakes outside of `if` are still found by evaluation.
- `infer` must report only definite mistakes. When a type depends on a value, return `Type::Unknown` or `Type::Number`; the evaluated value must always be castable to the inferred type, since `if` casts its result to it.
- So `infer` mirrors `eval_expr`: a change of evaluation rules needs the same change there. `if c { e } else { e }` must always equal `e`.
- In the condition, `S { ... }` is not parsed outside of brackets (`BRACE = false` in `expr.rs`), because `if x { ... }` would begin with it.

Adding syntax usually touches the `Expr`/`Statement` enum, its parser, `eval.rs` and `typecheck.rs`; a new `Value` variant also needs `type_of`, `cast` and `JSON::from_cumin`.
