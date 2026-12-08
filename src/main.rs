use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the
// system allocator, and its memory use stays predictable under load.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    app::configure().run()
}
