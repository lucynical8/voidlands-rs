use bevy::prelude::*;

use image::{GenericImage, RgbaImage};

use crate::block::BlockTexture;

pub fn create_atlas() -> Image {
    let atlas_size = BlockTexture::atlas_size() as u32;
    let resolution = atlas_size * 16;

    let mut atlas = RgbaImage::new(resolution, resolution);

    for texture in BlockTexture::ALL {
        let index = texture.index() as u32;

        let x = (index % atlas_size) * 16;
        let y = (index / atlas_size) * 16;

        let path = format!("assets/{}", texture.path());

        let image = image::open(&path)
            .expect("failed to load block texture")
            .to_rgba8();

        assert_eq!(image.dimensions(), (16, 16));

        atlas.copy_from(&image, x, y).unwrap();
    }

    Image::from_dynamic(atlas.into(), true, default())
}
