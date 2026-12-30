//! Static types of expressions, to check both branches of `if` without evaluating them.
//!
//! Only definite mistakes are errors. Whenever the type depends on a value, it is `Type::Unknown`
//! (or `Type::Number`), which is compatible with anything (or any number).
//! The inferred type must therefore be one to which the evaluated value can be cast.

use crate::eval::{Environ, Function};
use crate::parser::{cumin::Cumin, expr::*, statement::*, typing::*, value::*};
use anyhow::{Result, bail};
use std::collections::HashSet;
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    /// Anything
    Unknown,
    /// Type of the elements of `[]` and `None`
    Undetermined,
    /// `Nat`, `Int` or `Float`, depending on the value; e.g. `Nat - Nat`
    Number,
    Null,
    Nat,
    Int,
    Float,
    Bool,
    String,
    /// Anonymous struct
    Dict,
    Array(Box<Type>),
    Tuple(Vec<Type>),
    Option(Box<Type>),
    User(String),
}

impl From<&Typing> for Type {
    fn from(typ: &Typing) -> Self {
        match typ {
            Typing::Any | Typing::Infer => Type::Unknown,
            Typing::Null => Type::Null,
            Typing::Nat => Type::Nat,
            Typing::Int => Type::Int,
            Typing::Float => Type::Float,
            Typing::Bool => Type::Bool,
            Typing::String => Type::String,
            Typing::Array(t) => Type::Array(Box::new(Type::from(&**t))),
            Typing::Tuple(ts) => Type::Tuple(ts.iter().map(Type::from).collect()),
            Typing::Option(t) => Type::Option(Box::new(Type::from(&**t))),
            Typing::UserTyping(name) => Type::User(name.clone()),
        }
    }
}

impl From<&Type> for Typing {
    fn from(typ: &Type) -> Self {
        match typ {
            Type::Unknown | Type::Undetermined | Type::Number | Type::Dict => Typing::Any,
            Type::Null => Typing::Null,
            Type::Nat => Typing::Nat,
            Type::Int => Typing::Int,
            Type::Float => Typing::Float,
            Type::Bool => Typing::Bool,
            Type::String => Typing::String,
            Type::Array(t) => Typing::Array(Box::new(Typing::from(&**t))),
            Type::Tuple(ts) => Typing::Tuple(ts.iter().map(Typing::from).collect()),
            Type::Option(t) => Typing::Option(Box::new(Typing::from(&**t))),
            Type::User(name) => Typing::UserTyping(name.clone()),
        }
    }
}

impl Type {
    fn is_unknown(&self) -> bool {
        matches!(self, Type::Unknown | Type::Undetermined)
    }

    fn is_number(&self) -> bool {
        matches!(self, Type::Number | Type::Nat | Type::Int | Type::Float)
    }

    fn has_dict(&self) -> bool {
        match self {
            Type::Dict => true,
            Type::Array(t) | Type::Option(t) => t.has_dict(),
            Type::Tuple(ts) => ts.iter().any(Type::has_dict),
            _ => false,
        }
    }

    /// The type which has the values of both types
    fn join(&self, other: &Type) -> Option<Type> {
        use Type::*;
        let typ = match (self, other) {
            (x, y) if x == y => x.clone(),
            (Undetermined, t) | (t, Undetermined) => t.clone(),
            (Unknown, _) | (_, Unknown) => Unknown,
            (x, y) if x.is_number() && y.is_number() => match (x, y) {
                (Float, _) | (_, Float) => Float,
                (Number, _) | (_, Number) => Number,
                _ => Int,
            },
            (Array(x), Array(y)) => Array(Box::new(x.join(y)?)),
            (Option(x), Option(y)) => Option(Box::new(x.join(y)?)),
            (Tuple(xs), Tuple(ys)) if xs.len() == ys.len() => Tuple(
                xs.iter()
                    .zip(ys)
                    .map(|(x, y)| x.join(y))
                    .collect::<std::option::Option<_>>()?,
            ),
            _ => return None,
        };
        Some(typ)
    }

    /// Whether `Value::cast` can succeed
    fn can_cast(&self, typ: &Typing) -> bool {
        match (self, typ) {
            (_, Typing::Any) | (_, Typing::Infer) => true,
            (Type::Number, Typing::Nat) | (Type::Number, Typing::Int) => true,
            (Type::Nat, Typing::Int) => true,
            (t, Typing::Float) if t.is_number() => true,
            (Type::Array(t), Typing::Array(typ)) | (Type::Option(t), Typing::Option(typ)) => {
                // Empty ones do not care about which number it is
                t.can_cast(typ) || t.is_number() && Type::from(&**typ).is_number()
            }
            (Type::Tuple(ts), Typing::Tuple(types)) => {
                ts.len() == types.len() && ts.iter().zip(types).all(|(t, typ)| t.can_cast(typ))
            }
            (t, typ) => t.is_unknown() || *t == Type::from(typ),
        }
    }

    /// Whether `Value::coerce` can succeed
    fn can_coerce(&self, typ: &Typing) -> bool {
        match typ {
            Typing::Nat | Typing::Int | Typing::Float if *self == Type::String => true,
            Typing::Nat | Typing::Int | Typing::String if self.is_number() => true,
            Typing::Bool if *self == Type::String => true,
            _ => self.can_cast(typ),
        }
    }

    /// Type after `Value::cast`, which keeps the types of values at `Any`
    fn after_cast(&self, typ: &Typing) -> Type {
        match (self, typ) {
            (t, Typing::Any) | (t, Typing::Infer) => t.clone(),
            (Type::Array(t), Typing::Array(typ)) => Type::Array(Box::new(t.after_cast(typ))),
            (Type::Option(t), Typing::Option(typ)) => Type::Option(Box::new(t.after_cast(typ))),
            (Type::Tuple(ts), Typing::Tuple(types)) => Type::Tuple(
                ts.iter()
                    .zip(types)
                    .map(|(t, typ)| t.after_cast(typ))
                    .collect(),
            ),
            _ => Type::from(typ),
        }
    }
}

/// A mistake in an `if` expression, possibly in the branch which will not be selected
#[derive(Debug)]
pub struct IfError(String);

impl fmt::Display for IfError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for IfError {}

pub fn infer(env: &Environ, expr: &Expr) -> Result<Type> {
    use Expr::*;
    let infer = |e: &Expr| infer(env, e);
    let typ = match expr {
        Val(value) => infer_value(env, value)?,
        Var(name) => match env.var_types.get(name) {
            Some(typ) => typ.clone(),
            None if env.opaque => Type::Unknown,
            None => bail!("Undefined variable `{}`.", name),
        },
        Apply(name, args, kwargs) => {
            let args = args.iter().map(infer).collect::<Result<Vec<_>>>()?;
            let kwargs = kwargs
                .iter()
                .map(|(key, e)| Ok((key, infer(e)?)))
                .collect::<Result<Vec<_>>>()?;
            infer_apply(env, name, &args, &kwargs)?
        }
        AnonymousStruct(items) => {
            for (_, typ, e) in items {
                check_cast(&infer(e)?, typ)?;
            }
            Type::Dict
        }
        Concat(x, y) => infer_concat(&[infer(x)?, infer(y)?])?,
        Add(x, y) => match (infer(x)?, infer(y)?) {
            (Type::String, Type::String) => Type::String,
            (Type::String, t) | (t, Type::String) if t.is_unknown() => Type::String,
            (x, y) if x.is_unknown() && y.is_unknown() => Type::Unknown,
            (x, y) => infer_arith("+", &x, &y)?,
        },
        Sub(x, y) => match infer_arith("-", &infer(x)?, &infer(y)?)? {
            // can be negative
            Type::Nat => Type::Number,
            typ => typ,
        },
        Mul(x, y) => infer_arith("*", &infer(x)?, &infer(y)?)?,
        Div(x, y) => infer_arith("/", &infer(x)?, &infer(y)?)?,
        Mod(x, y) => infer_arith("%", &infer(x)?, &infer(y)?)?,
        Pow(x, y) => {
            let (x, y) = (infer(x)?, infer(y)?);
            match (infer_arith("**", &x, &y)?, &y) {
                (Type::Float, _) => Type::Float,
                (_, Type::Nat) if x == Type::Nat || x == Type::Int => x,
                // Float if the exponent is negative
                _ => Type::Number,
            }
        }
        Minus(x) => match infer(x)? {
            Type::Nat | Type::Int => Type::Int,
            Type::Float => Type::Float,
            Type::Number | Type::Unknown | Type::Undetermined => Type::Number,
            t => bail!("TypeError: Cant compute `-` {:?}.", t),
        },
        And(x, y) => infer_logic("and", &[infer(x)?, infer(y)?])?,
        Or(x, y) => infer_logic("or", &[infer(x)?, infer(y)?])?,
        Xor(x, y) => infer_logic("xor", &[infer(x)?, infer(y)?])?,
        Not(x) => infer_logic("not", &[infer(x)?])?,
        Equal(x, y) => {
            let (x, y) = (infer(x)?, infer(y)?);
            if x.join(&y).is_none() && !x.has_dict() && !y.has_dict() {
                bail!("Cannot compare different type values: {:?} and {:?}", x, y);
            }
            Type::Bool
        }
        Less(x, y) => {
            infer_arith("<", &infer(x)?, &infer(y)?)?;
            Type::Bool
        }
        Arrayed(elements) => {
            let mut typ = Type::Undetermined;
            for e in elements {
                let t = infer(e)?;
                typ = match typ.join(&t) {
                    Some(typ) => typ,
                    None => bail!("Array cannot contain both {:?} and {:?}", typ, t),
                };
            }
            Type::Array(Box::new(typ))
        }
        Tuple(elements) => Type::Tuple(elements.iter().map(infer).collect::<Result<_>>()?),
        Blocked(inner) => infer_cumin(env.clone(), inner)?,
        AsCast(e, typ) => {
            let t = infer(e)?;
            if !t.can_coerce(typ) {
                bail!("No ways to cast {:?} => {:?}", t, typ);
            }
            t.after_cast(typ)
        }
        Prop(e, prop) => match infer(e)? {
            Type::Unknown | Type::Undetermined | Type::Dict => Type::Unknown,
            Type::User(name) => match env.structs.get(&name) {
                Some(Some(fields)) => match fields.iter().find(|(field, _, _)| field == prop) {
                    Some((_, typ, _)) => Type::from(typ),
                    None => bail!("Cannot find property {} in struct `{}`", prop, name),
                },
                _ => Type::Unknown,
            },
            t => bail!("Cannot access properties in {:?}", t),
        },
        Index(e, i) => {
            let i = infer(i)?;
            if !i.is_unknown() && !matches!(i, Type::Nat | Type::Int | Type::Number) {
                bail!("TypeError: Index must be Nat, not {:?}", i);
            }
            match infer(e)? {
                Type::Array(t) => *t,
                t if t.is_unknown() => Type::Unknown,
                t => bail!(
                    "Cannot access elements of {:?}, because this is not array",
                    t
                ),
            }
        }
        If(cond, then, els) => infer_if(env, cond, then, els).map_err(|err| {
            if err.is::<IfError>() {
                err
            } else {
                IfError(format!("{:#} (in an `if` expression)", err)).into()
            }
        })?,
    };
    Ok(typ)
}

fn infer_if(env: &Environ, cond: &Expr, then: &Expr, els: &Expr) -> Result<Type> {
    let cond = infer(env, cond)?;
    if cond != Type::Bool && !cond.is_unknown() {
        bail!("TypeError: The condition must be Bool, not {:?}", cond);
    }
    let (then, els) = (infer(env, then)?, infer(env, els)?);
    match then.join(&els) {
        Some(typ) => Ok(typ),
        None => bail!(
            "TypeError: Branches have different types: {:?} and {:?}",
            then,
            els
        ),
    }
}

fn infer_value(env: &Environ, value: &Value) -> Result<Type> {
    let typ = match value {
        Value::Dict(None, _) => Type::Dict,
        Value::Optional(_, val) if val.is_none() => Type::Option(Box::new(Type::Undetermined)),
        Value::EnumVariant(name, variant) => {
            match env.enums.get(name) {
                Some(variants) if variants.contains(variant) => (),
                None if env.opaque => (),
                Some(_) => bail!("Enum {} doesnt have {}", name, variant),
                None => bail!("Not found Enum {}", name),
            }
            Type::User(name.clone())
        }
        _ => Type::from(&value.type_of()),
    };
    Ok(typ)
}

/// `Nat`, `Int`, `Float` or `Number`
fn infer_arith(op: &str, x: &Type, y: &Type) -> Result<Type> {
    let number = |t: &Type| match t {
        t if t.is_unknown() => Some(Type::Number),
        t if t.is_number() => Some(t.clone()),
        _ => None,
    };
    match (number(x), number(y)) {
        (Some(x), Some(y)) => Ok(x.join(&y).unwrap_or(Type::Number)),
        _ => bail!("TypeError: Cant compute {:?} `{}` {:?}.", x, op, y),
    }
}

fn infer_logic(op: &str, types: &[Type]) -> Result<Type> {
    match types.iter().find(|t| **t != Type::Bool && !t.is_unknown()) {
        Some(t) => bail!("TypeError: Cant compute `{}` for {:?}.", op, t),
        None => Ok(Type::Bool),
    }
}

fn infer_concat(types: &[Type]) -> Result<Type> {
    let mut typ = Type::Undetermined;
    for t in types {
        typ = match t {
            Type::Array(t) => match typ.join(t) {
                Some(typ) => typ,
                // `concat` accepts them
                None if typ.has_dict() || t.has_dict() => Type::Unknown,
                None => bail!("Cannot concat Array of {:?} and Array of {:?}", typ, t),
            },
            t if t.is_unknown() => Type::Unknown,
            t => bail!("Cannot concat {:?}, because this is not array", t),
        };
    }
    Ok(Type::Array(Box::new(typ)))
}

fn check_cast(t: &Type, typ: &Typing) -> Result<()> {
    if !t.can_cast(typ) {
        bail!("No ways to cast {:?} => {:?}", t, typ);
    }
    Ok(())
}

fn infer_apply(
    env: &Environ,
    name: &str,
    args: &[Type],
    kwargs: &[(&String, Type)],
) -> Result<Type> {
    let expect = |n: usize| {
        if args.len() != n {
            bail!(
                "ArgumentError: wrong number of arguments for `{}` (given {}, expected {})",
                name,
                args.len(),
                n
            );
        }
        no_kwargs(name, kwargs)
    };
    match name {
        "Some" => {
            expect(1)?;
            return Ok(Type::Option(Box::new(args[0].clone())));
        }
        "not" => {
            expect(1)?;
            return infer_logic("not", args);
        }
        "concat" => {
            no_kwargs(name, kwargs)?;
            return infer_concat(args);
        }
        "reverse" => {
            expect(1)?;
            return infer_concat(args);
        }
        _ => (),
    }
    if let Some(fields) = env.structs.get(name) {
        // `None` if the default values are not evaluated yet
        if let Some(fields) = fields {
            check_args(name, fields, args, kwargs)?;
        }
        Ok(Type::User(name.to_string()))
    } else if let Some(variants) = env.types.get(name) {
        expect(1)?;
        if !variants.iter().any(|typ| args[0].can_cast(typ)) {
            bail!("Cannot up-cast `{:?}` <: `{}`.", args[0], name);
        }
        Ok(Type::User(name.to_string()))
    } else if let Some(fun) = env.funs.get(name) {
        check_args(name, &fun.params, args, kwargs)?;
        Ok(fun.typ.clone())
    } else if env.opaque {
        Ok(Type::Unknown)
    } else {
        bail!("Cannot resolve name `{}`.", name)
    }
}

fn no_kwargs(name: &str, kwargs: &[(&String, Type)]) -> Result<()> {
    match kwargs.first() {
        Some((key, _)) => bail!("Unexpected Argument `{}` for `{}`", key, name),
        None => Ok(()),
    }
}

fn check_args(
    callee: &str,
    params: &[Param],
    args: &[Type],
    kwargs: &[(&String, Type)],
) -> Result<()> {
    if args.len() > params.len() {
        bail!(
            "ArgumentError: wrong number of arguments for `{}` (given {}, expected <={})",
            callee,
            args.len(),
            params.len()
        );
    }
    for ((_, typ, _), t) in params.iter().zip(args) {
        check_cast(t, typ)?;
    }
    let rest = &params[args.len()..];
    let mut used = HashSet::new();
    for (key, t) in kwargs {
        match rest.iter().find(|(name, _, _)| name == *key) {
            Some((_, typ, _)) => check_cast(t, typ)?,
            None => bail!("Unexpected Argument `{}` for `{}`", key, callee),
        }
        if !used.insert(*key) {
            bail!("Duplicated Argument `{}` for `{}`", key, callee);
        }
    }
    for (name, _, default) in rest {
        if default.is_none() && !used.contains(name) {
            bail!("Not supplied Argument `{}` for `{}`", name, callee);
        }
    }
    Ok(())
}

/// `env` is given by value, because names in the block are private
fn infer_cumin(mut env: Environ, cumin: &Cumin) -> Result<Type> {
    let Cumin(stmts, body) = cumin;
    env.define_types(stmts);
    for stmt in stmts {
        if let Statement::Struct(name, _) = stmt {
            env.structs.insert(name.clone(), None);
        }
    }
    for stmt in stmts {
        if let Statement::Struct(name, fields) = stmt {
            let fields = infer_fields(&env, fields)?;
            env.structs.insert(name.clone(), Some(fields));
        }
    }
    for stmt in stmts {
        match stmt {
            Statement::Let(name, typ, e) => {
                let t = infer(&env, e)?;
                check_cast(&t, typ)?;
                env.var_types.insert(name.clone(), t.after_cast(typ));
            }
            Statement::Fun(name, params, body) => {
                let fun = define_function(&env, params, body)?;
                env.funs.insert(name.clone(), Rc::new(fun));
            }
            Statement::Import(_) => env.forget(),
            Statement::Type(..) | Statement::Enum(..) | Statement::Struct(..) => (),
        }
    }
    infer(&env, body)
}

fn infer_fields(env: &Environ, fields: &[Param]) -> Result<Vec<Param>> {
    fields
        .iter()
        .map(|(name, typ, default)| {
            let mut typ = typ.clone();
            if let Some(e) = default {
                let t = infer(env, e)?;
                check_cast(&t, &typ)?;
                if typ == Typing::Infer {
                    typ = Typing::from(&t);
                }
            }
            Ok((name.clone(), typ, default.clone()))
        })
        .collect()
}

/// Type of a variable defined by `let name: typ = e`
pub fn infer_let(env: &Environ, typ: &Typing, e: &Expr) -> Type {
    infer(env, e).unwrap_or(Type::Unknown).after_cast(typ)
}

/// Makes a function after checking `if` expressions in it.
/// Other mistakes are left until the function is called.
pub(crate) fn define_function(env: &Environ, params: &[Param], body: &Expr) -> Result<Function> {
    let mut inner = env.clone();
    for (name, typ, _) in params {
        inner.var_types.insert(name.clone(), Type::from(typ));
    }
    let defaults = params.iter().filter_map(|(_, _, default)| default.as_ref());
    let mut typ = Type::Unknown;
    for (env, e) in defaults.map(|e| (env, e)).chain(Some((&inner, body))) {
        typ = match infer(env, e) {
            Ok(typ) => typ,
            Err(err) if err.is::<IfError>() => return Err(err),
            Err(_) => Type::Unknown,
        };
    }
    Ok(Function {
        env: env.clone(),
        params: params.to_vec(),
        body: body.clone(),
        typ,
    })
}
