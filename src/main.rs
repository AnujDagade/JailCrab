mod commands;
mod isolate;
mod metadata;
use std::env;
use std::format;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::print;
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
    let args: Vec<String> = env::args().collect();
    let command: &String = &args[1];
    let rootfs_url;
    let image_name;
    let image_store_path = data_path.join("images/imagestore.txt");

    if !new_root.exists() {
        fs::create_dir_all(&new_root)
            .map_err(|e| format!("Failed to create new roots dir {}", e))
            .unwrap();
    }
    if let Some(parent) = image_store_path.parent() {
        fs::create_dir_all(parent);
    }

    match command.as_str() {
        "pull" => {
            rootfs_url = &args[2];
            image_name = &args[3];
            commands::pull(image_name, rootfs_url, &image_store_path);
        }
        "run" => {
            image_name = &args[2];
            isolate::isolate_root().unwrap();
            let new_root_path = &new_root.join(image_name);

            print!("new root path: {}", new_root_path.to_str().unwrap());

            isolate::pivot_root_fs(new_root_path).unwrap();
            let dir_changed = env::set_current_dir("/");
            match dir_changed {
                Ok(_) => println!("Current dir changed to new root"),
                Err(e) => println!("Failed to change current dir to new root: {}", e),
            }
            let old_env_path = env::var("PATH").unwrap_or_default();

            //Learn more about closure that is used here
            let mut child = process::Command::new("/bin/sh");
            unsafe {
                child.pre_exec(|| isolate::mount_proc());
            }

            print!("{}", format!("/bin:{}", old_env_path));

            let mut spawned_child = child
                .env("PATH", format!("/bin:{}", old_env_path))
                .spawn()
                .expect("Failed to create child process");

            let ecode = spawned_child
                .wait()
                .expect("Failed to wait for child it got away");

            assert!(ecode.success());
        }
        _ => {
            println!("Hey you are wrong,This is serious be correct next time or ....");
        }
    }

    //https://dl-cdn.alpinelinux.org/alpine/latest-stable/releases/x86_64/alpine-minirootfs-3.24.0-x86_64.tar.gz

    let mut iput = String::new();

    std::io::stdin()
        .read_line(&mut iput)
        .expect("Failed to read line");
}
