//! All of the assets are assumed to live under the `assets` directory at the top level of the
//! project.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;

use macroquad::prelude as mq;
use pollster::FutureExt;

#[derive(Default)]
struct AssetCache {
    textures: HashMap<String, mq::Texture2D>,
}

thread_local! {
    static CACHE: RefCell<AssetCache> = RefCell::new(AssetCache::default());
}

/// Load all of the required textures into the cache.
///
/// # Panics
///
/// If any required texture fails to be loaded for any reason, this function panics.
pub fn load_all_textures() {
    for entry in fs::read_dir("assets").unwrap() {
        let path = entry.unwrap().path();
        let path_string = path.to_string_lossy();
        let name = path.file_stem().unwrap();
        let texture = mq::load_texture(&path_string).block_on().unwrap();

        eprintln!("[info] Loaded texture '{path_string}'");

        CACHE.with_borrow_mut(|cache| {
            cache
                .textures
                .insert(name.to_string_lossy().to_string(), texture)
        });
    }
}

/// Retrieve a texture from the cache.
///
/// # Panics
///
/// This function will panic if the requested texture has not yet been loaded into the cache. Since
/// all textures are loaded at the beginning of the application, there is no need to have an
/// interface any more complicated than this.
pub fn get_texture(name: &str) -> mq::Texture2D {
    // We are cloning the texture out of the map, but that is actually a cheap operation. Since the
    // texture was loaded using `macroquad::texture::load_texture`, the actual resource is managed
    // internally, and all we get is a cheap handle. This means that cloning is basically free.
    CACHE.with_borrow(|cache| cache.textures.get(name).unwrap().clone())
}
