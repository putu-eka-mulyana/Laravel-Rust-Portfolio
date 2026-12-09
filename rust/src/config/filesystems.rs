use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    filesystems.add_disk("local", LocalDisk::new("../storage/app/private"));
    filesystems.add_disk(
        "public",
        LocalDisk::new("../storage/app/public").mount("/storage").public(),
    );
    filesystems
}
