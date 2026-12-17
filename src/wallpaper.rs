use crate::Result;
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use serde_json::Value;
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    io::{Cursor, Read},
    path::{Path, PathBuf},
};

const CACHE: &str = r"data\wallpaper-cache-v1";
const CACHE_LIMIT: u64 = 128 * 1024 * 1024;
const SOFT_EDGE: u32 = 640;

#[derive(Clone, Copy)]
pub struct Viewport {
    width: u32,
    height: u32,
}

impl Viewport {
    pub fn from_value(value: &Value) -> Self {
        // Round up to reuse the same cache entry during small window resizes.
        let size = |key: &str, default: u64| value[key].as_u64().unwrap_or(default).clamp(128, 8192).div_ceil(128) as u32 * 128;
        Self { width: size("width", 1920), height: size("height", 1080) }
    }

    fn cover(self, width: u32, height: u32) -> (u32, u32) {
        let scale = (self.width as f64 / width as f64)
            .max(self.height as f64 / height as f64)
            .min(1.0);
        scaled(width, height, scale)
    }
}

fn scaled(width: u32, height: u32, scale: f64) -> (u32, u32) {
    ((width as f64 * scale).ceil().max(1.0) as u32, (height as f64 * scale).ceil().max(1.0) as u32)
}

fn data_url(mime: &str, bytes: &[u8]) -> String {
    let mut url = String::with_capacity(19 + mime.len() + bytes.len().div_ceil(3) * 4);
    url.push_str("data:image/");
    url.push_str(mime);
    url.push_str(";base64,");
    STANDARD.encode_string(bytes, &mut url);
    url
}

fn prune_cache(directory: &Path, keep: &Path) {
    let Ok(entries) = fs::read_dir(directory) else { return };
    let mut files: Vec<_> = entries.flatten().filter_map(|entry| {
        let path = entry.path();
        if !matches!(path.extension().and_then(|s| s.to_str()), Some("jpg" | "png")) {
            return None;
        }
        let metadata = entry.metadata().ok()?;
        metadata.is_file().then(|| (metadata.modified().ok(), metadata.len(), path))
    }).collect();
    let mut total: u64 = files.iter().map(|item| item.1).sum();
    files.sort_by_key(|item| item.0);
    for (_, size, path) in files {
        if total <= CACHE_LIMIT { break }
        if path != keep && fs::remove_file(path).is_ok() { total -= size; }
    }
}

pub struct Wallpaper {
    source: PathBuf,
    format: String,
    key: u64,
    decoded: Option<DynamicImage>,
    viewport: Viewport,
}

impl Wallpaper {
    pub fn open(source: PathBuf, viewport: Viewport) -> Result<Self> {
        let metadata = source.metadata()?;
        let mut key = DefaultHasher::new();
        source.canonicalize()?.hash(&mut key);
        metadata.len().hash(&mut key);
        metadata.modified()?.hash(&mut key);
        let format = source.extension().and_then(|x| x.to_str()).unwrap_or_default().to_ascii_lowercase();
        Ok(Self { source, format, key:key.finish(), decoded:None, viewport })
    }

    fn pixels(&mut self) -> Result<&DynamicImage> {
        if self.decoded.is_none() {
            let mut decoder = ImageReader::open(&self.source)?.with_guessed_format()?.into_decoder()?;
            let orientation = decoder.orientation()?;
            let mut image = DynamicImage::from_decoder(decoder)?;
            image.apply_orientation(orientation);
            self.decoded = Some(image);
        }
        Ok(self.decoded.as_ref().unwrap())
    }

    fn animated(&self) -> Result<bool> {
        if self.format == "gif" { return Ok(true) }
        if self.format != "webp" { return Ok(false) }
        let mut header = [0; 21];
        fs::File::open(&self.source)?.read_exact(&mut header)?;
        Ok(&header[12..16] == b"VP8X" && header[20] & 0x02 != 0)
    }

    fn cached(&mut self, variant: &str, png: bool, render: impl FnOnce(&mut Self) -> Result<DynamicImage>) -> Result<String> {
        let directory = Path::new(CACHE);
        let extension = if png { "png" } else { "jpg" };
        let path = directory.join(format!("{:016x}-{variant}.{extension}", self.key));
        let mime = if png { "png" } else { "jpeg" };
        match fs::read(&path) {
            Ok(bytes) => return Ok(data_url(mime, &bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let image = render(self)?;
        let mut bytes = Cursor::new(Vec::new());
        if png {
            image.write_to(&mut bytes, ImageFormat::Png)?;
        } else {
            JpegEncoder::new_with_quality(&mut bytes, 88).encode_image(&image.to_rgb8())?;
        }
        let bytes = bytes.into_inner();
        fs::create_dir_all(directory)?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let saved = fs::write(&tmp, &bytes).and_then(|()| fs::rename(&tmp, &path));
        if saved.is_err() { let _ = fs::remove_file(&tmp); }
        saved?;
        prune_cache(directory, &path);
        Ok(data_url(mime, &bytes))
    }

    pub fn sharp(&mut self) -> Result<String> {
        if self.animated()? {
            return Ok(data_url(&self.format, &fs::read(&self.source)?));
        }
        let viewport = self.viewport;
        let png = matches!(self.format.as_str(), "png" | "webp");
        self.cached(&format!("{}x{}",viewport.width,viewport.height), png, |source| {
            let image = source.pixels()?;
            let (width,height) = viewport.cover(image.width(),image.height());
            Ok(image.resize_exact(width,height,FilterType::Triangle))
        })
    }

    pub fn soft(&mut self, blur: u8) -> Result<Option<String>> {
        if blur == 0 { return Ok(None) }
        self.cached(&format!("soft-{blur}"), false, |source| {
            let image = source.pixels()?;
            let scale = (SOFT_EDGE as f64 / image.width().max(image.height()) as f64).min(1.0);
            let (width,height) = scaled(image.width(),image.height(),scale);
            let padding = u32::from(blur) * 3;
            let padded = image.resize_exact(width+2*padding,height+2*padding,FilterType::Triangle);
            Ok(padded.blur(f32::from(blur)).crop_imm(padding,padding,width,height))
        }).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_url_preserves_image_bytes_and_padding() {
        for size in 0..=10 {
            let bytes = &[0xfa; 10][..size];
            assert_eq!(data_url("jpeg", bytes), format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)));
        }
    }

    #[test]
    fn wallpaper_covers_viewport_without_upscaling() {
        let viewport = Viewport::from_value(&serde_json::json!({"width":1872,"height":1080}));
        assert_eq!(viewport.cover(3840,2186), (2024,1152));
        assert_eq!(viewport.cover(640,480), (640,480));
        let portrait = Viewport::from_value(&serde_json::json!({"width":768,"height":1152}));
        assert_eq!(portrait.cover(3840,2160), (2048,1152));
    }
}
