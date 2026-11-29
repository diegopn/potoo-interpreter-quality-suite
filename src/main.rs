fn main() {
    let code = potoo_interpreter_quality_suite::cli::run(std::env::args().skip(1).collect());
    if code != 0 {
        std::process::exit(code);
    }
}
