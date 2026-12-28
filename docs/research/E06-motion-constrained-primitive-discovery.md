# E06 — Motion-Constrained Primitive Discovery

**Status usulan riset.** Belum ada hasil pengukuran E06. Rencana ini melanjutkan pertanyaan E05 tentang pemisahan identitas, gaya, dan geometri dari ilustrasi jadi.

## Pertanyaan utama

Apakah latihan dengan gerakan terkontrol membantu Keliraga menemukan primitive yang menghasilkan ilustrasi statis lebih baik dan layer yang lebih mudah diedit?

Dua representasi mata bisa menghasilkan gambar yang sama saat diam. Saat karakter melirik, iris harus bergerak di dalam bukaan mata, sedangkan bulu mata tetap di tempat. Saat berkedip, kelopak menutupi iris. Ketika poni bergeser, bagian wajah di belakangnya harus tetap utuh. Tiga intervensi ini menjadi uji pertama untuk membedakan representasi yang tampak sama pada pose awal.

## Ruang lingkup dan keluaran

Mulai dari satu ilustrasi kepala tampak depan. Pertahankan gambar asli sebagai acuan. Hasil pertama berupa komponen RGBA yang bisa diedit, komposisi ulang PNG, PSD berlayer, dan pratinjau rig melalui Iki. Setelah dekomposisi teruji, gunakan representasi yang sama untuk menghasilkan karakter langsung per komponen. Percakapan, suara, gameplay, dan siaran berada di luar E06.

[Model dokumen Rust](../../src/document.rs) membatasi dokumen dan manifest v1 pada satu layer serta menolak field asing. Simpan hasil eksperimen di direktori terpisah dari paket `.kir`. Jangan menambah field ke `document.json` v1. Putuskan versi format baru dan uji migrasi setelah struktur komponen stabil.

## Peran proyek referensi

| Proyek | Cara pakai | Yang perlu diperiksa |
| --- | --- | --- |
| [See-through](https://github.com/shitagaki-lab/see-through) | Baseline dekomposisi hingga 23 layer dan sumber label sementara | Urutan tumpuk, tepi transparan, isi bagian tertutup |
| [Still2Rig PSD](https://github.com/shinshin86/still2rig-psd) | Acuan penyusunan PSD dan pratinjau ekspresi | Posisi layer setelah ekspor dan buka ulang |
| [Iki](https://github.com/zeikar/iki/tree/main/examples/editor#layer-names) | Uji rig lokal dari PNG per bagian atau PSD sederhana | Nama bagian, orientasi kiri/kanan, clipping, pivot |
| [Mesh Avatar Studio](https://github.com/shinshin86/mesh-avatar-studio/blob/main/docs/agent-guide.md) | Pembanding deformasi pada ilustrasi sumber yang sama | Artefak per frame di sekitar mata, poni, dan leher |
| [Live2D Add Motion](https://github.com/shinshin86/live2d-add-motion-sample-web-ui) | Referensi lanjutan untuk kurva parameter gerak | Petakan parameter yang tersedia sebelum membandingkan gerak |

Catat commit, model, lisensi kode dan bobot, serta izin penggunaan gambar sebelum menjalankan pipeline. Prioritaskan pemrosesan lokal. Catat koreksi manual dan waktu pengerjaan agar perbandingan otomatis dan berbantuan bisa dipisahkan.

## Representasi bersama

Simpan satu graf komponen per karakter. Tiap komponen memiliki ID stabil, peran semantik, geometri lokal, tampilan, urutan gambar, induk transformasi, pivot, batas deformasi, dan referensi mask. Pisahkan relasi transformasi dari relasi penutupan. Iris mengikuti gerak kepala dan arah pandang, sementara bukaan kelopak membatasi bagian iris yang tampak.

- Simpan mask bagian terlihat dan mask bentuk lengkap secara terpisah. Tandai piksel hasil perkiraan dan tingkat keyakinannya.
- Pisahkan komponen bila ada manfaat gerak atau penyuntingan independen. Uji pemisahan iris dari putih mata sebelum memecah pupil dan pantulan.
- Ekspor PNG pada ukuran kanvas yang sama. Untuk Iki, mulai dengan `face`, `eye_L`, `eye_R`, dan `mouth`. Tambahkan `iris_*`, `lash_*`, dan `hair_front` untuk pengujian. Kiri dan kanan mengikuti karakter.
- Simpan graf asli di luar PSD agar penyederhanaan untuk setiap eksportir tidak menghilangkan relasi komponen.

## Tahapan kerja

| Tahap | Pekerjaan | Bukti yang disimpan |
| --- | --- | --- |
| E06.0 | Jalankan baseline pada gambar yang sama dan satu set layer manual sebagai kontrol | Versi, konfigurasi, waktu, RAM/VRAM puncak, kegagalan impor |
| E06.1–2 | Pisahkan bagian semantik dan lengkapi area tertutup | Mask terlihat, mask lengkap, urutan gambar, peta kesalahan |
| E06.3–4 | Bandingkan pemisahan kasar dan rinci, lalu cocokkan kurva, elips, atau mesh | Galat per bagian, jumlah parameter, ukuran representasi |
| E06.5 | Hasilkan layer dari geometri, identitas, dan gaya yang sama | PNG komposit, PSD, dan hasil edit satu bagian |
| E06.6–7 | Ekspor ke Iki dan uji kedipan, lirikan, bukaan mulut, gerak poni, serta rotasi kecil kepala | Frame netral, ekstrem, transisi, dan kembali netral |
| E06.8 | Bandingkan empat kondisi latihan di bawah | Tabel metrik, contoh gagal, dan keputusan lanjutan |

## Desain eksperimen

Bagi data berdasarkan identitas **sebelum** membuat variasi gerak. Semua turunan satu gambar tetap dalam split yang sama. Sediakan kelompok artist yang tidak muncul saat latihan untuk menguji generalisasi gaya. Sisihkan ilustrasi berlayer buatan manusia dan pose independen untuk pengujian. Tanpa acuan independen, laporkan sebatas konsistensi terhadap rig.

| Kondisi | Sinyal latihan | Perbandingan |
| --- | --- | --- |
| A | Rekonstruksi statis | Baseline |
| B | A + supervisi layer semantik | B terhadap A mengukur manfaat layer |
| C | B + constraint deformasi dan konsistensi identitas serta gaya lintas pose | C terhadap B mengukur manfaat gerak |
| D | C + penalti panjang deskripsi | D terhadap C menguji penyederhanaan primitive |

Samakan gambar sumber, resolusi, kapasitas model, jumlah langkah optimasi, dan daftar seed. Laporkan biaya pembuatan label secara terpisah. Untuk D, ukur panjang deskripsi dari byte geometri, tekstur, mask, dan parameter gerak menggunakan enkode serta presisi yang sama.

Gerak sintetis memberi pasangan dengan identitas dan gaya tetap. Pasangan ini belum cukup untuk memisahkan identitas dari gaya. Uji variasi desain dalam satu artist secara terpisah. Jika memakai kemiripan Jacobian gerak untuk mengelompokkan titik, hilangkan transformasi kepala bersama dan uji beberapa kontrol independen. Respons rig sintetis dapat mewariskan asumsi pembuat rig.

## Evaluasi dan keputusan

| Sasaran | Pengukuran |
| --- | --- |
| Ilustrasi statis | Galat warna pada komposit di latar terang dan gelap serta penilaian buta pada gambar uji |
| Pemisahan layer | IoU mask terlihat dan lengkap per bagian serta kesalahan batas pada sampel beranotasi |
| Area tersembunyi | Tutup bagian yang semula terlihat dengan poni sintetis, lalu nilai rekonstruksi hanya di area itu |
| Gerakan | Luas lubang tak diinginkan terhadap mask acuan, kebocoran iris, perubahan di luar area edit, galat setelah kembali netral |
| Efisiensi | Waktu inferensi, RAM/VRAM puncak, ukuran berkas, dan waktu koreksi manual |

Hitung selisih berpasangan per identitas dan interval kepercayaan 95% dengan bootstrap per identitas. Tetapkan toleransi penurunan kualitas statis dari data validasi sebelum membuka hasil uji.

**Keputusan utama bergantung pada C dibanding B.** Jika gerak membaik dan kualitas statis tetap dalam toleransi, gunakan C untuk keluaran berlayer. Klaim peningkatan ilustrasi statis hanya jika evaluasi statis independen juga membaik. Pilih D bila representasi lebih kecil dengan kualitas yang tetap memenuhi toleransi.

Jika artefak juga muncul pada layer manual, periksa pemetaan eksportir dan rig sebelum mengubah model. Jika hanya muncul pada layer prediksi, telusuri mask, urutan tumpuk, dan area tersembunyi. Kembangkan rig sendiri setelah keterbatasan rig yang ada dapat direproduksi pada kontrol manual.
