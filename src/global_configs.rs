use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub struct DATA_DIR {
    pub data_path: PathBuf,
    pub new_root_path: PathBuf,
    pub images_path: PathBuf,
    pub image_store_path: PathBuf,
}

pub static CONFIG_PATHS: LazyLock<DATA_DIR> = LazyLock::new(|| DATA_DIR {
    data_path: PathBuf::from("/var/lib/jail_crab"),
    new_root_path: PathBuf::from("/var/lib/jail_crab/roots/"),
    images_path: PathBuf::from("/var/lib/jail_crab/images"),
    image_store_path: PathBuf::from("/var/lib/jail_crab/images/imagestore.txt"),
});
