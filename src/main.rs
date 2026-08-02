use abidec::{decode_types, parse_hex, StaticType};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(type_list) = args.next() else {
        eprintln!("usage: abidec <type[,type...]> <hex-data>");
        return ExitCode::from(2);
    };
    if type_list == "--help" || type_list == "-h" {
        print_help();
        return ExitCode::SUCCESS;
    }
    let Some(payload) = args.next() else {
        eprintln!("missing hex payload");
        return ExitCode::from(2);
    };
    if args.next().is_some() {
        eprintln!("too many arguments");
        return ExitCode::from(2);
    }
    let types = match parse_types(&type_list) {
        Ok(types) => types,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let data = match parse_hex(&payload) {
        Ok(data) => data,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    match decode_types(&types, &data) {
        Ok(values) => {
            for (ty, value) in types.iter().zip(values) {
                println!("{} {}", ty.name(), value);
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn parse_types(input: &str) -> Result<Vec<StaticType>, String> {
    let mut types = Vec::new();
    for part in input.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            return Err("empty type in list".to_string());
        }
        types.push(trimmed.parse::<StaticType>().map_err(|e| e.to_string())?);
    }
    Ok(types)
}

fn print_help() {
    println!("abidec decodes static ABI return words");
    println!();
    println!("usage: abidec <type[,type...]> <hex-data>");
    println!("types: uint256 address bool bytes32 uint8");
    println!("example: abidec uint256,address 0x...");
}
