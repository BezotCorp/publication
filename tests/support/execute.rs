use std::process::{Command, Output};

pub(crate) fn execute(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_publication"))
        .args(arguments)
        .output()
        .expect("Publication executable failed")
}
