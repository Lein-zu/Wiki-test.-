use std::{
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Read, Seek},
    path::{Path, PathBuf},
};

use png::{BitDepth, ColorType, Compression, Decoder, Encoder, Limits, Transformations};

use super::{Raster, TILE};
use crate::store::error;

pub(crate) const MAX_TILE_BYTES: usize = 300 * 1024;
pub(crate) const MAX_SOURCE_BYTES: u64 = 1536 * 1024 * 1024;

fn decoder<R: BufRead + Seek>(source: R, limits: usize) -> Decoder<R> {
    let mut decoder = Decoder::new_with_limits(source, Limits { bytes: limits });
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder
}

pub(crate) fn import(source: impl Read + Seek, root: &Path) -> Result<Raster, String> {
    let mut decoder = decoder(BufReader::new(source), 32 * 1024 * 1024);
    decoder.set_transformations(Transformations::normalize_to_color8());
    let header = decoder.read_header_info().map_err(error)?;
    let raster = Raster {
        width: header.width,
        height: header.height,
    };
    if !raster.valid() || header.interlaced {
        return Err(
            "Use a non-interlaced PNG up to 32,768 pixels per side and 268,435,456 pixels total."
                .into(),
        );
    }
    let mut reader = decoder.read_info().map_err(error)?;
    if reader.info().animation_control.is_some() {
        return Err("Choose a static PNG.".into());
    }
    let (color, _) = reader.output_color_type();
    let mut pyramid = Pyramid::new(root, raster)?;
    let mut row = Vec::with_capacity(raster.width as usize * 4);
    for _ in 0..raster.height {
        let source = reader
            .next_row()
            .map_err(error)?
            .ok_or("PNG ended mid-image.")?;
        row.clear();
        match color {
            ColorType::Grayscale => {
                for &g in source.data() {
                    row.extend([g, g, g, 255]);
                }
            }
            ColorType::GrayscaleAlpha => {
                for pixel in source.data().as_chunks::<2>().0 {
                    row.extend([pixel[0], pixel[0], pixel[0], pixel[1]]);
                }
            }
            ColorType::Rgb => {
                for pixel in source.data().as_chunks::<3>().0 {
                    row.extend([pixel[0], pixel[1], pixel[2], 255]);
                }
            }
            ColorType::Rgba => row.extend_from_slice(source.data()),
            ColorType::Indexed => return Err("Could not expand the PNG palette.".into()),
        }
        if row.len() != raster.width as usize * 4 {
            return Err("Unexpected PNG row width.".into());
        }
        pyramid.push(&row)?;
    }
    if reader.next_row().map_err(error)?.is_some() {
        return Err("PNG contained extra rows.".into());
    }
    reader.finish().map_err(error)?;
    Ok(raster)
}

pub(crate) fn validate_tile(bytes: &[u8], width: u32, height: u32) -> Result<(), String> {
    if bytes.len() > MAX_TILE_BYTES {
        return Err("Oversized atlas tile.".into());
    }
    let mut decoder = decoder(std::io::Cursor::new(bytes), 1024 * 1024);
    let info = decoder.read_header_info().map_err(error)?;
    if (info.width, info.height) != (width, height)
        || info.interlaced
        || info.color_type != ColorType::Rgba
        || info.bit_depth != BitDepth::Eight
    {
        return Err("Unexpected atlas tile dimensions or PNG encoding.".into());
    }
    let mut reader = decoder.read_info().map_err(error)?;
    if reader.info().animation_control.is_some() {
        return Err("Animated atlas tile.".into());
    }
    let mut pixels = vec![0; width as usize * height as usize * 4];
    reader.next_frame(&mut pixels).map_err(error)?;
    reader.finish().map_err(error)
}

struct Pyramid {
    dir: PathBuf,
    size: Raster,
    seen: u32,
    stripe: Vec<Vec<u8>>,
    pair: Vec<u8>,
    child: Option<Box<Pyramid>>,
}

impl Pyramid {
    fn new(root: &Path, size: Raster) -> Result<Self, String> {
        Self::level(root, size, 0, size.last_level())
    }

    fn level(root: &Path, size: Raster, level: u32, last: u32) -> Result<Self, String> {
        let dir = root.join(level.to_string());
        fs::create_dir(&dir).map_err(error)?;
        let dimensions = size.level(level);
        let stripe = (0..dimensions.width.div_ceil(TILE))
            .map(|x| {
                let width = (dimensions.width - x * TILE).min(TILE);
                Vec::with_capacity((width * dimensions.height.min(TILE) * 4) as usize)
            })
            .collect();
        let child = if level < last {
            Some(Box::new(Self::level(root, size, level + 1, last)?))
        } else {
            None
        };
        Ok(Self {
            dir,
            size: dimensions,
            seen: 0,
            stripe,
            pair: Vec::new(),
            child,
        })
    }

    fn push(&mut self, row: &[u8]) -> Result<(), String> {
        for (target, bytes) in self.stripe.iter_mut().zip(row.chunks(TILE as usize * 4)) {
            target.extend_from_slice(bytes);
        }
        self.seen += 1;
        if self.seen.is_multiple_of(TILE) || self.seen == self.size.height {
            let y = (self.seen - 1) / TILE;
            let height = self.seen - y * TILE;
            for (x, tile) in self.stripe.iter_mut().enumerate() {
                let path = self.dir.join(format!("{x}-{y}.png"));
                let file = File::create_new(path).map_err(error)?;
                let mut encoder = Encoder::new(
                    BufWriter::new(&file),
                    (self.size.width - x as u32 * TILE).min(TILE),
                    height,
                );
                encoder.set_color(ColorType::Rgba);
                encoder.set_depth(BitDepth::Eight);
                encoder.set_compression(Compression::Fast);
                let mut writer = encoder.write_header().map_err(error)?;
                writer.write_image_data(tile).map_err(error)?;
                writer.finish().map_err(error)?;
                file.sync_all().map_err(error)?;
                tile.clear();
            }
        }
        if let Some(child) = &mut self.child {
            if self.seen % 2 == 1 && self.seen < self.size.height {
                self.pair.extend_from_slice(row);
            } else {
                let partner = if self.pair.is_empty() {
                    row
                } else {
                    &self.pair
                };
                let smaller = downsample(row, partner);
                self.pair.clear();
                child.push(&smaller)?;
            }
        }
        Ok(())
    }
}

fn downsample(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut row = Vec::with_capacity(a.len().div_ceil(8) * 4);
    for (left, right) in a.chunks(8).zip(b.chunks(8)) {
        let mut sum = [0_u32; 4];
        for p in left
            .as_chunks::<4>()
            .0
            .iter()
            .chain(right.as_chunks::<4>().0)
        {
            let alpha = u32::from(p[3]);
            for channel in 0..3 {
                sum[channel] += u32::from(p[channel]) * alpha;
            }
            sum[3] += alpha;
        }
        let alpha = sum[3];
        row.extend(
            sum[..3]
                .iter()
                .map(|c| ((c + alpha / 2) / alpha.max(1)) as u8),
        );
        let total = left.len() as u32 / 2;
        row.push(((alpha + total / 2) / total) as u8);
    }
    row
}
