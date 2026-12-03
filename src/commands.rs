use crate::global_configs;
use crate::isolate;
use std::path::{Path, PathBuf};

pub fn pull(image_name: &str, image_url: &str) -> bool {
    let resp = isolate::save_image_metadata(
        image_name,
        image_url,
        &global_configs::CONFIG_PATHS.image_store_path,
    );
    match resp {
        Ok(_) => println!("Saved success"),
        Err(e) => eprintln!("Failed to save image data in store: {}", e),
    }

    isolate::get_rootfs(
        image_url,
        &global_configs::CONFIG_PATHS.images_path,
        image_name,
    )
    .expect("Failed to download root fs");

    return true;
}
