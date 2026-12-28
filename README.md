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

## Rencana riset E06

Keliraga menargetkan dua hasil yang bisa dipakai secara terpisah. Ilustrator bisa berhenti setelah memperoleh karakter berlayer. Pengembang rig bisa mulai dari layer buatan tangan. Lima repositori di bawah menjadi referensi eksperimen. Integrasi dan fitur tambahan masih dalam tahap perencanaan.

### 1. Pembuatan karakter dan layer

| Repositori | Kemampuan yang jadi acuan | Yang akan kita buat di Keliraga |
| --- | --- | --- |
| [See-through](https://github.com/shitagaki-lab/see-through) | Memisahkan ilustrasi jadi, memperkirakan bagian tertutup, dan menyusun urutan layer | Ubah bagian gambar menjadi bentuk yang bisa diedit, seperti kurva kelopak dan elips iris. Simpan penanda area yang diperkirakan agar ilustrator tahu bagian mana yang perlu diperiksa. |
| [Still2Rig PSD](https://github.com/shinshin86/still2rig-psd) | Menyusun dan memeriksa PSD dari hasil pemisahan layer | Ekspor PSD dan PNG per bagian dari struktur karakter yang sama. Periksa ulang posisi, transparansi, dan urutan layer setelah PSD dibuka kembali. |

**Target Keliraga** adalah menghasilkan karakter langsung per layer dari identitas, gaya, dan pose. Untuk mengujinya, ganti poni pada potret frontal. Bagian wajah yang tersingkap harus utuh dan bentuk mata tetap sama.

[Lihat tahapan pembuatan karakter dan uji kualitas gambar](docs/research/E06-character-generation.md)

### 2. Rigging dan pengujian gerak

| Repositori | Kemampuan yang jadi acuan | Yang akan kita buat di Keliraga |
| --- | --- | --- |
| [Iki](https://github.com/zeikar/iki) | Membuat rig dari PNG per bagian atau PSD sederhana | Petakan ID komponen Keliraga ke nama bagian Iki. Simpan hubungan tiap bagian dengan kontrol geraknya agar kesalahan bisa dilacak ke layer asal. |
| [Mesh Avatar Studio](https://github.com/shinshin86/mesh-avatar-studio) | Mengatur dan meninjau deformasi mesh | Bandingkan gerak pada ilustrasi yang sama. Ukur celah di leher, iris yang keluar dari kelopak, dan perubahan di luar bagian yang digerakkan. |
| [Live2D Add Motion](https://github.com/shinshin86/live2d-add-motion-sample-web-ui) | Menulis kurva gerak untuk parameter yang sudah ada pada model Live2D | Susun rangkaian uji yang bisa diulang untuk kedipan, lirikan, dan rotasi kepala. Petakan kontrol sesuai kemampuan tiap rig sebelum membandingkan hasil. |

**Uji pertama** memakai satu set layer manual dan satu set hasil Keliraga dengan pengaturan rig yang sama. Jika keduanya bermasalah saat karakter melirik sambil berkedip, periksa pemetaan kontrol dan rig. Jika hanya hasil Keliraga yang bermasalah, periksa pemisahan layer dan mask mata.

[Lihat tahapan rigging dan diagnosis artefak](docs/research/E06-rigging.md)

### 3. Eksperimen gabungan Keliraga

Apakah latihan dengan gerakan terkontrol membuat model lebih baik dalam menggambar karakter diam? Bandingkan model yang belajar dari layer saja dengan model yang juga belajar dari gerak. Nilai kualitas ilustrasi statis dan kualitas gerakan secara terpisah pada karakter yang tidak digunakan saat latihan.

[Lihat desain eksperimen E06 dan kriteria keputusan](docs/research/E06-motion-constrained-primitive-discovery.md)

## Rencana riset E07

[Belajar membangun karakter dari gambar jadi](docs/research/E07-hierarchical-construction.md) menguji generasi dari siluet kasar hingga layer yang bisa diedit. Mulai dengan 100 ilustrasi yang diizinkan dan geometri sintetis, lalu tingkatkan skala menuju 10.000 gambar latih. Jika akses ke data temporal tersedia, bandingkan latihan memakai gambar akhir saja dengan latihan memakai tahap menggambar dari karya yang sama.
