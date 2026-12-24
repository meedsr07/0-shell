use std::env;
use std::path::PathBuf;

pub fn find_binary(name: &str) -> Option<PathBuf> {
    let exe_path = env::current_exe().ok()?;
    let bin_dir = exe_path.parent()?;
    let candidate = bin_dir.join(name);

    if candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}
