//! Black-box tests: Cumin source text in, JSON text (or an error) out.

use cumin::eval::eval;
use cumin::parser::cumin::cumin;

fn compile(code: &str) -> Result<String, String> {
    match cumin(code) {
        Ok(("", ast)) => eval(ast, None)
            .map(|json| json.stringify())
            .map_err(|err| err.to_string()),
        Ok((rest, _)) => Err(format!("parsing stopped at `{}`", rest)),
        Err(err) => Err(format!("parsing failed: {:?}", err)),
    }
}

macro_rules! ok {
    ($($code:expr => $json:expr),+ $(,)?) => {
        $(assert_eq!(compile($code), Ok($json.to_string()), "code: {}", $code);)+
    };
}

macro_rules! err {
    ($($code:expr),+ $(,)?) => {
        $(assert!(compile($code).is_err(), "code: {} => {:?}", $code, compile($code));)+
    };
}

#[test]
fn numeric_promotion() {
    ok!(
        "[1 + 2, 5 - 2, 2 * 3, 7 / 2, 7 % 4, 2 ** 3]" => "[3,3,6,3,3,8]",
        "2 - 5" => "-3",
        "[1 + -2, 1 - -2, 2 * -3, 7 / -2, 7 % -4]" => "[-1,3,-6,-3,3]",
        "[-2 + 1, -2 - 1, -2 * 3, -7 / 2, -7 % 4]" => "[-1,-3,-6,-3,-3]",
        "[-2 + -1, -2 - -1, -2 * -3, -7 / -2, -7 % -4]" => "[-3,-1,6,3,-3]",
        "[1 + 0.5, 1 - 0.5, 1 * 0.5, 1 / 0.5, 1 % 0.75]" => "[1.5,0.5,0.5,2,0.25]",
        "[0.5 + 1, 0.5 - 1, 0.5 * 3, 0.5 / 2, 2.5 % 2]" => "[1.5,-0.5,1.5,0.25,0.5]",
        "[-1 + 0.5, 0.5 + -1, 0.5 + 0.25]" => "[-0.5,-0.5,0.75]",
        "\"a\" + \"b\"" => "\"ab\"",
    );
    err!(
        "1 + \"a\"",
        "\"a\" - \"b\"",
        "true + 1",
        "-\"a\"",
        "[1] * 2"
    );
}

#[test]
fn power() {
    ok!(
        "2 ** 10" => "1024",
        "-2 ** 3" => "-8",
        "2 ** -1" => "0.5",
        "-2 ** -1" => "-0.5",
        "0.5 ** 2" => "0.25",
        "0.5 ** -1" => "2",
        "4 ** 0.5" => "2",
        "2 ** 3 ** 2" => "64",
    );
}

#[test]
fn boolean_operators() {
    ok!(
        "[not true, not(false), true and false, true or false, true xor true]"
            => "[false,true,false,true,false]",
        "false and false or true" => "true",
    );
    err!("true and 1", "1 or true", "1 xor 1", "not 1");
}

#[test]
fn comparison() {
    ok!(
        "[1 < 2, 2 < 1, 1 <= 1, 1 > 2, 1 >= 1, 1 == 1, 1 != 1]"
            => "[true,false,true,false,true,true,false]",
        "[-1 < 1, 1 < -1, -2 < -1, 0.5 < 1.5]" => "[true,false,true,true]",
    );
    err!("1 < \"a\"", "true < false", "1 == \"a\"");
}

/// Regression: only `==` accepted a mix of Float and other numbers.
#[test]
fn comparison_promotes_to_float() {
    ok!(
        "[1 < 1.5, 1.5 < 2, -1 < 0.5, 0.5 < -1, 1.5 >= 1]" => "[true,true,true,false,true]"
    );
}

/// Regression: `-x + 3` was parsed as `-(x + 3)`.
#[test]
fn unary_minus_precedence() {
    ok!(
        "let x = 1; -x + 3" => "2",
        "let x = 1; -x - 3" => "-4",
        "-(1) + 3" => "2",
        "let x = 3; 6 / -x / 2" => "-1",
        "let x = 3; 2 * -x + 10" => "4",
        "let x = 2; -x ** 2" => "-4",
        "let f(x: Int) = x; -f(1) + 3" => "2",
        "-(-2)" => "2",
    );
}

/// Regression: these used to panic (or wrap silently in release builds).
#[test]
fn arithmetic_failures_are_errors() {
    err!(
        "1 / 0",
        "1 % 0",
        "-1 / 0",
        "2 ** 200",
        "-2 ** 200",
        "2 ** 4294967296",
        "340282366920938463463374607431768211455 + 1",
        "340282366920938463463374607431768211455 * 2",
        "340282366920938463463374607431768211455 + -1",
        "0 - 340282366920938463463374607431768211455",
        "-(340282366920938463463374607431768211455)",
    );
    ok!(
        "340282366920938463463374607431768211454 + 1" => "340282366920938463463374607431768211455",
        "340282366920938463463374607431768211454 - 340282366920938463463374607431768211455" => "-1",
    );
}

/// Regression: too large literals used to panic.
#[test]
fn literal_range() {
    ok!(
        "340282366920938463463374607431768211455" => "340282366920938463463374607431768211455",
        "-170141183460469231731687303715884105728" => "-170141183460469231731687303715884105728",
    );
    err!(
        "340282366920938463463374607431768211456",
        "-170141183460469231731687303715884105729",
    );
}

/// Regression: `inf` and `NaN` were printed, which is not JSON.
#[test]
fn non_finite_floats_are_errors() {
    err!(
        "1.0 / 0.0",
        "[0.0 / 0.0]",
        "{{ x = Some(1 / 0.0) }}",
        "\"inf\" as Float"
    );
}

#[test]
fn as_conversion() {
    ok!(
        "[3 as String, -3 as String, 1.5 as String]" => "[\"3\",\"-3\",\"1.5\"]",
        "[\"4\" as Nat, 3 as Nat, 1.9 as Nat]" => "[4,3,1]",
        "[\"-4\" as Int, 3 as Int, -1.9 as Int]" => "[-4,3,-1]",
        "\"1.5\" as Float" => "1.5",
        "[\"true\" as Bool, \"false\" as Bool]" => "[true,false]",
    );
    err!("\"abc\" as Bool", "true as Int", "1 as Array<Int>");
}

/// Regression: unparsable strings panicked, out-of-range numbers wrapped around.
#[test]
fn invalid_as_conversion_is_error() {
    err!(
        "\"abc\" as Nat",
        "\"-1\" as Nat",
        "\"abc\" as Int",
        "\"abc\" as Float",
        "-1 as Nat",
        "-1.5 as Nat",
        "(10.0 ** 50) as Nat",
        "(10.0 ** 50) as Int",
        "340282366920938463463374607431768211455 as Int",
        "let x: Int = 340282366920938463463374607431768211455; x",
    );
}

/// Regression: `trueish` was read as `true` followed by garbage, and so on.
#[test]
fn names_may_start_with_keywords() {
    ok!(
        "let trueish = 1; trueish" => "1",
        "let falsey = 1; falsey" => "1",
        "let Nonexist = 1; Nonexist" => "1",
        "let Nullx = 1; Nullx" => "1",
        "let notable = 1; notable" => "1",
        "let letter = 1; letter" => "1",
        "let order = 1; let android = 2; order + android" => "3",
        "enum Nonexist { A } Nonexist::A" => "\"A\"",
        "struct Natural { x: Int } let x: Natural = Natural(1); x" => "{\"x\":1}",
        "enum Nullable { A } let x: Nullable = Nullable::A; x" => "\"A\"",
        "type Integer = Int; let x: Array<Integer> = [Integer(1)]; x" => "[1]",
        "struct _S { x: Int } let x: _S = _S(1); x" => "{\"x\":1}",
    );
    err!(
        "letx = 1; x",
        "true order",
        "let x: Integer = 1; x",
        "struct Anything { x: Int } let y: Anything = 3; y",
    );
}

/// Regression: strings were escaped by Rust rules (`\u{1}`), not by JSON rules.
#[test]
fn strings_are_json() {
    ok!(
        "\"\u{1}\u{200b}\"" => "\"\\u0001\u{200b}\"",
        "\"日本 'x' \\\\ \\\" \\n\\r\\t\"" => "\"日本 'x' \\\\ \\\" \\n\\r\\t\"",
    );
}

#[test]
fn env_default() {
    ok!(
        "${CUMIN_TEST_UNDEFINED:-x y}" => "\"x y\"",
        // Regression: the empty default was a parse error.
        "${CUMIN_TEST_UNDEFINED:-}" => "\"\"",
    );
    err!("$CUMIN_TEST_UNDEFINED", "${CUMIN_TEST_UNDEFINED}");
}

#[test]
fn tuples() {
    ok!(
        "(1, \"a\")" => "[1,\"a\"]",
        "let t: (Int, Float) = (1, 2); t" => "[1,2]",
        "(1, 2) == (1, 2)" => "true",
        // Regression: spaces and trailing commas were parse errors.
        "( 1, 2 )" => "[1,2]",
        "(1, 2,)" => "[1,2]",
        "(\n  1, // one\n  2, // two\n)" => "[1,2]",
        "let t: ( Int , Int ) = (1, 2); t" => "[1,2]",
        "( 1 )" => "1",
    );
}

/// Regression: extra elements were dropped, missing ones were ignored.
#[test]
fn tuple_length_must_match() {
    err!(
        "let t: (Int, Int) = (1, 2, 3); t",
        "let t: (Int, Int, Int) = (1, 2); t",
        "(1, 2, 3) as (Int, Float)",
    );
}

#[test]
fn arrays() {
    ok!(
        "[1, 1.5]" => "[1,1.5]",
        "[[], [1]] == [[], [1]]" => "true",
        "[None, Some(1)]" => "[null,1]",
        "[1] ++ [-1]" => "[1,-1]",
        // Regression: concat did not cast elements to the unified type.
        "[1] ++ [1.5] == [1, 1.5]" => "true",
        "concat([1], [-1]) == [1, -1]" => "true",
    );
    err!(
        "[1, \"a\"]",
        "[1] ++ [\"a\"]",
        "[1] ++ 1",
        "reverse(1)",
        "reverse()",
        "reverse([], [])"
    );
}

#[test]
fn struct_arguments() {
    ok!(
        "struct S { x: Int, y: Int = 5 } [S(1), S(1, 2), S(1, y = 3), S { y = 4, x = 1 }]"
            => "[{\"x\":1,\"y\":5},{\"x\":1,\"y\":2},{\"x\":1,\"y\":3},{\"x\":1,\"y\":4}]",
    );
    err!(
        "struct S { x: Int } S()",
        "struct S { x: Int } S(1, 2)",
        "struct S { x: Int } S(\"a\")",
        "struct S { x: Int, x: Int } 1",
        "{{ x = 1, x = 2 }}",
        "S(1)",
    );
}

/// Regression: keyword arguments that match nothing were silently dropped.
#[test]
fn invalid_keyword_arguments_are_errors() {
    err!(
        "struct S { x: Int, y: Int = 0 } S { x = 1, yy = 2 }",
        "struct S { x: Int } S(1, x = 2)",
        "struct S { x: Int } S(x = 1, x = 2)",
        "fn f(x: Int, y: Int = 0) = x; f(1, yy = 2)",
        "fn f(x: Int) = x; f(1, x = 2)",
        "fn f(x: Int) = x; f(x = 1, x = 2)",
        "type T = Int; T(1, x = 2)",
        "Some(1, x = 2)",
        "not(true, x = 2)",
        "concat([1], x = [2])",
        "reverse([1], x = [2])",
    );
}

#[test]
fn functions() {
    ok!(
        "fn f(x: Int) = x + 1; fn g(x: Int) = f(f(x)); g(1)" => "3",
        "let a = 1; fn f() = a; let a = 2; f()" => "1",
        // Regression: line breaks inside `(` `)` and trailing commas were parse errors.
        "fn f(\n  x: Int, // first\n  y: Int = 2,\n) = x + y; f(1)" => "3",
        "let f( x: Int ) = x; f(1)" => "1",
        "fn f( ) = 1; f( )" => "1",
    );
    err!(
        "fn f(x: Int) = f(x); f(1)",
        "fn f(x: Int) = x; f()",
        "fn f(x: Int) = x; f(1, 2)",
        "fn f(x) = x; f(1)",
    );
}

/// Regression: defaults were evaluated where the function was called.
#[test]
fn function_defaults_use_the_defining_scope() {
    ok!(
        "let d = 1; fn f(x: Int = d) = x; { let d = 2; f() }" => "1",
        "let d = 1; fn f(x: Int = d) = x; let d = 2; f()" => "1",
    );
}

#[test]
fn blocks_and_properties() {
    ok!(
        "let x = 1; let y = { let x = 2; x + 1 }; x + y" => "4",
        "{ {{ x = { let y = 1; y } }} }" => "{\"x\":1}",
        "let a = {{ x = {{ y = 1 }} }}; a.x.y" => "1",
        "// nothing" => "null",
    );
    err!(
        "let a = {{ x = 1 }}; a.y",
        "let a = [1]; a.x",
        "{ let x = 1; x } + x"
    );
}

#[test]
fn union_types() {
    ok!(
        "type T = Int | String; [T(1), T(\"a\")]" => "[1,\"a\"]",
        "type T = Array<T> | Int; T([T(1)])" => "[1]",
        "type L = N | E; struct N { v: Any, n: L } struct E {} L.N(1, L.E())"
            => "{\"v\":1,\"n\":{}}",
    );
    err!(
        "type T = Int | String; T(1.5)",
        "type T = Int | String; let x: T = 1; x",
        "type T = Int; T()",
    );
}

/// Regression: parsing time grew about sixfold for each level of nesting.
#[test]
fn deep_nesting_parses_quickly() {
    let n = 30;
    for (open, close) in &[
        ("(", ")"),
        ("[", "]"),
        ("{", "}"),
        ("Some(", ")"),
        ("{{x=", "}}"),
    ] {
        let code = format!("{}1{}", open.repeat(n), close.repeat(n));
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(compile(&code).is_ok()));
        let result = rx.recv_timeout(std::time::Duration::from_secs(10));
        assert_eq!(result, Ok(true), "nested `{}`", open);
    }
}

/// Regression: memory usage doubled for each function (20 functions needed over 6 GB).
#[test]
fn many_functions() {
    let mut code = "fn f(x: Int) = x;".to_string();
    for i in 1..=16 {
        code += &format!(
            "fn f{}(x: Int) = f{}(x) + 1;",
            "a".repeat(i),
            "a".repeat(i - 1)
        );
    }
    let start = std::time::Instant::now();
    assert_eq!(
        compile(&format!("{} f{}(0)", code, "a".repeat(16))),
        Ok("16".to_string())
    );
    assert!(start.elapsed() < std::time::Duration::from_millis(500));
}

/// Regression: a space after the second `as` stopped parsing.
#[test]
fn repeated_as_in_a_term() {
    ok!("2 as Int * 3 as Int * 4" => "24");
}

#[test]
fn concat_struct_and_anonymous_struct() {
    ok!("struct P { x: Int } [P(1)] ++ [{{ a = 2 }}]" => "[{\"x\":1},{\"a\":2}]");
}

/// Only a field without a type annotation (or with `_`) infers its type from the default value.
#[test]
fn field_type_inference() {
    ok!(
        "struct S { x: Any = 1 } [S(), S(\"a\")]" => "[{\"x\":1},{\"x\":\"a\"}]",
        "struct S { x: Array<Any> = [1] } S([\"a\"])" => "{\"x\":[\"a\"]}",
        "struct S { x: Float = 1 } [S(), S(2.5)]" => "[{\"x\":1},{\"x\":2.5}]",
        "struct S { x = 1 } S(2)" => "{\"x\":2}",
        "struct S { x } [S(1), S(\"a\")]" => "[{\"x\":1},{\"x\":\"a\"}]",
        "struct S { x: _ } S(\"a\")" => "{\"x\":\"a\"}",
    );
    err!(
        "struct S { x = 1 } S(\"a\")",
        "struct S { x: _ = 1 } S(\"a\")",
        "struct S { x: Int = \"a\" } 1",
    );
}

#[test]
fn field_defaults_may_use_later_structs() {
    ok!(
        "struct T { a: S = S(1) } struct S { x: Int } T()" => "{\"a\":{\"x\":1}}",
        "struct A { b: B = B() } struct B { c: C = C() } struct C { x: Int = 1 } A()"
            => "{\"b\":{\"c\":{\"x\":1}}}",
        "struct T { a: Any = { let y = [S()]; y } } struct S { x: Int = 2 } T()"
            => "{\"a\":[{\"x\":2}]}",
        // the struct in the same block, not the outer one
        "struct S { x: Int = 1 } { struct T { a: Any = S() } struct S { y: Int = 2 } T() }"
            => "{\"a\":{\"y\":2}}",
        // the last definition wins
        "struct S { t: Any = T() } struct S { x: Int = 1 } struct T {} S()" => "{\"x\":1}",
    );
}

#[test]
fn invalid_field_defaults_are_errors() {
    err!(
        "struct A { a: Any = A() } 1",
        "struct A { b: Any = B() } struct B { a: Any = A() } 1"
    );
    let circular = compile("struct A { b: Any = B() } struct B { a: Any = A() } 1").unwrap_err();
    assert!(circular.contains("ircular"), "{}", circular);
    // The cause is reported, not the struct depending on it.
    let cause = compile("struct A { b: Any = B() } struct B { x: Int = nope } 1").unwrap_err();
    assert!(cause.contains("nope"), "{}", cause);
}
