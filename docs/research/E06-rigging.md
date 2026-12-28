# E06.6–7 — Rigging dan pengujian gerak

[Indeks E06](E06-motion-constrained-primitive-discovery.md) · [Pembuatan karakter dan layer](E06-character-generation.md)

**Usulan riset.** Mulai dari layer manual sebagai kontrol atau hasil generator Keliraga. Dengan kontrol manual, pengembangan rig bisa berjalan sebelum generator siap.

## Referensi

| Proyek | Cara pakai | Yang perlu diperiksa |
| --- | --- | --- |
| [Iki](https://github.com/zeikar/iki/tree/main/examples/editor#layer-names) | Uji rig lokal dari PNG per bagian atau PSD sederhana | Nama bagian, orientasi kiri/kanan, clipping, pivot |
| [Mesh Avatar Studio](https://github.com/shinshin86/mesh-avatar-studio/blob/main/docs/agent-guide.md) | Pembanding deformasi pada ilustrasi sumber yang sama | Artefak per frame di sekitar mata, poni, dan leher |
| [Live2D Add Motion](https://github.com/shinshin86/live2d-add-motion-sample-web-ui) | Referensi lanjutan untuk kurva parameter gerak | Petakan parameter yang tersedia sebelum membandingkan gerak |

## E06.6 — Dari layer ke rig

1. Cocokkan layer dengan peran Iki. Periksa orientasi kiri dan kanan pada gambar netral.
2. Impor PNG per bagian atau PSD sederhana. Simpan pemetaan ID komponen ke bagian rig agar koreksi dapat ditelusuri.
3. Tentukan induk transformasi, pivot, mesh, batas deformasi, dan parameter gerak. Pisahkan relasi transformasi dari relasi penutupan. Iris mengikuti kepala dan arah pandang, sedangkan kelopak mengatur bagian iris yang terlihat.
4. Simpan rig, parameter uji, dan pratinjau terpisah dari aset sumber. Gunakan pengaturan yang sama pada kontrol manual dan layer prediksi.

- Ekspor PNG pada ukuran kanvas yang sama. Untuk Iki, mulai dengan `face`, `eye_L`, `eye_R`, dan `mouth`. Tambahkan `iris_*`, `lash_*`, dan `hair_front` untuk pengujian. Kiri dan kanan mengikuti karakter.

## E06.7 — Uji satu kontrol lalu kombinasikan

Untuk setiap uji, simpan frame netral, transisi, ekstrem, dan kembali netral. Ulangi lirikan sambil berkedip untuk menguji interaksi dua kontrol.

| Kontrol | Yang diperiksa |
| --- | --- |
| Kedipan dan lirikan | Iris tetap di dalam bukaan mata, bulu mata mengikuti kelopak |
| Bukaan mulut | Bibir dan bagian dalam mulut menyatu tanpa celah |
| Ayunan poni | Pangkal tetap terikat, wajah di balik poni utuh |
| Rotasi kecil kepala | Sambungan leher stabil, mata dan rambut mengikuti kepala |

## Pengukuran dan diagnosis

| Sasaran | Pengukuran |
| --- | --- |
| Gerakan | Luas lubang tak diinginkan terhadap mask acuan, kebocoran iris, perubahan di luar area edit, galat setelah kembali netral |
| Efisiensi | Waktu inferensi, RAM/VRAM puncak, ukuran berkas, dan waktu koreksi manual |

Jika artefak juga muncul pada layer manual, periksa pemetaan eksportir dan rig sebelum mengubah model. Jika hanya muncul pada layer prediksi, telusuri mask, urutan tumpuk, dan area tersembunyi. Kembangkan rig sendiri setelah keterbatasan rig yang ada dapat direproduksi pada kontrol manual.

Untuk eksperimen E06.8, kirim frame, nilai kontrol, ID karakter, dan penanda rig asal. Pisahkan contoh sintetis dari pose acuan independen.
