# E06.1–5 — Pembuatan karakter dan layer

[Indeks E06](E06-motion-constrained-primitive-discovery.md) · [Tahap rigging](E06-rigging.md)

**Usulan riset.** Target tahap ini adalah karakter yang bisa diedit dan diekspor sebagai PNG serta PSD tanpa perlu menjalankan rigging.

## Dua jalur pembuatan karakter

1. **Dekomposisi ilustrasi jadi.** Mulai dari potret frontal. Pisahkan wajah, rambut, mata, dan mulut. Perkirakan bentuk lengkap bagian yang tertutup. Cocokkan primitive geometris dengan tiap bagian dan bandingkan komposisi ulang dengan sumber.
2. **Generasi langsung per layer.** Gunakan identitas, gaya, dan pose untuk membentuk geometri komponen sebelum dirender. Hasilkan warna, garis, dan bayangan setiap bagian lalu susun berdasarkan urutan gambar. Uji dengan mengganti poni sambil mempertahankan bentuk mata dan wajah.

Kedua jalur menghasilkan graf komponen yang sama. Jalur pertama menyediakan contoh konstruksi untuk jalur kedua. Keberhasilan merekonstruksi satu gambar belum membuktikan kemampuan menghasilkan karakter baru.

## Referensi

| Proyek | Cara pakai | Yang perlu diperiksa |
| --- | --- | --- |
| [See-through](https://github.com/shitagaki-lab/see-through) | Baseline dekomposisi hingga 23 layer dan sumber label sementara | Urutan tumpuk, tepi transparan, isi bagian tertutup |
| [Still2Rig PSD](https://github.com/shinshin86/still2rig-psd) | Acuan penyusunan PSD dan pratinjau ekspresi | Posisi layer setelah ekspor dan buka ulang |

## Struktur dan ekspor

Simpan ID stabil, peran semantik, geometri lokal, tampilan, urutan gambar, dan referensi mask tiap komponen. Pertahankan bentuk mata lengkap di balik poni. Pisahkan mask bukaan kelopak dari bentuk iris.

- Simpan mask bagian terlihat dan mask bentuk lengkap secara terpisah. Tandai piksel hasil perkiraan dan tingkat keyakinannya.
- Pisahkan komponen bila ada manfaat gerak atau penyuntingan independen. Uji pemisahan iris dari putih mata sebelum memecah pupil dan pantulan.
- Simpan graf asli di luar PSD agar penyederhanaan untuk setiap eksportir tidak menghilangkan relasi komponen.
- Ekspor PNG per bagian dengan ukuran dan titik asal kanvas yang sama. Buka ulang PSD dan periksa urutan, posisi, transparansi, dan hasil komposit.

[Model dokumen Rust](../../src/document.rs) membatasi dokumen dan manifest v1 pada satu layer serta menolak field asing. Simpan hasil eksperimen di direktori terpisah dari paket `.kir`. Jangan menambah field ke `document.json` v1. Putuskan versi format baru dan uji migrasi setelah struktur komponen stabil.

## Tahapan kerja

| Tahap | Pekerjaan | Bukti yang disimpan |
| --- | --- | --- |
| E06.0 | Jalankan baseline pada gambar yang sama dan satu set layer manual sebagai kontrol | Versi, konfigurasi, waktu, RAM/VRAM puncak, kegagalan impor |
| E06.1–2 | Pisahkan bagian semantik dan lengkapi area tertutup | Mask terlihat, mask lengkap, urutan gambar, peta kesalahan |
| E06.3–4 | Bandingkan pemisahan kasar dan rinci, lalu cocokkan kurva, elips, atau mesh | Galat per bagian, jumlah parameter, ukuran representasi |
| E06.5 | Hasilkan layer dari geometri, identitas, dan gaya yang sama | PNG komposit, PSD, dan hasil edit satu bagian |

## Uji kualitas tanpa rig

| Sasaran | Pengukuran |
| --- | --- |
| Ilustrasi statis | Galat warna pada komposit di latar terang dan gelap serta penilaian buta pada gambar uji |
| Pemisahan layer | IoU mask terlihat dan lengkap per bagian serta kesalahan batas pada sampel beranotasi |
| Area tersembunyi | Tutup bagian yang semula terlihat dengan poni sintetis, lalu nilai rekonstruksi hanya di area itu |
| Efisiensi | Waktu inferensi, RAM/VRAM puncak, ukuran berkas, dan waktu koreksi manual |

Untuk menguji penyuntingan, sembunyikan poni lalu geser iris secara manual. Periksa apakah wajah tetap utuh, iris terpotong tepat di kelopak, dan bagian lain tetap sama. Serahkan layer beserta graf dan PNG acuan ke tahap rigging.
