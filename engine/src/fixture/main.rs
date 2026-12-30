//! Standalone subprocess for supervisor and local MCP integration tests.
mod mcp;
use std::{env, fs, io};

fn drain_input() {
    let bytes = io::copy(&mut io::stdin().lock(), &mut io::sink()).unwrap();
    assert!(bytes > 0, "expected a supervisor or worker request");
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    match args[0].as_str() {
        "success" => assert_eq!(args.len(), 1),
        "emit" => print!("{}", args[1]),
        "supervisor" => {
            drain_input();
            print!("{}", args[1]);
        }
        "worker" => {
            drain_input();
            assert_eq!(fs::read_to_string("src/main.rs").unwrap(), "fn main() {}");
            fs::write("src/main.rs", "fn main(){ }\n").unwrap();
            println!("ok");
        }
        "retry" => {
            drain_input();
            print!("retry");
        }
        "mcp" => {
            assert_eq!(args, ["mcp", "serve"]);
            mcp::mock_mcp();
        }
        mode => panic!("unexpected fixture mode {mode}"),
    }
}
