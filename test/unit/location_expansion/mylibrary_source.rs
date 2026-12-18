// `rustc_flags` and `rustc_env` both expand `$(execpath source_flags.txt)`, a
// checked-in file whose path is the same in every configuration, so this
// crate's `Rustc` action stays path mapped. The build fails if either path
// does not resolve in the sandbox.
#[cfg(not(test_flag))]
compile_error!("source_flags.txt was not passed to rustc");

pub const MY_SOURCE: &[u8] = include_bytes!(env!("MY_SOURCE"));
