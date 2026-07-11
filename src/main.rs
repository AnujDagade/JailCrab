mod isolate;
mod metadata;

use std::env;
use std::fs;
use std::path::Path;
use std::process;

use nix::libc::wait;

use crate::metadata::create_id_map;

fn main() {
    /*
     * figure out how to use single path with join
     * the hell with borrow checker
     */
    let data_path = Path::new("/var/lib/jail_crab");

    let new_root = data_path.join("roots");

    isolate::get_rootfs(
        "https://dl-cdn.alpinelinux.org/alpine/latest-stable/releases/x86_64/alpine-minirootfs-3.24.0-x86_64.tar.gz",
        &new_root,
    ).unwrap();

    /*
     * later this fun is going to get called after creating a container first 22:02
     *
     */
    create_id_map("tmp_name", data_path);

    if !new_root.exists() {
        fs::create_dir_all(&new_root)
            .map_err(|e| format!("Failed to create new roots dir {}", e))
            .unwrap();
    }

    let _args: Vec<String> = env::args().collect();
    isolate::isolate_root().unwrap();
    isolate::pivot_root_fs(&new_root).unwrap();

    let mut iput = String::new();

    let mut child = process::Command::new("/bin/sh")
        .spawn()
        .expect("Failed to create child");

    let ecode = child.wait().expect("Failed to wait for child it got away");

    assert!(ecode.success());

    std::io::stdin()
        .read_line(&mut iput)
        .expect("Failed to read line");
}
