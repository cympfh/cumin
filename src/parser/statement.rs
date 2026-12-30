use crate::parser::expr::*;
use crate::parser::typing::*;
use crate::parser::util::*;
use nom::{
    branch::alt,
    bytes::complete::{is_not, tag},
    combinator::{self, map, opt},
    multi::separated_list1,
    sequence::{delimited, pair, preceded, terminated, tuple},
    IResult,
};

/// (name, type, default value) of a struct field or a function argument
pub type Param = (String, Typing, Option<Expr>);

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Let(String, Typing, Expr),
    Struct(String, Vec<Param>),
    Enum(String, Vec<String>),
    Type(String, Vec<Typing>),
    Import(String),
    Fun(String, Vec<Param>, Expr),
}

// : <typing>
fn type_annotation(input: &str) -> IResult<&str, Typing> {
    preceded(symbol(":"), lexeme(typing))(input)
}

// = <expr>
fn assigned(input: &str) -> IResult<&str, Expr> {
    preceded(symbol("="), expr)(input)
}

pub fn stmt(input: &str) -> IResult<&str, Statement> {
    let name = || lexeme(identifier);

    // let id = expr;
    // let id: typing = expr;
    let let_stmt = map(
        tuple((
            lexeme(keyword("let")),
            name(),
            opt(type_annotation),
            assigned,
            tag(";"),
        )),
        |(_, name, typ, e, _)| Statement::Let(name, typ.unwrap_or(Typing::Any), e),
    );

    // struct id { id [: typing] [= expr], ... }
    let field_type = alt((
        combinator::value(Typing::Infer, pair(symbol(":"), lexeme(keyword("_")))),
        type_annotation,
    ));
    let field = map(
        tuple((name(), opt(field_type), opt(assigned))),
        |(name, typ, default)| (name, typ.unwrap_or(Typing::Infer), default),
    );
    let struct_stmt = map(
        tuple((
            lexeme(keyword("struct")),
            name(),
            comma_list("{", field, "}"),
        )),
        |(_, name, fields)| Statement::Struct(name, fields),
    );

    // enum id { id, ... }
    let enum_stmt = map(
        tuple((
            lexeme(keyword("enum")),
            name(),
            comma_list("{", name(), "}"),
        )),
        |(_, name, variants)| Statement::Enum(name, variants),
    );

    // type id = typing | ... | typing;
    let type_stmt = map(
        tuple((
            lexeme(keyword("type")),
            name(),
            symbol("="),
            separated_list1(symbol("|"), lexeme(typing)),
            tag(";"),
        )),
        |(_, name, _, types, _)| Statement::Type(name, types),
    );

    // use "path";
    let use_stmt = map(
        tuple((
            lexeme(keyword("use")),
            lexeme(delimited(tag("\""), is_not("\""), tag("\""))),
            tag(";"),
        )),
        |(_, path, _): (_, &str, _)| Statement::Import(path.to_string()),
    );

    // fn id(id: typing [= expr], ...) = expr;
    // let id(id: typing [= expr], ...) = expr;
    let arg = tuple((name(), type_annotation, opt(assigned)));
    let fn_stmt = map(
        tuple((
            lexeme(alt((keyword("fn"), keyword("let")))),
            name(),
            lexeme(comma_list("(", arg, ")")),
            assigned,
            tag(";"),
        )),
        |(_, name, args, body, _)| Statement::Fun(name, args, body),
    );

    terminated(
        alt((
            fn_stmt,
            let_stmt,
            struct_stmt,
            enum_stmt,
            type_stmt,
            use_stmt,
        )),
        commentable_spaces,
    )(input)
}

#[cfg(test)]
mod test_statement {
    use crate::parser::statement::*;
    use crate::parser::value::*;
    use Expr::*;
    use Statement::*;
    use Value::*;

    macro_rules! assert_stmt {
        ($code: expr, $expected: expr) => {
            assert_eq!(stmt($code), Ok(("", $expected)))
        };
    }

    #[test]
    fn test_let() {
        assert_stmt!(
            "let s = -2;",
            Let("s".to_string(), Typing::Any, Val(Int(-2)))
        );
        assert_stmt!(
            "let z: Nat = 3;",
            Let("z".to_string(), Typing::Nat, Val(Nat(3)))
        );
        assert_stmt!(
            "let s:Nat=2; ",
            Let("s".to_string(), Typing::Nat, Val(Nat(2)))
        );
        assert_stmt!(
            "let name = \"hoge\" ; ",
            Let(
                "name".to_string(),
                Typing::Any,
                Val(Str("hoge".to_string()))
            )
        );
    }

    #[test]
    fn test_struct() {
        assert_stmt!("struct X {} ", Struct("X".to_string(), vec![]));
        assert_stmt!("struct X {} // comment", Struct("X".to_string(), vec![]));
        assert_stmt!(
            "struct Point { x: Int, y:Int} ",
            Struct(
                "Point".to_string(),
                vec![
                    ("x".to_string(), Typing::Int, None),
                    ("y".to_string(), Typing::Int, None),
                ]
            )
        );
        // comma-trailing
        assert_stmt!(
            "struct Point { x: Int, y:Int, } ",
            Struct(
                "Point".to_string(),
                vec![
                    ("x".to_string(), Typing::Int, None),
                    ("y".to_string(), Typing::Int, None),
                ]
            )
        );
        // with default values
        assert_stmt!(
            "struct Point {
                name: String = \"hoge\",
                x: Int, y:Int=0, } ",
            Struct(
                "Point".to_string(),
                vec![
                    (
                        "name".to_string(),
                        Typing::String,
                        Some(Val(Str("hoge".to_string())))
                    ),
                    ("x".to_string(), Typing::Int, None),
                    ("y".to_string(), Typing::Int, Some(Val(Nat(0)))),
                ]
            )
        );
        // without type-annotation & with default values
        assert_stmt!(
            "struct P { x: Int, y: Int = 2, z = 2 }",
            Struct(
                "P".to_string(),
                vec![
                    ("x".to_string(), Typing::Int, None),
                    ("y".to_string(), Typing::Int, Some(Val(Nat(2)))),
                    ("z".to_string(), Typing::Infer, Some(Val(Nat(2)))),
                ]
            )
        );
    }

    #[test]
    fn test_enum() {
        assert_stmt!("enum A{}", Enum("A".to_string(), vec![]));
        assert_stmt!("enum A{B}", Enum("A".to_string(), vec!["B".to_string()]));
        assert_stmt!("enum A{B,}", Enum("A".to_string(), vec!["B".to_string()]));
        assert_stmt!(
            "enum Z {
                A,B, C,D
            }
            ",
            Enum(
                "Z".to_string(),
                vec![
                    "A".to_string(),
                    "B".to_string(),
                    "C".to_string(),
                    "D".to_string(),
                ]
            )
        );
        // comma-trailing
        assert_stmt!(
            "enum Z{
                Z1,//,,,
                Z2,
            }
            ",
            Enum("Z".to_string(), vec!["Z1".to_string(), "Z2".to_string()])
        );
    }

    #[test]
    fn test_type() {
        assert_stmt!(
            "type T = A;",
            Type("T".to_string(), vec![Typing::UserTyping("A".to_string())])
        );
        assert_stmt!(
            "type T = A | B | Int;",
            Type(
                "T".to_string(),
                vec![
                    Typing::UserTyping("A".to_string()),
                    Typing::UserTyping("B".to_string()),
                    Typing::Int,
                ]
            )
        );
    }

    #[test]
    fn test_use() {
        assert_stmt!(
            "use \"hoge/fuga/piyo\";",
            Import("hoge/fuga/piyo".to_string())
        );
        assert_stmt!(
            "use \"hoge/fuga/piyo\" ; // import",
            Import("hoge/fuga/piyo".to_string())
        );
    }

    #[test]
    fn test_fn() {
        assert_stmt!(
            "fn zero() = 0;",
            Fun("zero".to_string(), vec![], Val(Nat(0)))
        );
        assert_stmt!(
            "let zero() = 0;",
            Fun("zero".to_string(), vec![], Val(Nat(0)))
        );
        assert_stmt!(
            "fn zero(x: Int) = x; // identity",
            Fun(
                "zero".to_string(),
                vec![("x".to_string(), Typing::Int, None)],
                Expr::Var("x".to_string())
            )
        );
        assert_stmt!(
            "fn zero(x: Int, y: Int = 2) = x + y; // identity",
            Fun(
                "zero".to_string(),
                vec![
                    ("x".to_string(), Typing::Int, None),
                    ("y".to_string(), Typing::Int, Some(Val(Nat(2)))),
                ],
                Add(
                    Box::new(Expr::Var("x".to_string())),
                    Box::new(Expr::Var("y".to_string()))
                )
            )
        );
    }
}
