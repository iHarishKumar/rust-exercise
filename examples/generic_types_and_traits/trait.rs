#![allow(unused)]

// Trait
struct Solidity {
    version: String,
}

struct Vyper {
    version: String,
}

// Define and implement a trait
trait Compiler {
    fn compile(&self, file_path: &str) -> String;
    fn help(&self) -> String {
        "Good luck!".to_string()
    }
}

impl Compiler for Solidity {
    fn compile(&self, file_path: &str) -> String {
        format!("solc {} ", file_path)
    }
}

impl Compiler for Vyper {
    fn compile(&self, file_path: &str) -> String {
        format!("vyper {} ", file_path)
    }
}

fn compile(lang: &impl Compiler, file_path: &str) -> String {
    lang.compile(file_path)
}

fn main() {
    let sol = Solidity {
        version: "0.8.20".to_string(),
    };
    let vyper = Vyper {
        version: "0.3.10".to_string(),
    };

    println!("{}", compile(&sol, "./contracts/MyContract.sol"));
    println!("{}", compile(&vyper, "./contracts/MyContract.vy"));

    println!("{}", sol.compile("./contracts/MyContract.sol"));
    println!("{}", vyper.compile("./contracts/MyContract.vy"));

    println!("{}", sol.help());
    println!("{}", vyper.help());
}

struct Foundry {
    version: String,
}

struct Cargo {
  version: String,
}

trait Tester {
    fn test(&self, file_path: &str) -> String;
}

impl Tester for Foundry {
  fn test(&self, file_path: &str) -> String {
    format!("forge test {}", file_path)
  }
}

impl Tester for Cargo {
  fn test(&self, file_path: &str) -> String {
    format!("cargo test {}", file_path)
  }
}

fn test(lang: &impl Tester, file_path: &str) -> String {
  lang.test(file_path)
}

#[test]
fn test_tester() {
    let foundry = Foundry {
        version: "0.3.0".to_string(),
    };
    let cargo = Cargo {
        version: "1.87.0".to_string(),
    };

    assert_eq!(foundry.test("hello.sol"), "forge test hello.sol");
    assert_eq!(cargo.test("hello.rs"), "cargo test hello.rs");

    assert_eq!(test(&foundry, "hello.sol"), "forge test hello.sol");
    assert_eq!(test(&cargo, "hello.rs"), "cargo test hello.rs");
}

