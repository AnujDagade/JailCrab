use nix::sched::{CloneFlags, unshare};

use flate2::read::GzDecoder;
use nix::mount::{MntFlags, MsFlags, mount, umount2};
use nix::unistd::{chdir, pivot_root};
use reqwest;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::{env, print};
use tar::Archive;

use crate::global_configs;

pub fn isolate_root() -> Result<(), String> {
    let flags = CloneFlags::CLONE_NEWNS | CloneFlags::CLONE_NEWPID | CloneFlags::CLONE_NEWUTS;

    unshare(flags).map_err(|e| format!("Failed to isolate process {}", e))?;

    println!("Successfully isolated into new namespaces!");
    Ok(())
}

pub fn pivot_root_fs(root_path: &Path) -> Result<(), String> {
    mount(
        None::<&str>,
        "/",
        None::<&str>,
        MsFlags::MS_PRIVATE | MsFlags::MS_REC,
        None::<&str>,
    )
    .map_err(|e| format!("Failed to make root private {}", e))?;

    //What will happen when if mounted path without isolation
    mount(
        Some(root_path),
        root_path,
        None::<&str>,
        MsFlags::MS_BIND | MsFlags::MS_REC | MsFlags::MS_PRIVATE,
        None::<&str>,
    )
    .map_err(|e| format!("Failed to mount new root path {}", e))?;

    let old_root = root_path.join(".old_root");

    if !old_root.exists() {
        fs::create_dir_all(&old_root)
            .map_err(|e| format!("Failed to create a dir to store old root {}", e))?;
    }

    let pid = std::process::id();
    println!("Current PID: {}", pid);

    pivot_root(root_path, &old_root).map_err(|e| format!("Failed to pivot root {}", e))?;

    let curr_dir = env::current_dir().unwrap();

    println!("Current directory: {}", curr_dir.display());

    Ok(())
}

pub fn mount_proc() -> Result<(), std::io::Error> {
    let proc = Path::new("/proc");
    if proc.is_dir() {
        let proc_mount = mount(
            Some("proc"),
            "/proc",
            Some("proc"),
            MsFlags::empty(),
            None::<&str>,
        );
        match proc_mount {
            Ok(_) => println!("Proc file system mount successful"),
            Err(e) => eprintln!(
                "Warning: Failed to mount proc ({}). Continuing anyway...",
                e
            ),
        }
    }

    Ok(())
}

//TODO: Optimize this using streaming use read trait
pub fn get_rootfs(
    rootfs_url: &str,
    root_path: &Path,
    image_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let response = reqwest::blocking::get(rootfs_url)?;
    let container_path = &global_configs::CONFIG_PATHS.new_root_path;
    println!("Network response received. Status: {}", response.status());
    let temp_archive = &global_configs::CONFIG_PATHS
        .images_path
        .join(image_name.to_owned() + ".tar.gz");

    if response.status().is_success() {
        println!("Writing bytes to disk at {:?}", temp_archive);
        std::fs::write(&temp_archive, response.bytes()?)?;
        println!("Successfully written bytes");

        let stored_archive = std::fs::File::open(&temp_archive)?;

        let tar = flate2::read::GzDecoder::new(stored_archive);
        let mut archive = tar::Archive::new(tar);
        print!(
            "Real container path{:?}",
            container_path.join(image_name.to_owned())
        );
        archive.unpack(container_path.join(image_name.to_owned()))?;

        // std::fs::remove_file(&temp_archive)?;
    } else {
        return Err(format!("Server rejected the request: {}", response.status()).into());
    }

    Ok(())
}
pub fn save_image_metadata(
    image_name: &str,
    image_url: &str,
    filename: &PathBuf,
) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(filename)?;

    match std::fs::read_to_string(filename) {
        Ok(content) => {
            let content_array = content.split("\n");
            for content_line in content_array {
                let content_line_vec: Vec<&str> = content_line.split(",").collect();
                let stored_image = content_line_vec[0];

                if image_name == stored_image {
                    println!("Image with image_name: {} already exists", image_name);
                    return Ok(());
                }
            }
        }
        Err(e) => {
            println!("Failed to read data from image store: {}", e);
        }
    }

    writeln!(file, "{},{}", image_name, filename.display());

    Ok(())
}
