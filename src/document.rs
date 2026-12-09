//! Document model and persistence shared by the desktop and CLI.

mod source;

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use image::{Rgba, RgbaImage, imageops::FilterType};
use serde::{Deserialize, Serialize};

use source::{Source, SourceFormat, SourceMetadata};

const FORMAT: &str = "keliraga-document";
const VERSION: u32 = 1;
const SOURCE_LAYER: &str = "source-image";

pub struct Document {
    source: Source,
    layer: [LayerInfo; 1],
    opened_from: PathBuf,
    package: bool,
    selected_layer: Option<usize>,
}

pub struct LayerInfo {
    pub id: &'static str,
    pub dimensions: [u32; 2],
    pub visible_pixels: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Preview {
    Composite,
    Source,
    Layer,
    Coverage,
    Difference,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: String,
    version: u32,
    source: SourceMetadata,
    layers: [String; 1],
    selected_layer_id: Option<String>,
}

impl Document {
    pub fn open(path: PathBuf) -> Result<Self> {
        let package = path.is_dir();
        let (source, selected_layer) = if package {
            let root = path.canonicalize()?;
            let manifest_path = package_file(&root, Path::new("document.json"))?;
            let manifest: Manifest = serde_json::from_slice(
                &fs::read(&manifest_path)
                    .with_context(|| format!("baca {}", manifest_path.display()))?,
            )
            .context("baca manifest dokumen")?;
            ensure!(
                manifest.format == FORMAT && manifest.version == VERSION,
                "format atau versi dokumen tidak didukung"
            );
            ensure!(
                manifest.layers[0] == SOURCE_LAYER,
                "layer dokumen tidak valid"
            );
            let selected_layer = match manifest.selected_layer_id.as_deref() {
                Some(SOURCE_LAYER) => Some(0),
                None => None,
                Some(id) => anyhow::bail!("layer terpilih tidak ditemukan: {id}"),
            };
            let original = Path::new("source").join(manifest.source.format.filename());
            let source = Source::load(&package_file(&root, &original)?)?;
            ensure!(
                *source.metadata() == manifest.source,
                "metadata atau checksum gambar sumber tidak cocok"
            );
            (source, selected_layer)
        } else {
            (Source::load(&path)?, Some(0))
        };
        let layer = [LayerInfo {
            id: SOURCE_LAYER,
            dimensions: source.metadata().size_wh,
            visible_pixels: source.working_srgb().pixels().filter(|p| p[3] > 0).count(),
        }];
        Ok(Self {
            source,
            layer,
            opened_from: path,
            package,
            selected_layer,
        })
    }

    pub fn opened_from(&self) -> &Path {
        &self.opened_from
    }

    pub fn dimensions(&self) -> [u32; 2] {
        self.source.metadata().size_wh
    }

    pub fn format_label(&self) -> &'static str {
        if self.package {
            return "Dokumen Keliraga v1";
        }
        match self.source.metadata().format {
            SourceFormat::Png => "PNG",
            SourceFormat::Webp => "WebP",
        }
    }

    pub fn layers(&self) -> &[LayerInfo] {
        &self.layer
    }

    pub fn preferred_layer(&self) -> Option<usize> {
        self.selected_layer
    }

    pub fn layer_raster(&self, index: usize) -> Option<&RgbaImage> {
        self.layer.get(index).map(|_| self.source.working_srgb())
    }

    pub fn save(&self, path: &Path, selected_layer: Option<usize>) -> Result<()> {
        let selected_layer_id = selected_layer
            .map(|index| {
                self.layer
                    .get(index)
                    .context("layer terpilih tidak ditemukan")
            })
            .transpose()?
            .map(|layer| layer.id.to_owned());
        let parent = path.parent().context("folder tujuan tidak valid")?;
        let parent = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        let staging = tempfile::tempdir_in(parent)?;
        let package = staging.path().join("document");
        let source_dir = package.join("source");
        fs::create_dir_all(&source_dir)?;
        fs::write(
            source_dir.join(self.source.metadata().format.filename()),
            self.source.bytes(),
        )?;
        let manifest = Manifest {
            format: FORMAT.into(),
            version: VERSION,
            source: self.source.metadata().clone(),
            layers: [self.layer[0].id.into()],
            selected_layer_id,
        };
        fs::write(
            package.join("document.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;
        match path.symlink_metadata() {
            Ok(_) => anyhow::bail!("tujuan sudah ada: {}", path.display()),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error).with_context(|| format!("periksa {}", path.display())),
        }
        fs::rename(package, path).with_context(|| format!("simpan {}", path.display()))?;
        Ok(())
    }

    pub fn export_composite(&self, path: &Path) -> Result<()> {
        self.source
            .working_srgb()
            .save_with_format(path, image::ImageFormat::Png)?;
        Ok(())
    }

    pub fn preview(&self, mode: Preview, selected_layer: Option<usize>, limit: u32) -> RgbaImage {
        let [width, height] = self.dimensions();
        let limit = limit.max(1);
        let longest = width.max(height);
        let (width, height) = if longest > limit {
            let scale = f64::from(limit) / f64::from(longest);
            (
                (f64::from(width) * scale).round().max(1.0) as u32,
                (f64::from(height) * scale).round().max(1.0) as u32,
            )
        } else {
            (width, height)
        };
        let raster = match mode {
            Preview::Composite | Preview::Source => self.source.working_srgb(),
            Preview::Layer => match selected_layer.and_then(|index| self.layer_raster(index)) {
                Some(raster) => raster,
                None => return RgbaImage::new(width, height),
            },
            Preview::Coverage => return RgbaImage::from_pixel(width, height, Rgba([255; 4])),
            Preview::Difference => {
                return RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 255]));
            }
        };
        if raster.dimensions() == (width, height) {
            raster.clone()
        } else {
            image::imageops::resize(raster, width, height, FilterType::Triangle)
        }
    }
}

fn package_file(root: &Path, relative: &Path) -> Result<PathBuf> {
    let candidate = root.join(relative);
    let file = candidate
        .canonicalize()
        .with_context(|| format!("buka {}", candidate.display()))?;
    ensure!(
        file.starts_with(root) && file.is_file(),
        "file paket tidak valid: {}",
        relative.display()
    );
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_document_is_preserved_and_modified_source_is_rejected() -> Result<()> {
        let root = tempfile::tempdir()?;
        let png = root.path().join("input.png");
        RgbaImage::from_pixel(2, 1, Rgba([10, 20, 30, 40])).save(&png)?;
        let document = Document::open(png)?;
        let package = root.path().join("saved.kir");
        document.save(&package, None)?;
        assert!(document.save(&package, Some(0)).is_err());
        assert_eq!(Document::open(package.clone())?.preferred_layer(), None);

        RgbaImage::from_pixel(2, 1, Rgba([30, 20, 10, 40]))
            .save(package.join("source/original.png"))?;
        assert!(Document::open(package).is_err());
        Ok(())
    }
}
