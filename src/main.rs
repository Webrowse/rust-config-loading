use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("usage: config_demo <config_file>");
        process::exit(1);
    }

    let path = &args[1];

    let contents = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("error reading file: {e}");
            process::exit(1);
        }
    };

    let port = match parse_port(&contents) {
        Ok(Some(port)) => port,
        Ok(None) => 8080,
        Err(e) => {
            eprintln!("{e}");
            process::exit(1);
        }
    };

    println!("server will start on port {port}");
}

fn parse_port(input: &str) -> Result<Option<u16>, String> {
    for line in input.lines() {
        let line = line.trim();
        if line.starts_with("port=") {
            let value = &line[5..];

            if value.is_empty() {
                return Err("port is specified but empty".to_string());
            }

            let port = value
                .parse::<u16>()
                .map_err(|_| "port must be a valid u16 number".to_string())?;

            return Ok(Some(port));
        }
    }

    Ok(None)
}

