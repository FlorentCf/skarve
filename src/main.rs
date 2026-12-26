//! The command line by its older name, for programs that call it. New ones use `skarve`.
fn main() -> std::process::ExitCode {
    raster_engine::cli::run(std::env::args_os().skip(1)).into()
}
