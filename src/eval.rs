use crate::builtins;
use crate::json::*;
use crate::parser;
use crate::parser::{cumin::Cumin, entries::*, expr::*, statement::*, typing::*, value::*};
use crate::typecheck::{Type, define_function, infer, infer_let};
use crate::{assert_args_eq, assert_args_leq, bail_type_error};
use Statement::{Enum, Fun, Import, Let, Struct};
use anyhow::{Context, Result, anyhow, bail};
use std::collections::{HashMap, HashSet};
use std::env;
use std::fmt;
use std::fs::read_to_string;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub fn eval(cumin: Cumin, cd: Option<String>) -> Result<JSON> {
    eval_in(Environ::new(cd), &cumin)
}

pub fn eval_in(mut env: Environ, cumin: &Cumin) -> Result<JSON> {
    let json = JSON::from_cumin(eval_cumin(&mut env, cumin)?);
    if json.has_non_finite() {
        bail!("The result contains infinity or NaN, which JSON cannot represent.");
    }
    Ok(json)
}

/// Looks for a module from the importing module, the working directory, and the input file.
fn find(path: &str, env: &Environ) -> Option<PathBuf> {
    let from_module = env.module_dir.as_ref().map(|dir| dir.join(path));
    let from_input = env.cd.as_ref().map(|dir| Path::new(dir).join(path));
    from_module
        .into_iter()
        .chain(Some(PathBuf::from(path)))
        .chain(from_input)
        .find(|f| f.is_file())
}

fn import(env: &mut Environ, path: &str) -> Result<()> {
    if env.wasm {
        eprintln!("Cannot import {:?} on wasm", path);
        return Ok(());
    }
    let path = find(path, env).ok_or_else(|| anyhow!("Cannot find File {:?}", path))?;
    // A file has many paths; without this, circular imports by `../` never end.
    let canonical = path
        .canonicalize()
        .with_context(|| format!("Cannot read File {:?}", path))?;
    if !env.loaded_modules.insert(canonical) {
        return Ok(());
    }
    let content = read_to_string(&path).with_context(|| format!("Cannot read File {:?}", path))?;
    match parser::cumin::cumin(&content) {
        Ok(("", cumin)) => {
            let module_dir = path.parent().map(Path::to_path_buf);
            let importer_dir = std::mem::replace(&mut env.module_dir, module_dir);
            let result = eval_cumin(env, &cumin);
            env.module_dir = importer_dir;
            result.with_context(|| format!("Error in loading {:?}", path))?;
            Ok(())
        }
        Ok((rest, _)) => bail!("Error in loading {:?}: Parsing stopped at `{}`", path, rest),
        Err(err) => bail!("Error in loading {:?}: {:?}", path, err),
    }
}

fn find_duplicated<'a>(names: impl Iterator<Item = &'a String>) -> Option<&'a String> {
    let mut used = HashSet::new();
    names.into_iter().find(|name| !used.insert(*name))
}

/// Evaluates the default values of fields
fn eval_fields(env: &Environ, sname: &str, fields: &[Param]) -> Result<Vec<Param>> {
    if let Some(name) = find_duplicated(fields.iter().map(|field| &field.0)) {
        bail!("Duplicated Key `{}` in struct `{}`", name, sname);
    }
    fields
        .iter()
        .map(|(name, typ, default)| match default {
            Some(e) => {
                let val = eval_expr(env, e)?;
                let (typ, val) = match typ {
                    Typing::Infer => (val.type_of(), val),
                    _ => (typ.clone(), val.cast(typ)?),
                };
                Ok((name.clone(), typ, Some(Expr::Val(val))))
            }
            None => {
                let typ = match typ {
                    Typing::Infer => Typing::Any,
                    _ => typ.clone(),
                };
                Ok((name.clone(), typ, None))
            }
        })
        .collect()
}

/// The struct was used before its default values are evaluated.
#[derive(Debug)]
struct PendingStruct(String);

impl fmt::Display for PendingStruct {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Circular default values of struct `{}`", self.0)
    }
}

impl std::error::Error for PendingStruct {}

/// Defines structs. Their default values may use each other regardless of the order.
fn define_structs(env: &mut Environ, stmts: &[Statement]) -> Result<()> {
    let mut pending = vec![];
    for stmt in stmts {
        if let Struct(name, fields) = stmt {
            // The last definition wins
            pending.retain(|(other, _)| *other != name);
            pending.push((name, fields));
            env.structs.insert(name.clone(), None);
        }
    }
    // Retry the structs which used pending ones, as long as others get ready
    while !pending.is_empty() {
        let mut rest = vec![];
        let mut circular = None;
        for &(name, fields) in &pending {
            match eval_fields(env, name, fields) {
                Ok(fields) => {
                    env.structs.insert(name.clone(), Some(fields));
                }
                Err(err) if err.is::<PendingStruct>() => {
                    rest.push((name, fields));
                    circular = Some(err);
                }
                Err(err) => return Err(err),
            }
        }
        match circular {
            Some(err) if rest.len() == pending.len() => return Err(err),
            _ => pending = rest,
        }
    }
    Ok(())
}

pub fn eval_cumin(env: &mut Environ, cumin: &Cumin) -> Result<Value> {
    let Cumin(stmts, body) = cumin;

    // Hoisting types and enums
    env.define_types(stmts);

    // Hoisting structs, whose default values may use types and enums
    define_structs(env, stmts)?;

    // Evaluating let, functions, load-modules
    for stmt in stmts {
        match stmt {
            Fun(name, params, body) => {
                let fun = define_function(env, params, body)?;
                env.funs.insert(name.clone(), Rc::new(fun));
            }
            Import(path) => import(env, path)?,
            Let(name, typ, e) => {
                let val = eval_expr(env, e)?.cast(typ)?;
                let typ = infer_let(env, typ, e);
                env.vars.insert(name.clone(), val);
                env.var_types.insert(name.clone(), typ);
            }
            Statement::Type(..) | Enum(..) | Struct(..) => (),
        }
    }

    eval_expr(env, body)
}

fn eval_expr(env: &Environ, expr: &Expr) -> Result<Value> {
    use Expr::*;
    let eval = |e: &Expr| eval_expr(env, e);
    let eval_all = |es: &[Expr]| es.iter().map(eval).collect::<Result<Vec<Value>>>();
    match expr {
        Val(value) => eval_value(env, value),
        Var(v) => match env.vars.get(v) {
            Some(val) => Ok(val.clone()),
            None => bail!("Undefined variable `{}`.", v),
        },
        Apply(name, args, kwargs) => {
            let args = eval_all(args)?;
            let mut kwvalues = HashMap::new();
            for (key, e) in kwargs {
                if kwvalues.insert(key.clone(), eval(e)?).is_some() {
                    bail!("Duplicated Argument `{}` for `{}`", key, name);
                }
            }
            apply(env, name, args, kwvalues)
        }
        AnonymousStruct(items) => {
            if let Some(name) = find_duplicated(items.iter().map(|item| &item.0)) {
                bail!("Duplicated Key `{}` in an AnonymousStruct", name);
            }
            let values = items
                .iter()
                .map(|(name, typ, e)| Ok((name.clone(), eval(e)?.cast(typ)?)))
                .collect::<Result<_>>()?;
            Ok(Value::Dict(None, Entries::new(values)))
        }
        Concat(x, y) => builtins::concat(&[eval(x)?, eval(y)?]),
        Add(x, y) => add(eval(x)?, eval(y)?),
        Sub(x, y) => sub(eval(x)?, eval(y)?),
        Mul(x, y) => arith(
            "*",
            eval(x)?,
            eval(y)?,
            u128::checked_mul,
            i128::checked_mul,
            |x, y| x * y,
        ),
        Div(x, y) => arith(
            "/",
            eval(x)?,
            eval(y)?,
            u128::checked_div,
            i128::checked_div,
            |x, y| x / y,
        ),
        Mod(x, y) => arith(
            "%",
            eval(x)?,
            eval(y)?,
            u128::checked_rem,
            i128::checked_rem,
            |x, y| x % y,
        ),
        Pow(x, y) => pow(eval(x)?, eval(y)?),
        Minus(x) => match eval(x)? {
            Value::Float(x) => Ok(Value::Float(-x)),
            x @ Value::Nat(_) | x @ Value::Int(_) => match x.cast(&Typing::Int)? {
                Value::Int(n) => checked("-", &Value::Nat(0), &x, n.checked_neg().map(Value::Int)),
                _ => unreachable!(),
            },
            x => bail_type_error!(compute "-" x),
        },
        And(x, y) => logic("and", eval(x)?, eval(y)?, |x, y| x && y),
        Or(x, y) => logic("or", eval(x)?, eval(y)?, |x, y| x || y),
        Xor(x, y) => logic("xor", eval(x)?, eval(y)?, |x, y| x ^ y),
        Not(x) => not(eval(x)?),
        Equal(x, y) => {
            let (a, b) = (eval(x)?, eval(y)?);
            match Typing::unify(&a.type_of(), &b.type_of()) {
                Some(typ) => Ok(Value::Bool(a.cast(&typ)? == b.cast(&typ)?)),
                None => bail!(
                    "Cannot compare different type values: {:?} and {:?}",
                    &a,
                    &b
                ),
            }
        }
        Less(x, y) => {
            let ret = match promote(eval(x)?, eval(y)?)? {
                (Value::Nat(x), Value::Nat(y)) => x < y,
                (Value::Int(x), Value::Int(y)) => x < y,
                (Value::Float(x), Value::Float(y)) => x < y,
                (x, y) => bail_type_error!(compute x "<" y),
            };
            Ok(Value::Bool(ret))
        }
        Arrayed(elements) => {
            let elements = eval_all(elements)?;
            let typ = elements.iter().try_fold(Typing::Any, |typ, elem| {
                Typing::unify(&typ, &elem.type_of())
            });
            match typ {
                Some(typ) => {
                    let values = elements
                        .iter()
                        .map(|elem| elem.cast(&typ))
                        .collect::<Result<_>>()?;
                    Ok(Value::Array(typ, values))
                }
                None => bail!(
                    "Cannot infer type of Array({:?}); Hint: Array cannot contain values with different types.",
                    &elements
                ),
            }
        }
        Tuple(elements) => Ok(Value::Tuple(eval_all(elements)?)),
        Blocked(inner) => eval_cumin(&mut env.clone(), inner),
        AsCast(e, typ) => eval(e)?.coerce(typ),
        Index(e, i) => {
            let (array, i) = (eval(e)?, eval(i)?);
            let Value::Array(_, elements) = array else {
                bail!(
                    "Cannot access elements of {:?}, because this is not array",
                    array
                );
            };
            let position = match i {
                Value::Nat(i) => usize::try_from(i).ok(),
                Value::Int(i) => usize::try_from(i).ok(),
                _ => bail!("TypeError: Index must be Nat, not {:?}", i),
            };
            match position.and_then(|i| elements.get(i)) {
                Some(element) => Ok(element.clone()),
                None => bail!(
                    "Index {:?} is out of range of Array with {} elements",
                    i,
                    elements.len()
                ),
            }
        }
        If(cond, then, els) => {
            // Checks both branches, but evaluates only one
            let typ = infer(env, expr)?;
            let val = match eval(cond)? {
                Value::Bool(true) => eval(then)?,
                Value::Bool(false) => eval(els)?,
                val => bail!("TypeError: The condition must be Bool, not {:?}", val),
            };
            val.cast(&Typing::from(&typ))
        }
        Prop(e, prop) => match eval(e)? {
            Value::Dict(name, entries) => match entries.iter().find(|(field, _)| field == prop) {
                Some((_, val)) => Ok(val.clone()),
                None => bail!(
                    "Cannot find property {} in {:?}",
                    prop,
                    Value::Dict(name, entries)
                ),
            },
            val => bail!("Cannot access properties in {:?}", val),
        },
    }
}

/// Application of a builtin function, a struct, a type or a function
fn apply(
    env: &Environ,
    name: &str,
    args: Vec<Value>,
    kwargs: HashMap<String, Value>,
) -> Result<Value> {
    let no_kwargs = || match kwargs.keys().min() {
        Some(key) => bail!("Unexpected Argument `{}` for `{}`", key, name),
        None => Ok(()),
    };
    match name {
        "Some" => {
            no_kwargs()?;
            assert_args_eq!(name, args.len(), 1);
            let val = args[0].clone();
            Ok(Value::Optional(val.type_of(), Box::new(Some(val))))
        }
        "not" => {
            no_kwargs()?;
            assert_args_eq!(name, args.len(), 1);
            not(args[0].clone())
        }
        "concat" => {
            no_kwargs()?;
            builtins::concat(&args)
        }
        "reverse" => {
            no_kwargs()?;
            assert_args_eq!(name, args.len(), 1);
            builtins::reverse(&args[0])
        }
        _ => {
            if let Some(fields) = env.structs.get(name) {
                let fields = fields
                    .as_ref()
                    .ok_or_else(|| PendingStruct(name.to_string()))?;
                let values = bind_args(env, name, fields, args, kwargs)?;
                Ok(Value::Dict(Some(name.to_string()), Entries::new(values)))
            } else if let Some(variants) = env.types.get(name) {
                no_kwargs()?;
                assert_args_eq!(name, args.len(), 1);
                match variants.iter().find_map(|typ| args[0].cast(typ).ok()) {
                    Some(val) => Ok(Value::Wrapped(
                        Typing::UserTyping(name.to_string()),
                        Box::new(val),
                    )),
                    None => bail!("Cannot up-cast `{:?}` <: `{}`.", args[0].type_of(), name),
                }
            } else if let Some(fun) = env.funs.get(name) {
                let values = bind_args(&fun.env, name, &fun.params, args, kwargs)?;
                let mut env_inner = fun.env.clone();
                env_inner.vars.extend(values);
                let types = fun.params.iter();
                env_inner
                    .var_types
                    .extend(types.map(|(name, typ, _)| (name.clone(), Type::from(typ))));
                eval_expr(&env_inner, &fun.body)
            } else {
                bail!("Cannot resolve name `{}`.", name)
            }
        }
    }
}

/// Values of `params`, taken from `args`, `kwargs`, or the default values evaluated in `env`
fn bind_args(
    env: &Environ,
    callee: &str,
    params: &[Param],
    args: Vec<Value>,
    mut kwargs: HashMap<String, Value>,
) -> Result<Vec<(String, Value)>> {
    assert_args_leq!(callee, args.len(), params.len());
    let mut args = args.into_iter();
    let mut values = vec![];
    for (name, typ, default) in params {
        let val = if let Some(val) = args.next() {
            val
        } else if let Some(val) = kwargs.remove(name) {
            val
        } else if let Some(e) = default {
            eval_expr(env, e)?
        } else {
            bail!("Not supplied Argument `{}` for `{}`", name, callee);
        };
        values.push((name.clone(), val.cast(typ)?));
    }
    if let Some(key) = kwargs.keys().min() {
        bail!("Unexpected Argument `{}` for `{}`", key, callee);
    }
    Ok(values)
}

/// Casts two numbers to their common type. Other values are left as they are.
fn promote(x: Value, y: Value) -> Result<(Value, Value)> {
    match Typing::unify(&x.type_of(), &y.type_of()) {
        Some(typ @ Typing::Int) | Some(typ @ Typing::Float) => Ok((x.cast(&typ)?, y.cast(&typ)?)),
        _ => Ok((x, y)),
    }
}

fn checked(op: &str, x: &Value, y: &Value, result: Option<Value>) -> Result<Value> {
    result.ok_or_else(|| {
        anyhow!(
            "ArithmeticError: overflow or division by zero in {:?} `{}` {:?}.",
            x,
            op,
            y
        )
    })
}

fn arith(
    op: &str,
    x: Value,
    y: Value,
    nat: fn(u128, u128) -> Option<u128>,
    int: fn(i128, i128) -> Option<i128>,
    float: fn(f64, f64) -> f64,
) -> Result<Value> {
    use Value::*;
    let (x, y) = promote(x, y)?;
    let ret = match (&x, &y) {
        (Nat(x), Nat(y)) => nat(*x, *y).map(Nat),
        (Int(x), Int(y)) => int(*x, *y).map(Int),
        (Float(x), Float(y)) => Some(Float(float(*x, *y))),
        _ => bail_type_error!(compute x op y),
    };
    checked(op, &x, &y, ret)
}

fn add(x: Value, y: Value) -> Result<Value> {
    match (x, y) {
        (Value::Str(x), Value::Str(y)) => Ok(Value::Str(x + &y)),
        (x, y) => arith("+", x, y, u128::checked_add, i128::checked_add, |x, y| {
            x + y
        }),
    }
}

fn sub(x: Value, y: Value) -> Result<Value> {
    match (&x, &y) {
        // Nat - Nat can be negative
        (Value::Nat(a), Value::Nat(b)) if a < b => {
            let ret = i128::try_from(b - a).ok().map(|d| Value::Int(-d));
            checked("-", &x, &y, ret)
        }
        _ => arith("-", x, y, u128::checked_sub, i128::checked_sub, |x, y| {
            x - y
        }),
    }
}

fn pow(x: Value, y: Value) -> Result<Value> {
    use Value::*;
    let powi = |x: f64, y: i128| match i32::try_from(y) {
        Ok(y) => x.powi(y),
        Err(_) => x.powf(y as f64),
    };
    let exponent = match &y {
        Nat(n) => u32::try_from(*n).ok(),
        Int(n) => u32::try_from(*n).ok(),
        _ => None,
    };
    let ret = match (&x, &y) {
        (Float(a), Nat(b)) => Some(Float(powi(*a, i128::try_from(*b).unwrap_or(i128::MAX)))),
        (Float(a), Int(b)) => Some(Float(powi(*a, *b))),
        (Float(a), Float(b)) => Some(Float(a.powf(*b))),
        (Nat(a), Int(b)) if *b < 0 => Some(Float(powi(*a as f64, *b))),
        (Int(a), Int(b)) if *b < 0 => Some(Float(powi(*a as f64, *b))),
        (Nat(a), Float(b)) => Some(Float((*a as f64).powf(*b))),
        (Int(a), Float(b)) => Some(Float((*a as f64).powf(*b))),
        (Nat(a), Nat(_)) | (Nat(a), Int(_)) => exponent.and_then(|n| a.checked_pow(n)).map(Nat),
        (Int(a), Nat(_)) | (Int(a), Int(_)) => exponent.and_then(|n| a.checked_pow(n)).map(Int),
        _ => bail_type_error!(compute x "**" y),
    };
    checked("**", &x, &y, ret)
}

fn logic(op: &str, x: Value, y: Value, f: fn(bool, bool) -> bool) -> Result<Value> {
    match (x, y) {
        (Value::Bool(x), Value::Bool(y)) => Ok(Value::Bool(f(x, y))),
        (x, y) => bail_type_error!(compute x op y),
    }
}

fn not(x: Value) -> Result<Value> {
    match x {
        Value::Bool(x) => Ok(Value::Bool(!x)),
        x => bail_type_error!(compute "not" x),
    }
}

fn eval_value(env: &Environ, value: &Value) -> Result<Value> {
    use Value::*;
    match value {
        Env(v, default_value) => match (env.env_vars.get(v), default_value) {
            (Some(val), _) => Ok(Str(val.to_string())),
            (None, Some(def)) => Ok(Str(def.to_string())),
            _ => bail!("Undefined env variable {}", v),
        },
        EnumVariant(s, t) => {
            // check existence
            if let Some(variants) = env.enums.get(s) {
                if variants.iter().any(|v| v == t) {
                    Ok(EnumVariant(s.to_string(), t.to_string()))
                } else {
                    bail!("Enum {} doesnt have {}", s, t)
                }
            } else {
                bail!("Not found Enum {}", s)
            }
        }
        _ => Ok(value.clone()),
    }
}

/// A function with the environment where it was defined
pub(crate) struct Function {
    pub env: Environ,
    pub params: Vec<Param>,
    pub body: Expr,
    /// Type of the returned value
    pub typ: Type,
}

#[derive(Clone, Default)]
pub struct Environ {
    cd: Option<String>,
    // Directory of the module being loaded, `None` in the input file
    module_dir: Option<PathBuf>,
    wasm: bool,
    pub(crate) types: HashMap<String, Vec<Typing>>,
    // `None` until the default values are evaluated
    pub(crate) structs: HashMap<String, Option<Vec<Param>>>,
    pub(crate) enums: HashMap<String, Vec<String>>,
    vars: HashMap<String, Value>,
    // Static types of `vars`, and of variables not evaluated yet while type checking
    pub(crate) var_types: HashMap<String, Type>,
    // There may be other names than known ones. Only for type checking
    pub(crate) opaque: bool,
    env_vars: HashMap<String, String>,
    // Canonical paths
    loaded_modules: HashSet<PathBuf>,
    // `Rc`, because functions are cloned into the environments of all later functions
    pub(crate) funs: HashMap<String, Rc<Function>>,
}

impl Environ {
    pub fn new(cd: Option<String>) -> Self {
        Self {
            cd,
            env_vars: env::vars().collect(),
            ..Self::default()
        }
    }
    pub(crate) fn define_types(&mut self, stmts: &[Statement]) {
        for stmt in stmts {
            match stmt {
                Statement::Type(name, types) => {
                    self.types.insert(name.clone(), types.clone());
                }
                Enum(name, variants) => {
                    self.enums.insert(name.clone(), variants.clone());
                }
                _ => (),
            }
        }
    }
    /// For type checking after `use`, which can redefine any name
    pub(crate) fn forget(&mut self) {
        *self = Self {
            opaque: true,
            ..Self::default()
        };
    }
    pub fn wasm() -> Self {
        Self {
            wasm: true,
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod test_eval_from_parse {
    use crate::eval::eval;
    use crate::json::JSON;
    use crate::parser::cumin::cumin;

    macro_rules! assert_eval {
        ($code:expr, $json:expr) => {
            assert_eq!(eval(cumin($code).unwrap().1, None).unwrap(), $json);
        };
    }

    #[test]
    fn test_numbers() {
        assert_eval!("-1", JSON::Int(-1));
        assert_eval!("-1 + 3", JSON::Int(2));
        assert_eval!("-1 / 2", JSON::Int(0));
        assert_eval!("1 + 2 * 3", JSON::Nat(7));
        assert_eval!("(1 + 2) * 3", JSON::Nat(9));
    }

    #[test]
    fn test_bools() {
        assert_eval!(
            "[true or true, true or false, false or true, false or false]",
            JSON::Array(vec![
                JSON::Bool(true),
                JSON::Bool(true),
                JSON::Bool(true),
                JSON::Bool(false)
            ])
        );
        assert_eval!(
            "[true and true, true and false, false and true, false and false]",
            JSON::Array(vec![
                JSON::Bool(true),
                JSON::Bool(false),
                JSON::Bool(false),
                JSON::Bool(false)
            ])
        );
        assert_eval!(
            "[true xor true, true xor false, false xor true, false xor false]",
            JSON::Array(vec![
                JSON::Bool(false),
                JSON::Bool(true),
                JSON::Bool(true),
                JSON::Bool(false)
            ])
        );
    }

    #[test]
    fn test_builtins() {
        assert_eval!("Some(1)", JSON::Nat(1));
        assert_eval!("Some(1 + 2)", JSON::Nat(3));
        assert_eval!("not(true)", JSON::Bool(false));
        assert_eval!("concat()", JSON::Array(vec![]));
        assert_eval!("concat([1])", JSON::Array(vec![JSON::Nat(1)]));
        assert_eval!(
            "concat([1], [2])",
            JSON::Array(vec![JSON::Nat(1), JSON::Nat(2)])
        );
        assert_eval!(
            "concat([1], [2], [3])",
            JSON::Array(vec![JSON::Nat(1), JSON::Nat(2), JSON::Nat(3)])
        );
        assert_eval!(
            "reverse([1, 2, 3])",
            JSON::Array(vec![JSON::Nat(3), JSON::Nat(2), JSON::Nat(1)])
        );
    }

    #[test]
    fn test_compare() {
        assert_eval!("let x = 2; x == 2", JSON::Bool(true));
        assert_eval!("let x = 2; 2 < x + 1", JSON::Bool(true));
        assert_eval!("[] == []", JSON::Bool(true));
        assert_eval!("[1] == [1]", JSON::Bool(true));
        assert_eval!("[1, 2] == concat([1], [2])", JSON::Bool(true));
        assert_eval!("[1, 2] != [2, 1]", JSON::Bool(true));
        assert_eval!("{{ x=1 }} == {{ x=1 }}", JSON::Bool(true));
        assert_eval!("{{ x=1, y=1 }} == {{ y=1, x=1 }}", JSON::Bool(true));
        assert_eval!("{{ x=1, y=2 }} != {{ y=1, x=2 }}", JSON::Bool(true));
        assert_eval!("let x: Int = 1; x == 1", JSON::Bool(true));
        assert_eval!(
            "let x: Int = 1; let y: Nat = 1; [x] == [y]",
            JSON::Bool(true)
        );
    }

    #[test]
    fn test_optional() {
        assert_eval!(
            "[None, Some(1)]",
            JSON::Array(vec![JSON::Null, JSON::Nat(1)])
        );
    }

    #[test]
    fn test_dict() {
        assert_eval!("{{}}", JSON::Dict(vec![]));
        assert_eval!(
            "{{ x = 1, y = 2, }}",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Nat(1)),
                ("y".to_string(), JSON::Nat(2)),
            ])
        );
        assert_eval!(
            "{{ x: Float = 1, y = 2, }}",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Float(1.0)),
                ("y".to_string(), JSON::Nat(2)),
            ])
        );
    }

    #[test]
    fn test_array() {
        use JSON::*;
        assert_eval!("[1, 2, 3]", Array(vec![Nat(1), Nat(2), Nat(3)]));
        assert_eval!(
            "[1, 2, 3, -1]",
            Array(vec![Int(1), Int(2), Int(3), Int(-1)])
        );
        assert_eval!("[None]", Array(vec![Null]));
        assert_eval!("[Some(1), Some(-1)]", Array(vec![Int(1), Int(-1)]));
        assert_eval!("[1, 2] ++ [] ++ [3]", Array(vec![Nat(1), Nat(2), Nat(3)]));
        assert_eval!(
            "reverse([2, 1]) ++ [] ++ [3]",
            Array(vec![Nat(1), Nat(2), Nat(3)])
        );
    }

    #[test]
    fn test_struct() {
        assert_eval!(
            "struct P { x: Nat, y: Nat } P(1, 2)",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Nat(1)),
                ("y".to_string(), JSON::Nat(2)),
            ])
        );
        assert_eval!(
            "struct P { x: Nat, y: Nat = 100 } P(1, 2)",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Nat(1)),
                ("y".to_string(), JSON::Nat(2)),
            ])
        );
        assert_eval!(
            "struct P { x: Nat, y: Nat = 100 } P(1)",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Nat(1)),
                ("y".to_string(), JSON::Nat(100)),
            ])
        );
        assert_eval!(
            "struct P { x: Nat, y: Nat } P{ x = 1, y = 2 }",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Nat(1)),
                ("y".to_string(), JSON::Nat(2)),
            ])
        );
        assert_eval!(
            "struct P { x: Nat, y: Nat } P{ y = 2, x = 1 }",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Nat(1)),
                ("y".to_string(), JSON::Nat(2)),
            ])
        );
        assert_eval!(
            "struct P { x: Nat = 42, y: Nat } P{ x = 1, y = 2 }",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Nat(1)),
                ("y".to_string(), JSON::Nat(2)),
            ])
        );
        assert_eval!(
            "struct P { x: Nat = 42, y: Nat } P{ y = 2 }",
            JSON::Dict(vec![
                ("x".to_string(), JSON::Nat(42)),
                ("y".to_string(), JSON::Nat(2)),
            ])
        );
        assert_eval!(
            "struct P { x = 42 } P(2)",
            JSON::Dict(vec![("x".to_string(), JSON::Nat(2))])
        );
    }

    #[test]
    fn test_enum() {
        assert_eval!(
            "enum X { Zoo, Park } X::Park",
            JSON::Str("Park".to_string())
        );
        assert_eval!("enum X { Zoo, Park } X::Zoo", JSON::Str("Zoo".to_string()));
    }

    #[test]
    fn test_type() {
        assert_eval!(
            "type T = Int | String; [T(1), T(\"hoge\")]",
            JSON::Array(vec![JSON::Int(1), JSON::Str("hoge".to_string())])
        );
    }

    macro_rules! assert_cannot_eval {
        ($code:expr) => {
            assert!(eval(cumin($code).unwrap().1, None).is_err());
        };
    }

    #[test]
    fn test_type_error() {
        assert_cannot_eval!("let n: Nat = -1; n");
        assert_cannot_eval!("let xs: Array<Nat> = [-1]; xs");
        assert_cannot_eval!("let xs: Option<Nat> = Some(-1); xs");
    }

    #[test]
    fn test_fn() {
        assert_eval!("fn f() = 1; f()", JSON::Nat(1));
        assert_eval!("let f() = 1; f()", JSON::Nat(1));
        assert_eval!("fn f(x: Int) = x - 1; f(3)", JSON::Int(2));
        assert_eval!("fn f(x: Int, y: Int = 0) = x - y; f(3)", JSON::Int(3));
        assert_eval!("fn f(x: Int, y: Int = 0) = x - y; f{x=3}", JSON::Int(3));
        assert_eval!(
            "fn f(x: Int, y: Int = 0) = x - y; f{y=2, x=3}",
            JSON::Int(1)
        );
        assert_eval!(
            "fn f(x: Int) = {{ x = x - 1 }}; f(3)",
            JSON::Dict(vec![("x".to_string(), JSON::Int(2))])
        );
        assert_eval!(
            "let f(x: Int) = x; fn g (x: Int) = f(x); g(2)",
            JSON::Int(2)
        );
    }

    #[test]
    fn test_tuple() {
        assert_eval!(
            "(1, 2, 3)",
            JSON::Array(vec![JSON::Nat(1), JSON::Nat(2), JSON::Nat(3)])
        );
        assert_eval!(
            "struct S{x:Int}
            (1, (S(2), \"3\"))",
            JSON::Array(vec![
                JSON::Nat(1),
                JSON::Array(vec![
                    JSON::Dict(vec![("x".to_string(), JSON::Int(2))]),
                    JSON::Str("3".to_string())
                ]),
            ])
        );
    }

    #[test]
    fn test_prop() {
        assert_eval!(
            "
            struct X { value: Nat }
            let x = X(42);
            x.value
            ",
            JSON::Nat(42)
        );
        assert_eval!(
            "
            struct X { value: Nat }
            struct Y { x: X }
            let y = Y(X(42));
            y.x.value
            ",
            JSON::Nat(42)
        );
    }

    #[test]
    fn test_hoist() {
        assert_eval!(
            "
            struct Item {
                id: Int,
                dir: Direction = Direction::Unknown,
            }
            enum Direction {
                Unknown,
                East,
                West,
            }
            [Item(0, Direction::East)]
            ",
            JSON::Array(vec![JSON::Dict(vec![
                ("id".to_string(), JSON::Int(0)),
                ("dir".to_string(), JSON::Str("East".to_string()))
            ])])
        );
        assert_eval!(
            "
            struct Item {
                id: Int,
                name: Name,
            }
            struct Name {
                value: String,
            }
            [Item(0, Name(\"cympfh\"))]
            ",
            JSON::Array(vec![JSON::Dict(vec![
                ("id".to_string(), JSON::Int(0)),
                (
                    "name".to_string(),
                    JSON::Dict(vec![("value".to_string(), JSON::Str("cympfh".to_string()))])
                )
            ])])
        );
    }
}
