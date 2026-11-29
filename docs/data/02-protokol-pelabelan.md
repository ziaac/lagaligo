# Protokol pelabelan naskah

Tujuan: membuat pasangan gambar baris dan teks yang bisa dipakai untuk demo, penilaian, dan (jika memenuhi gerbang) pelatihan. Pekerjaan ini dilakukan oleh pembaca aksara Lontara, bukan oleh model.

## 1. Cakupan awal

| Hal | Usulan |
|---|---|
| Halaman berlabel | 40 halaman, disebar di beberapa bagian naskah (bukan berurutan di satu tempat) |
| Perkiraan baris | sekitar 840 (4 halaman contoh dari Bagian 2 masing-masing berisi 21 baris, jadi ini perkiraan untuk halaman biasa) |
| Halaman ganda | 10 halaman dikerjakan oleh dua pembaca berbeda, untuk mengukur kesepakatan |
| Satu halaman demo | 1 halaman pilihan, bersih, diberi bacaan Latin penuh dan terjemahan ringkas buatan sendiri |

Setelah 5 halaman pertama, catat menit per halaman di kolom `minutes_spent` dan rencanakan ulang cakupannya berdasarkan angka nyata.

## 2. Memilih halaman

- Ambil dari `manifest/pages.jsonl` yang berstatus `ok`.
- Sebar menurut bagian naskah, dan sertakan beberapa halaman yang tulisannya lebih sulit supaya penilaian tidak terlalu optimistis.
- Hindari halaman dengan kerusakan berat pada tahap awal, tetapi catat jika ditemukan.
- Satu halaman demo dipilih belakangan dari halaman yang sudah berlabel.

## 3. Dua lapis transkripsi

Setiap baris punya dua kolom isi dengan tujuan berbeda. Jangan dicampur.

| Kolom | Isi | Aturan |
|---|---|---|
| `lontara_unicode` | Apa yang tertulis | Hanya karakter blok Unicode Buginese (U+1A00 sampai U+1A1F). Tanpa huruf Latin. Salin apa adanya, jangan dikoreksi. Spasi hanya jika ada jeda tulisan yang jelas, karena naskah menulis berurutan tanpa pemisah kata |
| `latin_reading` | Cara pembaca membacanya | Dengan batas kata. Memakai ejaan proyek (didefinisikan di dokumen steering, tabel pemetaan harus disepakati sebelum pelabelan massal). Jika bacaan ambigu, tulis alternatif dipisah `|` |

Tanda dan kejadian khusus pada kolom Lontara:
- Glif yang tidak terbaca: `[?]`. Rentang tak terbaca: `[...]`.
- Tanda baca naskah: gunakan U+1A1E dan U+1A1F bila memang tertulis.
- Coretan dan sisipan: tulis versi akhir yang tertulis, lalu jelaskan di kolom `note`.
- Catatan pinggir atau tulisan pensil (misalnya nomor folio): jangan masuk teks utama. Catat di baris khusus `M1`, `M2`, dan seterusnya.

## 4. Penomoran

- `page_id` mengikuti manifest, misalnya `lg02_0101`.
- `line_id` = `page_id` + `_L` + nomor baris dua digit dihitung dari atas, hanya baris teks utama, misalnya `lg02_0101_L07`.
- Kolom `uncertain`: `yes` jika pembaca tidak yakin dengan baris itu, `no` jika yakin.

## 5. Alur kerja

1. Lihat halaman lewat salinan web (`manuscript/web`) dan perbesar dari master JPEG bila perlu.
2. Isi satu baris pada `templates/transcription_template.csv` (salin ke berkas kerja, jangan mengubah templat).
3. Setelah selesai satu halaman, centang selesai dan catat menit.
4. Pembaca B mengerjakan 10 halaman ganda tanpa melihat hasil pembaca A.
5. Hitung kesepakatan: CER antar pembaca pada kolom Lontara, dihitung per titik kode Unicode. Laporkan angkanya apa adanya.
6. Perbedaan dirundingkan. Simpan keputusan dan alasannya singkat. Baris yang tetap tidak sepakat ditandai `uncertain=yes`.

Satu catatan jujur: CER antar pembaca adalah batas atas realistis untuk apa yang bisa diharapkan dari model. Jika dua pembaca saja berbeda 8 persen, model tidak bisa dinilai lebih ketat dari itu.

## 6. Sebelum dipakai untuk latih atau uji

- Baris `uncertain=yes` dikeluarkan dari himpunan uji, tetapi boleh dipakai sebagai catatan.
- Hash berkas label dicatat pada `experiment_log.csv` untuk setiap percobaan.
- Baris tidak pernah dihapus untuk memperbaiki skor. Baris yang bermasalah diberi tanda.

## 7. Etika dan kredit

- Pembaca disebut di kredit sesuai persetujuannya. Tanyakan dulu apakah ingin disebut dengan nama atau inisial.
- Naskah ini sakral bagi sebagian komunitas. Sampaikan konteks penggunaan (aplikasi pembelajaran) kepada pembaca sebelum mulai, dan beri kesempatan menolak bagian tertentu.
- Jangan menyebarkan data pribadi pembaca. Di berkas label, pakai kode pembaca (A, B), bukan nama.
