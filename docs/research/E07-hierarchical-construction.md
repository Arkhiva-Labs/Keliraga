# E07 — Belajar membangun karakter dari gambar jadi

**Status usulan riset.** Data belum diunduh dan akses ke data temporal belum dikonfirmasi. Eksperimen awal dapat berjalan dengan ilustrasi statis yang diizinkan dan data sintetis buatan sendiri.

## Pertanyaan dan target

Bisakah Keliraga belajar membentuk siluet, membaginya menjadi komponen, lalu menambahkan detail sampai setiap bagian bisa diedit? Apakah contoh proses menggambar manusia memperbaiki hasil dibanding latihan dari gambar jadi saja?

Mulai dari potret frontal. Hasil yang dituju berupa graf komponen, PNG komposit, dan layer RGBA yang mengikuti [kesepakatan E06](E06-motion-constrained-primitive-discovery.md). Pengujian gerak dapat memakai [jalur rigging E06](E06-rigging.md). Generasi awal menggunakan sampel latent atau referensi visual. Kontrol melalui teks memerlukan pasangan teks dan gambar atau sumber penyelarasan lain.

## Data dan anggaran penyimpanan

| Sumber | Skala yang dilaporkan | Bagian yang diusulkan | Fungsi |
| --- | --- | --- | --- |
| [Anime Segmentation](https://huggingface.co/datasets/skytnt/anime-segmentation) | 11.802 PNG karakter transparan | [Enam arsip fg-00.zip sampai fg-05.zip](https://huggingface.co/datasets/skytnt/anime-segmentation/tree/main/data), sekitar 8,74 GB | Alpha sebagai acuan siluet. Batas rambut, mata, dan pakaian di dalam siluet masih harus dipelajari. |
| [Layered Temporal Dataset for Anime Drawings](https://layered-anime.github.io/) | 20.000 sampel ilustrasi, sekitar 1,6 TB mentah | Minta contoh kecil dahulu, lalu usulkan 500 ilustrasi jika tersedia | Pelajari urutan perubahan bentuk dan komposisi layer dari beberapa tahap karya yang sama. |
| Renderer prosedural Keliraga | Dibuat sesuai kebutuhan | Simpan seed, versi renderer, dan parameter | Sediakan bentuk lengkap, mask per bagian, urutan tumpuk, dan oklusi yang diketahui. |

Rata-rata kasar data temporal adalah 80 MB per ilustrasi. Dengan asumsi sampel representatif, 100 ilustrasi memerlukan sekitar 8 GB dan 500 sekitar 40 GB. Jumlah PSD per ilustrasi dan ukuran unduhan terkompresi belum diketahui. **48,74 GB** menjumlahkan arsip statis dan perkiraan data temporal mentah. Sediakan ruang tambahan untuk ekstraksi, cache, checkpoint, dan file sementara. Ukur pemakaian aktual pada 100 sampel sebelum memperbesar korpus.

### Akses dan asal data

1. Periksa asal dan izin tiap sumber. Kartu Anime Segmentation mencantumkan CC0 serta menyebut Danbooru sebagai sumber gambar karakter. Catat dasar izin karya sumber untuk pelatihan, publikasi contoh, dan distribusi ulang secara terpisah. Pisahkan aset yang statusnya belum jelas.
2. Halaman proyek temporal menjelaskan pemutaran ulang stroke menjadi PSD. [Repositori publik proyek](https://github.com/Layered-Anime) belum memberikan tautan unduhan lengkap yang terverifikasi. Gunakan kontak di halaman proyek untuk menanyakan akses penelitian, sampel 10–20 karya, ketentuan penggunaan, ukuran arsip, dan ketersediaan metadata stroke beserta renderer. Bandingkan biaya menyimpan stroke dengan biaya merender ulang sebelum memilih format.
3. Jika akses temporal tidak tersedia, lanjutkan jalur statis dan sintetis. Siapkan contoh temporal sendiri dengan merekam tahapan gambar sukarela dari ilustrator yang memberi izin. Bedakan riwayat aktual, simulasi renderer, dan riwayat hasil optimasi.
4. Simpan data di luar Git. Dalam manifest lokal, catat ID karya, sumber, status izin, checksum, grup duplikat, karakter dan artist bila diketahui, split, dimensi, serta ID urutan waktu. Pertahankan hubungan setiap frame dengan karya asal.

### Kurasi dan pembagian

Mulai dengan 100 gambar yang lolos pemeriksaan, naik ke 1.000, lalu targetkan 10.000 gambar latih jika cukup banyak yang layak. Periksa transparansi, resolusi, karakter terpotong, dan duplikasi visual. Pisahkan grup karya dan identitas sebelum membuat crop, augmentasi, atau frame. Periksa juga kemiripan lintas sumber.

Jika seluruh 11.802 ilustrasi statis layak dan pengelompokan memungkinkan, gunakan 10.000 latih, 900 validasi, dan 902 uji. Jika berkurang, pertahankan proporsi mendekati 85/7,5/7,5 persen tanpa memecah grup. Untuk 500 karya temporal, targetkan 400/50/50. Hitung karya unik dan frame secara terpisah. Simpan kelompok artist yang tidak muncul saat latihan bila metadata memungkinkan.

## Metode dari kasar ke detail

Adaptasi ide konstruksi bertingkat dari [SKY-001](https://www.skyfall.ai/sky-001) untuk ilustrasi 2D. Langkah berikut adalah hipotesis Keliraga.

| Tahap | Eksperimen | Bukti yang disimpan |
| --- | --- | --- |
| E07.0 | Bentuk piramida Gaussian dan selisih antarskala saat batch dibuat | Baseline rekonstruksi multiskala |
| E07.1 | Cocokkan primitive dengan batas 4, 16, 64, lalu 256 per gambar | Kurva galat terhadap biaya representasi |
| E07.2 | Teruskan bentuk kasar ke tahap detail dan pertahankan ID induk | Riwayat konstruksi perkiraan dan galat komposisi anak terhadap induk |
| E07.3 | Bandingkan memperbaiki bentuk, membagi komponen, dan berhenti pada wilayah yang sama | Perubahan galat, waktu, dan jumlah anak per tindakan |
| E07.4 | Cari pola komponen yang berulang lintas karakter | Konsistensi bagian pada identitas baru |
| E07.5 | Tutupi area yang semula terlihat, lalu prediksi ulang | Galat hanya pada area yang sengaja ditutup |
| E07.6 | Latih satu model dengan bobot bersama untuk memilih tindakan dan parameter anak | Akurasi keputusan serta hasil saat dijalankan tanpa gambar target |
| E07.7 | Pelajari distribusi konstruksi kasar dan detail bersyarat | Sampel karakter baru, keragaman, dan tetangga terdekat dalam data latih |
| E07.8 | Render komponen secara terpisah, susun ulang, dan uji edit lokal | PNG, layer RGBA, graf, dan hasil uji E06 |

Saat latihan, nilai tindakan dari penurunan galat dikurangi biaya tambahan parameter dan waktu. Saat generasi dari nol, model hanya menerima konteks global, induk, tetangga, dan kedalaman. Batasi kedalaman serta jumlah total node dan node aktif. Simpan parameter hasil fitting yang mahal dan buat ulang raster sementara sesuai kebutuhan.

Piramida resolusi menyediakan target visual kasar. Riwayat hasil fitting hanya salah satu konstruksi yang mungkin. Untuk PSD temporal, periksa urutan waktu, perubahan kanvas, pembalikan, perataan posisi, dan mode blending. Satu layer artist bisa memuat beberapa bagian anatomi. Gunakan anotasi acuan terpisah untuk menilai pemisahan bagian.

## Perbandingan dan keputusan

| Kondisi | Data latihan | Pertanyaan |
| --- | --- | --- |
| A | Ilustrasi statis | Seberapa jauh model belajar dari gambar jadi? |
| B | A + geometri sintetis | Apakah bentuk dan mask yang diketahui memperbaiki pemisahan? |
| C | B + gambar akhir dari subset temporal latih | Apa dampak penambahan karya baru? |
| D | C + tahapan dan layer dari karya yang sama | Apa manfaat informasi proses menggambar? |

Jalankan A dan B terlebih dahulu. Jalankan C dan D setelah akses temporal tersedia. Samakan kapasitas, jumlah langkah, resolusi, seed, dan set uji. Bandingkan D dengan C pada karya uji yang sama sehingga jumlah ilustrasi unik tidak menjadi faktor pembeda.

Ukur IoU siluet dan bagian beranotasi, galat rekonstruksi, perubahan di luar area edit, waktu per gambar, RAM/VRAM puncak, dan byte per karakter. Untuk generasi baru, nilai kualitas dan keragaman secara buta. Laporkan ketidakpastian per karya, bukan per frame. Perbesar subset temporal jika D memperbaiki kualitas layer atau edit lokal tanpa melewati toleransi kualitas statis dan biaya yang ditetapkan pada validasi.
