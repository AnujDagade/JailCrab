use crate::isolate;
use std::path::{Path, PathBuf};

pub fn pull(image_name: &str, image_url: &str, filename: &PathBuf) -> bool {
    let data_path = Path::new("/var/lib/jail_crab");
    let new_root = data_path.join("roots");
    let image_dir: &Path;

    let resp = isolate::save_image_metadata(image_name, image_url, &filename);
    match resp {
        Ok(_) => println!("Saved success"),
        Err(e) => eprintln!("Failed to save image data in store: {}", e),
    }
    if let Some(parent) = filename.parent() {
        image_dir = parent;
        isolate::get_rootfs(image_url, image_dir, image_name).expect("Failed to download root fs");
    }
    return true;
}

pub fn run(image_name: &str, container_name: &str, filename: &PathBuf) {
    if let Some(parent) = filename.parent() {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("containers.txt");
    }
}
