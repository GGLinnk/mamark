/// Write the events of level `info` and above to standard error.
pub fn start() {
    if let Err(error) = tracing_subscriber::fmt().with_writer(std::io::stderr).try_init() {
        eprintln!("mamark: cannot start logging: {error}");
    }
}
