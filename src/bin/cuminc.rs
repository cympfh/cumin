use std::fs::read_to_string;
use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result, bail};
use clap::{Parser, ValueEnum};

use cumin::eval::eval;
use cumin::parser::cumin::cumin;

/// Compiles Cumin to JSON or YAML
#[derive(Debug, Parser)]
#[command(version)]
struct Opt {
    #[arg(
        short = 'T',
        long = "type",
        value_enum,
        ignore_case = true,
        default_value = "json"
    )]
    output_type: OutputType,

    /// File name, or `-` for stdin
    #[arg(value_name = "INPUT", default_value = "-")]
    input_cumin: String,
}

#[derive(Debug, Clone, ValueEnum)]
enum OutputType {
    Json,
    Yaml,
}

fn cat(file_name: &str) -> Result<String> {
    if file_name == "-" {
        let mut content = String::new();
        std::io::stdin().read_to_string(&mut content)?;
        Ok(content)
    } else {
        read_to_string(file_name).with_context(|| format!("Cannot read File {:?}", file_name))
    }
}

fn main() -> Result<()> {
    let opt = Opt::parse();
    let content = cat(&opt.input_cumin)?;
    if let Ok((rest, cumin)) = cumin(content.as_str()) {
        if !rest.is_empty() {
            eprintln!("Parsing Stop with `{}`", rest);
            eprintln!("read conf: {:?}", &cumin);
            bail!("Parsing Failed.");
        }
        let cd = Path::new(&opt.input_cumin)
            .parent()
            .map(|path| String::from(path.to_str().unwrap()));
        let json = eval(cumin, cd)?;
        match opt.output_type {
            OutputType::Json => println!("{}", json.stringify()),
            OutputType::Yaml => {
                let value: serde_json::Value = serde_json::from_str(&json.stringify())?;
                print!("{}", serde_saphyr::to_string(&value)?);
            }
        }
    } else {
        bail!("Parse Error");
    }
    Ok(())
}
