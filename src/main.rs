use std::path::PathBuf;

use anyhow::{Result, bail};
use keliraga::document::Document;

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    let source = args.next().map(PathBuf::from);
    let target = args.next().map(PathBuf::from);
    match (
        command.as_deref().and_then(|value| value.to_str()),
        source,
        target,
        args.next(),
    ) {
        (Some("import"), Some(source), Some(target), None) if source.is_file() => {
            let document = Document::open(source)?;
            document.save(&target, document.preferred_layer())?;
            println!("{}", target.display());
        }
        (Some("validate"), Some(package), None, None) if package.is_dir() => {
            let document = Document::open(package)?;
            let [width, height] = document.dimensions();
            println!("{width} × {height}, {} layer", document.layers().len());
        }
        _ => {
            bail!("Penggunaan: keliraga import <gambar.png> <dokumen.kir> | validate <dokumen.kir>")
        }
    }
    Ok(())
}
