use std::{io::Cursor, path::Path};

use anyhow::{Context, Result, bail, ensure};
use image::{DynamicImage, ImageDecoder, ImageFormat, RgbaImage};
use moxcms::{ColorProfile, Layout, TransformOptions};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum SourceFormat {
    Png,
    Webp,
}

impl SourceFormat {
    pub(super) fn filename(self) -> &'static str {
        match self {
            Self::Png => "original.png",
            Self::Webp => "original.webp",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceMetadata {
    pub sha256: String,
    pub format: SourceFormat,
    pub size_wh: [u32; 2],
}

pub(super) struct Source {
    bytes: Vec<u8>,
    metadata: SourceMetadata,
    srgb: RgbaImage,
}

impl Source {
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
        Self::from_bytes(bytes).with_context(|| format!("source {}", path.display()))
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        let detected = image::guess_format(&bytes).context("identify source encoding")?;
        let format = match detected {
            ImageFormat::Png => SourceFormat::Png,
            ImageFormat::WebP => SourceFormat::Webp,
            _ => bail!("source format {detected:?} is unsupported; expected PNG or WebP"),
        };
        // A document currently contains one still image.
        let cursor = Cursor::new(&bytes);
        let mut use_srgb_without_icc = true;
        let mut decoder: Box<dyn ImageDecoder + '_> = match format {
            SourceFormat::Png => {
                let png = image::codecs::png::PngDecoder::new(cursor).context("open source PNG")?;
                ensure!(!png.is_apng()?, "animated PNG is unsupported");
                use_srgb_without_icc = png
                    .gamma_value()?
                    .is_none_or(|gamma| (gamma - 0.45455).abs() <= 1e-5);
                Box::new(png)
            }
            SourceFormat::Webp => {
                let webp =
                    image::codecs::webp::WebPDecoder::new(cursor).context("open source WebP")?;
                ensure!(!webp.has_animation(), "animated WebP is unsupported");
                Box::new(webp)
            }
        };
        decoder
            .set_limits(image::Limits::default())
            .context("check source decoder limits")?;
        let icc = decoder.icc_profile().context("read source ICC profile")?;
        ensure!(
            use_srgb_without_icc || icc.is_some(),
            "PNG declares non-sRGB gamma without an ICC profile"
        );
        let color = decoder.color_type();
        ensure!(
            matches!(color, image::ColorType::Rgb8 | image::ColorType::Rgba8),
            "unsupported decoded source type {color:?}; expected RGB8 or RGBA8"
        );
        let decoded = DynamicImage::from_decoder(decoder).context("decode source pixels")?;
        let mut srgb = decoded.to_rgba8();
        if let Some(profile) = &icc {
            let profile =
                ColorProfile::new_from_slice(profile).context("parse source ICC profile")?;
            let target = ColorProfile::new_srgb();
            let transform = profile
                .create_transform_8bit(
                    Layout::Rgba,
                    &target,
                    Layout::Rgba,
                    TransformOptions::default(),
                )
                .context("create ICC-to-sRGB transform")?;
            let original = srgb.clone();
            transform
                .transform(original.as_raw(), srgb.as_mut())
                .context("convert source ICC to sRGB")?;
            // Opacity is independent of the color profile.
            for (pixel, raw) in srgb.pixels_mut().zip(original.pixels()) {
                pixel[3] = raw[3];
            }
        }
        let metadata = SourceMetadata {
            sha256: sha256(&bytes),
            format,
            size_wh: [decoded.width(), decoded.height()],
        };
        Ok(Self {
            bytes,
            metadata,
            srgb,
        })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn metadata(&self) -> &SourceMetadata {
        &self.metadata
    }
    pub fn working_srgb(&self) -> &RgbaImage {
        &self.srgb
    }
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
