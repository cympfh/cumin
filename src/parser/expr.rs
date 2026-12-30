use crate::parser::cumin::*;
use crate::parser::typing::*;
use crate::parser::util::*;
use crate::parser::value::*;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    combinator::{self, map, opt, success, verify},
    error::Error,
    multi::{many0, separated_list1},
    sequence::{delimited, pair, preceded, terminated},
};

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Val(Value),
    Var(String),
    Apply(String, Vec<Expr>, Vec<(String, Expr)>),
    AnonymousStruct(Vec<(String, Typing, Expr)>),
    Concat(Box<Expr>, Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Mod(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Minus(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Xor(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Equal(Box<Expr>, Box<Expr>),
    Less(Box<Expr>, Box<Expr>),
    Arrayed(Vec<Expr>),
    Tuple(Vec<Expr>),
    Blocked(Box<Cumin>),
    AsCast(Box<Expr>, Typing),
    Prop(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
}

// <EXPR> ::= <AB> {==, !=, <, >, <=, >=} <AB> | <AB>
// <AB> ::= <AB> {and,or,xor,++,+,-} <TERM> | <TERM>
// <TERM> ::= <TERM> {*,/,%,**} <AS> | <AS>
// <AS> ::= <FACTOR> as <TYPE> | <FACTOR>
// <FACTOR> ::= <FACTOR> . <IDENTIFIER> | <FACTOR> [ <EXPR> ] | <PRIMARY>
// <PRIMARY> ::= ( <EXPR> ) | ( <EXPR> , ... ) | -<POW> | not <TERM>
//             | f(x) | S{x=x} | { ... } | Z::X | {{ ... }}
//             | [ <EXPR> ,... ]
//             | <IDENTIFIER>
//             | <IF>
// <IF> ::= if <COND> { ... } else { ... } | if <COND> { ... } else <IF>
// <COND> ::= <EXPR> without S{x=x} outside of brackets
// <POW> ::= <POW> ** <AS> | <AS>
//
// Every parser here consumes the spaces and comments after itself.
// Alternatives must not parse the same <EXPR> twice; that takes exponential time for nested ones.

// `BRACE` is whether `S{x=x}` is allowed. If it is, `if x { ... }` begins with `x { ... }`.

type BinaryOp = fn(Box<Expr>, Box<Expr>) -> Expr;

fn op<'a>(
    token: impl Parser<&'a str, Output = &'a str, Error = Error<&'a str>>,
    f: BinaryOp,
) -> impl Parser<&'a str, Output = BinaryOp, Error = Error<&'a str>> {
    combinator::value(f, lexeme(token))
}

/// `<operand> <operator> <operand> ...`, left associative
fn infix<'a>(
    mut operand: impl Parser<&'a str, Output = Expr, Error = Error<&'a str>>,
    operator: impl Parser<&'a str, Output = BinaryOp, Error = Error<&'a str>>,
    input: &'a str,
) -> IResult<&'a str, Expr> {
    let (input, first) = operand.parse(input)?;
    let (input, rest) = many0(pair(operator, operand)).parse(input)?;
    let e = rest
        .into_iter()
        .fold(first, |x, (f, y)| f(Box::new(x), Box::new(y)));
    Ok((input, e))
}

pub fn expr(input: &str) -> IResult<&str, Expr> {
    logic_expr(input)
}

pub fn logic_expr(input: &str) -> IResult<&str, Expr> {
    compare_expr::<true>(input)
}

fn compare_expr<const BRACE: bool>(input: &str) -> IResult<&str, Expr> {
    let not = |e| Expr::Not(Box::new(e));
    let operator = alt((
        symbol("=="),
        symbol("!="),
        symbol("<="),
        symbol(">="),
        symbol("<"),
        symbol(">"),
    ));
    let (input, x) = ab_expr::<BRACE>(input)?;
    let (input, compared) = opt(pair(operator, ab_expr::<BRACE>)).parse(input)?;
    let e = match compared {
        None => x,
        Some((op, y)) => {
            let (x, y) = (Box::new(x), Box::new(y));
            match op {
                "==" => Expr::Equal(x, y),
                "!=" => not(Expr::Equal(x, y)),
                "<=" => not(Expr::Less(y, x)),
                ">=" => not(Expr::Less(x, y)),
                "<" => Expr::Less(x, y),
                _ => Expr::Less(y, x),
            }
        }
    };
    Ok((input, e))
}

fn ab_expr<const BRACE: bool>(input: &str) -> IResult<&str, Expr> {
    let operator = alt((
        op(keyword("and"), Expr::And),
        op(keyword("or"), Expr::Or),
        op(keyword("xor"), Expr::Xor),
        op(tag("++"), Expr::Concat),
        op(tag("+"), Expr::Add),
        op(tag("-"), Expr::Sub),
    ));
    infix(term::<BRACE>, operator, input)
}

fn term<const BRACE: bool>(input: &str) -> IResult<&str, Expr> {
    let operator = alt((
        op(tag("**"), Expr::Pow),
        op(tag("*"), Expr::Mul),
        op(tag("/"), Expr::Div),
        op(tag("%"), Expr::Mod),
    ));
    infix(as_expr::<BRACE>, operator, input)
}

fn pow_expr<const BRACE: bool>(input: &str) -> IResult<&str, Expr> {
    infix(as_expr::<BRACE>, op(tag("**"), Expr::Pow), input)
}

fn as_expr<const BRACE: bool>(input: &str) -> IResult<&str, Expr> {
    // <expr> as <typing>
    let as_type = preceded(lexeme(keyword("as")), lexeme(typing));
    map(pair(factor::<BRACE>, opt(as_type)), |(e, typ)| match typ {
        Some(typ) => Expr::AsCast(Box::new(e), typ),
        None => e,
    })
    .parse(input)
}

// <primary>, followed by any number of `. <identifier>` and `[ <expr> ]`
fn factor<const BRACE: bool>(input: &str) -> IResult<&str, Expr> {
    let mut prop = preceded(symbol("."), lexeme(identifier));
    let mut index = delimited(symbol("["), expr, symbol("]"));
    let (mut input, mut e) = lexeme(primary::<BRACE>).parse(input)?;
    loop {
        if let Ok((rest, name)) = prop.parse(input) {
            (input, e) = (rest, Expr::Prop(Box::new(e), name));
        } else if let Ok((rest, i)) = index.parse(input) {
            (input, e) = (rest, Expr::Index(Box::new(e), Box::new(i)));
        } else {
            return Ok((input, e));
        }
    }
}

fn primary<const BRACE: bool>(input: &str) -> IResult<&str, Expr> {
    let minused = map(preceded(tag("-"), pow_expr::<BRACE>), |e| {
        Expr::Minus(Box::new(e))
    });
    let notted = map(preceded(lexeme(keyword("not")), term::<BRACE>), |e| {
        Expr::Not(Box::new(e))
    });

    // ( <expr> )
    // ( <expr> , ... )
    let parened = map(
        delimited(
            symbol("("),
            pair(separated_list1(symbol(","), expr), opt(symbol(","))),
            tag(")"),
        ),
        |(mut elems, trailing_comma)| {
            if elems.len() == 1 && trailing_comma.is_none() {
                elems.remove(0)
            } else {
                Expr::Tuple(elems)
            }
        },
    );

    // [ <expr> , ... ]
    let arrayed_expr = map(comma_list("[", expr, "]"), Expr::Arrayed);

    alt((
        map(value, Expr::Val),
        if_expr,
        notted,
        minused,
        parened,
        dict_expr,
        blocked_expr,
        arrayed_expr,
        apply_expr::<BRACE>,
        map(identifier, Expr::Var),
    ))
    .parse(input)
}

// {{ <identifier> [: <typing>] = <expr> , ... }}
fn dict_expr(input: &str) -> IResult<&str, Expr> {
    let item = map(
        (
            lexeme(identifier),
            opt(preceded(symbol(":"), lexeme(typing))),
            symbol("="),
            expr,
        ),
        |(name, typ, _, e)| (name, typ.unwrap_or(Typing::Any), e),
    );
    map(comma_list("{{", item, "}}"), Expr::AnonymousStruct).parse(input)
}

// { <cumin> }
fn blocked_expr(input: &str) -> IResult<&str, Expr> {
    map(delimited(tag("{"), cumin, tag("}")), |cumin| {
        Expr::Blocked(Box::new(cumin))
    })
    .parse(input)
}

// if <cond> { <cumin> } else { <cumin> }
// if <cond> { <cumin> } else if ...
fn if_expr(input: &str) -> IResult<&str, Expr> {
    // `{{ ... }}` can be a branch without another pair of braces
    let branch = || alt((dict_expr, blocked_expr));
    map(
        (
            lexeme(keyword("if")),
            compare_expr::<false>,
            lexeme(branch()),
            lexeme(keyword("else")),
            alt((branch(), if_expr)),
        ),
        |(_, cond, then, _, els)| Expr::If(Box::new(cond), Box::new(then), Box::new(els)),
    )
    .parse(input)
}

// <identifier>.<identifier> ( <expr>, ..., <identifier> = <expr>, ... )
fn apply_expr<const BRACE: bool>(input: &str) -> IResult<&str, Expr> {
    fn arg(input: &str) -> IResult<&str, (Option<String>, Expr)> {
        let name = terminated(lexeme(identifier), symbol("="));
        alt((
            map(pair(name, expr), |(name, e)| (Some(name), e)),
            map(expr, |e| (None, e)),
        ))
        .parse(input)
    }
    map(
        pair(
            lexeme(separated_list1(tag("."), identifier)),
            alt((
                comma_list("(", arg, ")"),
                preceded(verify(success(BRACE), |ok| *ok), comma_list("{", arg, "}")),
            )),
        ),
        |(mut names, mixed_args)| {
            let mut args = vec![];
            let mut kwargs = vec![];
            for (name, e) in mixed_args {
                match name {
                    None => args.push(e),
                    Some(name) => kwargs.push((name, e)),
                }
            }
            // `f.g(x)` is `f(g(x))`
            let innermost = Expr::Apply(names.pop().unwrap(), args, kwargs);
            names
                .into_iter()
                .rev()
                .fold(innermost, |e, name| Expr::Apply(name, vec![e], vec![]))
        },
    )
    .parse(input)
}

#[cfg(test)]
mod test_expr {
    use crate::parser::expr::*;
    use crate::parser::statement::*;
    use Expr::*;
    use Value::*;

    macro_rules! assert_expr {
        ($code: expr, $expected: expr) => {
            assert_eq!(expr($code), Ok(("", $expected)));
        };
    }

    #[test]
    fn test_value() {
        assert_expr!("1 // one", Val(Nat(1)));
        assert_expr!("-1 // one", Val(Int(-1)));
        assert_expr!(
            "true
            // one",
            Val(Bool(true))
        );
        assert_expr!("x // var", Expr::Var("x".to_string()));
    }

    #[test]
    fn test_concat() {
        assert_expr!(
            "[] ++ []",
            Expr::Concat(
                Box::new(Expr::Arrayed(vec![])),
                Box::new(Expr::Arrayed(vec![])),
            )
        );
        assert_expr!(
            "[] ++ [1] ++ [2]",
            Expr::Concat(
                Box::new(Expr::Concat(
                    Box::new(Expr::Arrayed(vec![])),
                    Box::new(Expr::Arrayed(vec![Expr::Val(Nat(1))])),
                )),
                Box::new(Expr::Arrayed(vec![Expr::Val(Nat(2))])),
            )
        );
    }

    #[test]
    fn test_arith() {
        assert_expr!("1 // one", Val(Nat(1)));
        assert_expr!("( 1 )", Val(Nat(1)));
        assert_expr!("-1", Val(Int(-1)));
        assert_expr!("0 + 1", Add(Box::new(Val(Nat(0))), Box::new(Val(Nat(1)))));
        assert_expr!(
            "0 + x",
            Add(Box::new(Val(Nat(0))), Box::new(Expr::Var("x".to_string())))
        );
        assert_expr!(
            "x + 2",
            Add(Box::new(Expr::Var("x".to_string())), Box::new(Val(Nat(2))))
        );
        assert_expr!(
            "x + y + z",
            Add(
                Box::new(Add(
                    Box::new(Expr::Var("x".to_string())),
                    Box::new(Expr::Var("y".to_string())),
                )),
                Box::new(Expr::Var("z".to_string())),
            )
        );
        assert_expr!(
            "x - y",
            Sub(
                Box::new(Expr::Var("x".to_string())),
                Box::new(Expr::Var("y".to_string())),
            )
        );
        assert_expr!(
            "( 1 - 2 ) ",
            Sub(Box::new(Val(Nat(1))), Box::new(Val(Nat(2))))
        );
        assert_expr!(
            "(x * y) / z",
            Div(
                Box::new(Mul(
                    Box::new(Expr::Var("x".to_string())),
                    Box::new(Expr::Var("y".to_string())),
                )),
                Box::new(Expr::Var("z".to_string()))
            )
        );
        assert_expr!("5 % 2", Mod(Box::new(Val(Nat(5))), Box::new(Val(Nat(2)))));
        assert_expr!("5 %2", Mod(Box::new(Val(Nat(5))), Box::new(Val(Nat(2)))));
        assert_expr!("5% 2", Mod(Box::new(Val(Nat(5))), Box::new(Val(Nat(2)))));
        assert_expr!("5%2", Mod(Box::new(Val(Nat(5))), Box::new(Val(Nat(2)))));
        assert_expr!("1+-1", Add(Box::new(Val(Nat(1))), Box::new(Val(Int(-1)))));
        assert_expr!("1 / 2", Div(Box::new(Val(Nat(1))), Box::new(Val(Nat(2)))));
        assert_expr!("1  /2", Div(Box::new(Val(Nat(1))), Box::new(Val(Nat(2)))));
        assert_expr!("1/  2", Div(Box::new(Val(Nat(1))), Box::new(Val(Nat(2)))));
        assert_expr!("1/2", Div(Box::new(Val(Nat(1))), Box::new(Val(Nat(2)))));
        assert_expr!(
            "1 + 2 - 3",
            Sub(
                Box::new(Add(Box::new(Val(Nat(1))), Box::new(Val(Nat(2))),)),
                Box::new(Val(Nat(3)))
            )
        );
        assert_expr!(
            "1 * 2 * 3 / 4",
            Div(
                Box::new(Mul(
                    Box::new(Mul(Box::new(Val(Nat(1))), Box::new(Val(Nat(2))),)),
                    Box::new(Val(Nat(3)))
                )),
                Box::new(Val(Nat(4)))
            )
        );
        assert_expr!(
            "1 + 2 * 3",
            Add(
                Box::new(Val(Nat(1))),
                Box::new(Mul(Box::new(Val(Nat(2))), Box::new(Val(Nat(3))),))
            )
        );
        assert_expr!(
            "(1 + 2) * ((3) / 4 - 5)",
            Mul(
                Box::new(Add(Box::new(Val(Nat(1))), Box::new(Val(Nat(2))),)),
                Box::new(Sub(
                    Box::new(Div(Box::new(Val(Nat(3))), Box::new(Val(Nat(4))),)),
                    Box::new(Val(Nat(5)))
                ))
            )
        );
        assert_expr!("-(-2)", Minus(Box::new(Val(Int(-2)))));
        assert_expr!("-x", Minus(Box::new(Expr::Var("x".to_string()))));
        assert_expr!(
            "f(x) + 1",
            Add(
                Box::new(Apply(
                    "f".to_string(),
                    vec![Expr::Var("x".to_string())],
                    vec![]
                )),
                Box::new(Val(Nat(1)))
            )
        );
        assert_expr!(
            "f(x) + g(z)",
            Add(
                Box::new(Apply(
                    "f".to_string(),
                    vec![Expr::Var("x".to_string())],
                    vec![]
                )),
                Box::new(Apply(
                    "g".to_string(),
                    vec![Expr::Var("z".to_string())],
                    vec![]
                )),
            )
        );
    }

    #[test]
    fn test_bool_expression() {
        assert_expr!("true", Val(Bool(true)));
        assert_expr!("false", Val(Bool(false)));
        assert_expr!("not false", Not(Box::new(Val(Bool(false)))));
        assert_expr!("not(false)", Not(Box::new(Val(Bool(false)))));
        assert_expr!("notfalse", Var("notfalse".to_string()));
        assert_expr!(
            "true or false",
            Or(Box::new(Val(Bool(true))), Box::new(Val(Bool(false))))
        );
        assert_expr!(
            "true xor false",
            Xor(Box::new(Val(Bool(true))), Box::new(Val(Bool(false))))
        );
        assert_expr!(
            "(a or not b) xor (not c and d)",
            Xor(
                Box::new(Or(
                    Box::new(Expr::Var("a".to_string())),
                    Box::new(Not(Box::new(Expr::Var("b".to_string()))))
                )),
                Box::new(And(
                    Box::new(Not(Box::new(Expr::Var("c".to_string())))),
                    Box::new(Expr::Var("d".to_string()))
                ))
            )
        );
        assert_expr!(
            "not not(true)",
            Not(Box::new(Not(Box::new(Val(Bool(true))))))
        );
    }

    #[test]
    fn test_dict() {
        assert_expr!("{{ }}", AnonymousStruct(vec![]));
        assert_expr!(
            "{{x=1,}}",
            AnonymousStruct(vec![("x".to_string(), Typing::Any, Val(Nat(1)))])
        );
        assert_expr!(
            "{{x: Int = 1,}}",
            AnonymousStruct(vec![("x".to_string(), Typing::Int, Val(Nat(1)))])
        );
        assert_expr!(
            "{{ x=1, z = 2 }}",
            AnonymousStruct(vec![
                ("x".to_string(), Typing::Any, Val(Nat(1))),
                ("z".to_string(), Typing::Any, Val(Nat(2)))
            ])
        );
        assert_expr!(
            "{{
                x:Int= 1,
                z = \"hoge\",
                }}",
            AnonymousStruct(vec![
                ("x".to_string(), Typing::Int, Val(Nat(1))),
                ("z".to_string(), Typing::Any, Val(Str("hoge".to_string())))
            ])
        );
    }

    #[test]
    fn test_arrayed() {
        assert_expr!("[]", Arrayed(vec![]));
        assert_expr!(
            "[1, 2, 3,]",
            Arrayed(vec![Val(Nat(1)), Val(Nat(2)), Val(Nat(3))])
        );
        assert_expr!(
            "[1, 2, 3]",
            Arrayed(vec![Val(Nat(1)), Val(Nat(2)), Val(Nat(3))])
        );
        assert_expr!(
            "[1, 2, 3]//comment",
            Arrayed(vec![Val(Nat(1)), Val(Nat(2)), Val(Nat(3))])
        );
        assert_expr!(
            "[1, //one
                2, //two
                3]//comment",
            Arrayed(vec![Val(Nat(1)), Val(Nat(2)), Val(Nat(3))])
        );
    }

    #[test]
    fn test_apply_functions() {
        assert_expr!("f()", Apply("f".to_string(), vec![], vec![]));
        assert_expr!("f(1)", Apply("f".to_string(), vec![Val(Nat(1))], vec![]));
        assert_expr!(
            "f(z=1)",
            Apply(
                "f".to_string(),
                vec![],
                vec![("z".to_string(), Val(Nat(1)))]
            )
        );
        assert_expr!(
            "f(1, z=2)",
            Apply(
                "f".to_string(),
                vec![Val(Nat(1)),],
                vec![("z".to_string(), Val(Nat(2)))]
            )
        );
    }

    #[test]
    fn test_apply_struct() {
        assert_expr!("X{}", Apply("X".to_string(), vec![], vec![]));
        assert_expr!("X()", Apply("X".to_string(), vec![], vec![]));
        assert_expr!(
            "X(1, -2, \"x\")",
            Apply(
                "X".to_string(),
                vec![Val(Nat(1)), Val(Int(-2)), Val(Str("x".to_string()))],
                vec![],
            )
        );
        assert_expr!(
            "X(1, // comment
                -2, \"x\")//comment",
            Apply(
                "X".to_string(),
                vec![Val(Nat(1)), Val(Int(-2)), Val(Str("x".to_string()))],
                vec![],
            )
        );
        assert_expr!(
            "X.Y(1, -2, \"x\")",
            Apply(
                "X".to_string(),
                vec![Apply(
                    "Y".to_string(),
                    vec![Val(Nat(1)), Val(Int(-2)), Val(Str("x".to_string()))],
                    vec![],
                )],
                vec![],
            )
        );
        assert_expr!(
            "X{x=1}",
            Apply(
                "X".to_string(),
                vec![],
                vec![("x".to_string(), Val(Nat(1)))]
            )
        );
        assert_expr!(
            "X { x = 1, }",
            Apply(
                "X".to_string(),
                vec![],
                vec![("x".to_string(), Val(Nat(1)))]
            )
        );
        assert_expr!(
            "X { x=1, y=-2, z=\"x\"}",
            Apply(
                "X".to_string(),
                vec![],
                vec![
                    ("x".to_string(), Val(Nat(1))),
                    ("y".to_string(), Val(Int(-2))),
                    ("z".to_string(), Val(Str("x".to_string())))
                ]
            )
        );
        assert_expr!(
            "X {//comment
                x=1, //comment
                // comment
                y=-2,//comment
                z=\"x\"
                } // comment",
            Apply(
                "X".to_string(),
                vec![],
                vec![
                    ("x".to_string(), Val(Nat(1))),
                    ("y".to_string(), Val(Int(-2))),
                    ("z".to_string(), Val(Str("x".to_string())))
                ]
            )
        );
        assert_expr!(
            "X.Y.Z{}",
            Apply(
                "X".to_string(),
                vec![Apply(
                    "Y".to_string(),
                    vec![Apply("Z".to_string(), vec![], vec![])],
                    vec![],
                )],
                vec![],
            )
        );
    }

    #[test]
    fn test_prop() {
        assert_expr!("A.x", Prop(Box::new(Var("A".to_string())), "x".to_string()));
        assert_expr!(
            "A.x.y",
            Prop(
                Box::new(Prop(Box::new(Var("A".to_string())), "x".to_string())),
                "y".to_string()
            )
        );
    }

    #[test]
    fn test_index() {
        assert_expr!(
            "a.x[0]",
            Index(
                Box::new(Prop(Box::new(Var("a".to_string())), "x".to_string())),
                Box::new(Val(Nat(0)))
            )
        );
    }

    #[test]
    fn test_blocked() {
        assert_expr!(
            "{
                let x: Int = 1;
                let y = -2;
                x + y
                }
                ",
            Blocked(Box::new(Cumin(
                vec![
                    Statement::Let("x".to_string(), Typing::Int, Val(Nat(1))),
                    Statement::Let("y".to_string(), Typing::Any, Val(Int(-2))),
                ],
                Add(
                    Box::new(Expr::Var("x".to_string())),
                    Box::new(Expr::Var("y".to_string()))
                )
            )))
        );
    }

    #[test]
    fn test_as_cast() {
        assert_expr!("1 as Int", AsCast(Box::new(Val(Nat(1))), Typing::Int));
        assert_expr!(
            "{ 1 } as Int",
            AsCast(
                Box::new(Blocked(Box::new(Cumin(vec![], Val(Nat(1)))))),
                Typing::Int
            )
        );
        assert_expr!(
            "1 as Int
                // Nat -> Int",
            AsCast(Box::new(Val(Nat(1))), Typing::Int)
        );
        assert_expr!(
            "(1+1) as Int",
            AsCast(
                Box::new(Add(Box::new(Val(Nat(1))), Box::new(Val(Nat(1))))),
                Typing::Int
            )
        );
        assert_expr!(
            "f(1+1) as Int",
            AsCast(
                Box::new(Apply(
                    "f".to_string(),
                    vec![Add(Box::new(Val(Nat(1))), Box::new(Val(Nat(1))))],
                    vec![],
                )),
                Typing::Int
            )
        );
        assert_expr!(
            "f(1) + 2 as Int",
            Add(
                Box::new(Apply("f".to_string(), vec![Val(Nat(1))], vec![])),
                Box::new(AsCast(Box::new(Val(Nat(2))), Typing::Int))
            )
        );
    }

    #[test]
    fn test_bool() {
        assert_expr!("true", Val(Bool(true)));
        assert_expr!("not x", Not(Box::new(Expr::Var("x".to_string()))));
        assert_expr!(
            "not true or true",
            Or(
                Box::new(Not(Box::new(Val(Bool(true))))),
                Box::new(Val(Bool(true)))
            )
        );
        assert_expr!(
            "true or not true",
            Or(
                Box::new(Val(Bool(true))),
                Box::new(Not(Box::new(Val(Bool(true)))))
            )
        );
        assert_expr!(
            "x and y",
            And(
                Box::new(Expr::Var("x".to_string())),
                Box::new(Expr::Var("y".to_string()))
            )
        );
        assert_expr!(
            "true and false or true xor false",
            Xor(
                Box::new(Or(
                    Box::new(And(Box::new(Val(Bool(true))), Box::new(Val(Bool(false))))),
                    Box::new(Val(Bool(true)))
                )),
                Box::new(Val(Bool(false)))
            )
        );
        assert_expr!(
            "true and (false or not true)",
            And(
                Box::new(Val(Bool(true))),
                Box::new(Or(
                    Box::new(Val(Bool(false))),
                    Box::new(Not(Box::new(Val(Bool(true)))))
                ))
            )
        );
    }

    #[test]
    fn test_compare() {
        assert_expr!(
            "1 == 2",
            Equal(Box::new(Val(Nat(1))), Box::new(Val(Nat(2))))
        );
        assert_expr!(
            "1 <= 2",
            Not(Box::new(Less(Box::new(Val(Nat(2))), Box::new(Val(Nat(1))))))
        );
        assert_expr!(
            "1 + 1 == 2 - 0",
            Equal(
                Box::new(Add(Box::new(Val(Nat(1))), Box::new(Val(Nat(1))))),
                Box::new(Sub(Box::new(Val(Nat(2))), Box::new(Val(Nat(0)))))
            )
        );
        assert_expr!(
            "(1 <= 2) == false",
            Equal(
                Box::new(Not(Box::new(Less(
                    Box::new(Val(Nat(2))),
                    Box::new(Val(Nat(1)))
                )))),
                Box::new(Val(Bool(false)))
            )
        );
    }

    #[test]
    fn test_var() {
        assert_expr!("hoge", Expr::Var("hoge".to_string()));
        assert_expr!("_hoge0", Expr::Var("_hoge0".to_string()));
    }

    #[test]
    fn test_if() {
        let var = |name: &str| Box::new(Var(name.to_string()));
        let block = |name: &str| Box::new(Blocked(Box::new(Cumin(vec![], *var(name)))));
        assert_expr!(
            "if a { b } else { c }",
            If(var("a"), block("b"), block("c"))
        );
        assert_expr!(
            "if a {b} else if b {c} else {d} // comment",
            If(
                var("a"),
                block("b"),
                Box::new(If(var("b"), block("c"), block("d")))
            )
        );
        assert_expr!("iffy", *var("iffy"));
    }

    #[test]
    fn test_tuple() {
        assert_expr!("(1, 2)", Expr::Tuple(vec![Val(Nat(1)), Val(Nat(2)),]));
    }
}
