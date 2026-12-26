//! The command line.
fn main() -> std::process::ExitCode {
    raster_engine::cli::run(std::env::args_os().skip(1)).into()
}
