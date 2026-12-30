use crate::eval::{eval_in, Environ};
use crate::json::JSON;
use crate::parser::cumin::Cumin;
use anyhow::Result;

pub fn eval_wasm(cumin: Cumin) -> Result<JSON> {
    eval_in(Environ::wasm(), &cumin)
}
