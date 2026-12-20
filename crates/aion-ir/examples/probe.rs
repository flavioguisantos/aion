//! Experimental adapter for the isolated differential test harness.
use std::{
    env,
    io::{self, Read},
    process::ExitCode,
};

fn main() -> ExitCode {
    let mut source = String::new();
    if io::stdin()
        .take(1_048_577)
        .read_to_string(&mut source)
        .is_err()
        || source.len() > 1_048_576
    {
        eprintln!("E-INPUT");
        return ExitCode::FAILURE;
    }
    let ir = match aion_ir::lower(&source) {
        Ok(ir) => ir,
        Err(e) => {
            eprintln!("{e:?}");
            return ExitCode::FAILURE;
        }
    };
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("emit") if args.next().is_none() => match ir.emit_rust() {
            Ok(text) => print!("{text}"),
            Err(e) => {
                eprintln!("{e:?}");
                return ExitCode::FAILURE;
            }
        },
        Some("eval") => {
            let Ok(values) = args
                .map(|x| x.parse::<i32>())
                .collect::<Result<Vec<_>, _>>()
            else {
                return ExitCode::FAILURE;
            };
            match ir.evaluate(&values) {
                Ok(v) => println!("{v}"),
                Err(e) if e.code == "E-OVERFLOW" => println!("{}", e.code),
                Err(e) => {
                    eprintln!("{e:?}");
                    return ExitCode::FAILURE;
                }
            }
        }
        _ => return ExitCode::FAILURE,
    }
    ExitCode::SUCCESS
}
