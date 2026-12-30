# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.12.0] - 2026-12-30

### Added
- Properties of any expression: `S(1).x`, `f(1).x`, `{{ x = 1 }}.x` (#90).
  Before, only those of variables were allowed
- Elements of arrays: `xs[0]` (#91)
- Rust API: `Expr::Index`

### Changed
- Rust edition 2024. The minimum supported Rust version is 1.89 (#94)
- Update nom to 8 and anyhow, serde_json and wasm-bindgen to the latest (#94)
- `cuminc`: replace structopt and serde_yaml, which are deprecated, with clap and serde-saphyr (#94)
  - YAML output has no `---` at the beginning, nor an extra line break at the end.
    Strings like `no` are quoted, for YAML 1.1 parsers

## [0.11.0] - 2026-12-30

### Added
- `if` expression: `if c { x } else if d { y } else { z }` (#86)
  - Only the selected branch is evaluated, but both are type-checked
  - Functions are checked where they are defined
- Rust API: `Expr::If` and the `typecheck` module

### Fixed
- Concatenation of arrays of a struct and of anonymous structs had a wrong type,
  and could not be passed to `Array<Any>`

## [0.10.0] - 2026-12-30

Changes since 0.9.13. Version 0.9.14 was never released.

### Added
- Keyword arguments: `f(1, y = 2)` and `S(1, y = 2)` (#89)
- Properties: `x.y` (#74)
- `Null` value and type (#72)
- wasm binding (#84)
- Prebuilt `cuminc` binaries and the wasm package in GitHub releases (#92)
- Default values of struct fields can use structs defined later (#92)
- Trailing commas and line breaks in function parameters and tuples (#92)
- Empty default values of environment variables: `${X:-}` (#92)

### Changed
These may break existing files (#92).
- Unknown and duplicated keyword arguments are errors
- `use` of a missing or broken module is an error
- `use` in a module looks for the path from the directory of that module first
- Out-of-range conversions such as `-1 as Nat`, and arithmetic overflow, are errors
- Conversion to a tuple type of a different length is an error
- Results containing infinity or NaN are errors, since JSON cannot represent them
- Default arguments of functions are evaluated in the scope where the function is defined
- A struct field with explicit `Any`, such as `x: Any = 1`, accepts any value.
  Use `x = 1` or `x: _ = 1` to infer the type from the default value
- Rust API: struct fields without a type are parsed as `Typing::Infer`, not `Typing::Any`

### Fixed
- `-x + 3` was calculated as `-(x + 3)` (#92)
- Memory usage was exponential in the number of functions (#92)
- Parsing time was exponential in the depth of nesting (#92)
- Panics on division by zero, invalid conversions such as `"abc" as Nat`, too large literals, and missing input files (#92)
- Names starting with a keyword or a type name, such as `trueish` and `Natural`, were parse errors (#92)
- `Float` could not be compared with `Nat` or `Int` by `<`, `<=`, `>` and `>=` (#92)
- `[1] ++ [1.5]` was not equal to `[1, 1.5]` (#92)
- A term with two `as`, such as `2 as Int * 3 as Int * 4`, was a parse error (#92)
- Control characters in strings were not escaped as JSON (#92)
- Default values of struct fields can use enums defined later (#76)
