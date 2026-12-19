fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match workflow_core::run_cli_args(&args) {
        Ok(out) => println!("{out}"),
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(2);
        }
    }
}
