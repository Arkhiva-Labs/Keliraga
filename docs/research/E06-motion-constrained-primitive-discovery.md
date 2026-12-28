# E06 — Motion-Constrained Primitive Discovery

**Status usulan riset.** Belum ada hasil pengukuran E06. Rencana ini melanjutkan pertanyaan E05 tentang pemisahan identitas, gaya, dan geometri dari ilustrasi jadi.

## Pilih jalur

| Dokumen | Masukan | Keluaran yang ditargetkan |
| --- | --- | --- |
| [E06.1–5 · Pembuatan karakter dan layer](E06-character-generation.md) | Ilustrasi jadi atau identitas, gaya, dan pose | Graf komponen, PNG komposit, PNG per bagian, PSD berlayer |
| [E06.6–7 · Rigging dan pengujian gerak](E06-rigging.md) | Layer manual atau hasil Keliraga | Rig, parameter gerak, dan frame pengujian |

Untuk ilustrasi statis, cukup kerjakan jalur pertama. Untuk menguji rig secara mandiri, mulai dari layer manual. Keduanya bertemu di E06.8 saat kita menilai apakah latihan berbasis gerak meningkatkan kualitas gambar.

## E06.0 — Baseline bersama

| Tahap | Pekerjaan | Bukti yang disimpan |
| --- | --- | --- |
| E06.0 | Jalankan baseline pada gambar yang sama dan satu set layer manual sebagai kontrol | Versi, konfigurasi, waktu, RAM/VRAM puncak, kegagalan impor |

Catat commit, model, lisensi kode dan bobot, serta izin penggunaan gambar sebelum menjalankan pipeline. Prioritaskan pemrosesan lokal. Catat koreksi manual dan waktu pengerjaan agar perbandingan otomatis dan berbantuan bisa dipisahkan.

## Kesepakatan antarjalur

Jalur karakter menyediakan ID dan peran tiap bagian, kanvas bersama, urutan tumpuk, mask, serta PNG netral sebagai acuan. Jalur rigging memetakan ID tersebut ke kontrol gerak dan menyimpan perubahan pada rig secara terpisah. Percakapan, suara, gameplay, dan siaran berada di luar E06.

## Pertanyaan utama

Apakah latihan dengan gerakan terkontrol membantu Keliraga menemukan primitive yang menghasilkan ilustrasi statis lebih baik dan layer yang lebih mudah diedit?

Dua representasi mata bisa menghasilkan gambar yang sama saat diam. Saat karakter melirik, iris harus bergerak di dalam bukaan mata, sedangkan bulu mata tetap di tempat. Saat berkedip, kelopak menutupi iris. Ketika poni bergeser, bagian wajah di belakangnya harus tetap utuh. Tiga intervensi ini menjadi uji pertama untuk membedakan representasi yang tampak sama pada pose awal.

## E06.8 — Desain eksperimen gabungan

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
