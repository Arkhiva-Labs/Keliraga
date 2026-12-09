# Keliraga

Keliraga Desktop adalah editor ilustrasi Rust. Fondasi dokumen saat ini membuka PNG dan WebP sebagai satu layer gambar sumber. Pengguna dapat memilih layer, menyimpan dokumen, dan membukanya kembali.

## Menjalankan

```powershell
cargo run --locked --features desktop --bin keliraga-desktop
cargo run --locked -- import gambar.png Dokumen.kir
cargo run --locked -- validate Dokumen.kir
```

## Arsitektur

`src/bin/keliraga-desktop.rs` dan `src/bin/desktop/view.rs` menangani beranda, kanvas, dan interaksi pengguna. `src/document.rs` menangani layer, pratinjau, dan penyimpanan tanpa dependensi GUI. CLI menggunakan modul dokumen yang sama.

Dokumen v1 berupa folder `.kir` berisi `document.json` dan gambar asli di `source/`. Manifest menyimpan dimensi, checksum, ID layer, dan pilihan layer. Format ini dimulai dari baseline dokumen baru. Paket eksperimen Roadmap 01 menggunakan skema yang berbeda.

```powershell
cargo test --locked --features desktop
```
