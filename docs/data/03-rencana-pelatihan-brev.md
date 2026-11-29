# Rencana pelatihan pengenal baris naskah (pilihan B) dan runbook Brev

Dokumen ini hanya berlaku jika gerbang di bagian 1 terpenuhi. Jika tidak, berhenti di sana. Lihat `01-strategi-model-dan-rag.md` untuk alasannya.

Catatan penting: nama alat, versi, dan perintah di bawah adalah rencana yang belum diuji di proyek ini. Cek dokumentasi resmi versi terbaru sebelum memakainya, dan sematkan versi tepat di berkas kunci. Perintah dan katalog GPU Brev tidak saya verifikasi, jadi bagian itu ditulis tanpa perintah spesifik.

## 1. Gerbang masuk (semua harus ya)

| Pertanyaan | Ya / Tidak |
|---|---|
| Ada minimal 500 baris berlabel dan diperiksa pembaca? | |
| Himpunan uji dibekukan dan terpisah menurut bagian naskah? | |
| Ada angka kesepakatan antar pembaca (CER) untuk halaman ganda? | |
| Ada garis dasar dari model siap pakai (10 baris) yang sudah dicatat? | |
| Anggaran GPU sudah disepakati dan batas peringatan dipasang di penyedia? | |
| Sisa waktu cukup untuk menyetel, menilai, dan memasang hasil di aplikasi? | |

## 2. Tahap data

1. **Segmentasi baris.** Coba cara klasik (profil proyeksi horizontal) pada halaman berlabel. Ukur berapa persen baris terpotong benar terhadap penomoran baris pembaca. Jika kurang dari yang bisa diterima, pertimbangkan alat segmentasi berbasis model yang dibuat untuk naskah sejarah.
2. **Potong baris** dari master JPEG, simpan sebagai `lineimg/{line_id}.png` bersama berkas pasangan teksnya. Pasangan baris dan teks harus bisa ditelusuri ke `line_id`.
3. **Normalisasi teks label** ke Unicode NFC dan periksa bahwa kolom Lontara hanya berisi blok Unicode Buginese ditambah penanda `[?]` dan `[...]`. Baris dengan penanda ditangani sesuai aturan yang dituliskan, bukan dibuang diam-diam.
4. **Pisah data**: latih, validasi, uji menurut bagian naskah. Tulis daftar halaman tiap himpunan ke berkas dan catat hashnya.
5. **Sintetik (opsional)**: render kata kamus dengan font Unicode Buginese berlisensi terbuka, beri degradasi (derau, kemiringan, kertas). Pakai hanya untuk pra-latih, dan jangan pernah masuk himpunan validasi atau uji. Cek lisensi font sebelum dipakai.

## 3. Pilihan model (kandidat, belum dipilih)

| Kandidat | Kelebihan | Kekurangan |
|---|---|---|
| Alat HTR untuk naskah sejarah dengan penyetelan dari model dasar | Dibuat untuk tujuan ini, alur segmentasi dan pengenalan sudah ada | Perlu dicek status pemeliharaan dan kompatibilitas versi |
| Pengenal baris CRNN dengan CTC buatan sendiri | Sederhana, mudah dijelaskan di write-up | Tanpa model dasar, butuh data lebih banyak |
| Model visi-bahasa kecil dengan penyetelan | Fleksibel | Rawan mengarang, biaya lebih tinggi, sulit dibuktikan |

Saran awal: kandidat pertama, karena data kecil. Pilih setelah garis dasar diukur.

## 4. Eksperimen

- Satu perubahan per percobaan, dicatat di `templates/experiment_log.csv`.
- Catat: hash manifest data, benih acak, versi model dasar, jam GPU, perkiraan biaya, CER dan WER validasi, dan keputusan.
- Nilai uji hanya dilihat satu kali di akhir setiap kandidat final, bukan untuk memilih setelan.
- Titik awal setelan (bukan hasil penyetelan): benih tetap, beberapa ratus langkah pertama dengan laju belajar kecil, simpan titik periksa tiap epoch. Sesuaikan dengan dokumentasi alat yang dipilih.

## 5. Runbook Brev (umum)

Sebelum membuat instans:
1. Hitung volume: jumlah baris atau halaman, jumlah model, jumlah putaran, jam GPU perkiraan dan biayanya. Beri tahu diri sendiri angkanya dan putuskan batasnya. (Aturan 76.)
2. Pasang batas biaya atau peringatan di penyedia.
3. Tentukan GPU dengan memori cukup untuk model baris. Cek katalog dan harga terbaru di Brev, jangan dari ingatan. (Aturan 28.)

Di instans:
1. Salin hanya yang diperlukan: baris berlabel, manifest, dan daftar himpunan. Bukan semua PDF. Perkiraan ukuran data pelatihan kecil dibanding 4,4 GB naskah.
2. Cocokkan sha256 berkas yang tiba dengan manifest sebelum mulai.
3. Buat lingkungan virtual dengan versi yang disematkan. Simpan berkas kunci di repositori.
4. Jalankan **uji asap** dulu: satu epoch pada puluhan baris untuk memastikan alur dari data sampai metrik jalan.
5. Jalankan pelatihan sebenarnya dengan log ke berkas. Simpan titik periksa di volume yang bertahan.
6. Setelah selesai, salin titik periksa dan log keluar, lalu **matikan atau hapus instans**. Instans yang menyala tetap menagih.

Kredensial: kunci Brev dan penyedia lain hanya di `credentials/`, dipakai lewat variabel lingkungan, tidak pernah ditampilkan di layar, log, atau commit. Berkas yang sudah ada di folder itu milik proyek lain dan tidak dipakai di proyek ini.

## 6. Penilaian dan pelaporan

- Metrik: CER dan WER pada himpunan uji beku, per bagian naskah, dengan jumlah baris tiap himpunan dicantumkan.
- Banding dengan garis dasar model siap pakai dan dengan CER antar pembaca.
- Laporkan apa adanya, termasuk jika hasilnya tidak cukup baik untuk dikirim.
- Kartu model (satu halaman): data yang dipakai, jumlah baris, batas, contoh kegagalan, dan pernyataan bahwa keluaran adalah draf yang harus diperiksa pembaca.

## 7. Memasang hasil ke aplikasi

- Berat model tidak masuk repositori (batas ukuran). Taruh di tempat publik yang stabil dan dokumentasikan cara mengunduhnya.
- Aplikasi harus tetap berfungsi penuh tanpa model ini, berbekal mesin ortografi dan leksikon. Pengenal baris hanya fitur tambahan yang diberi label "draf".
- Aplikasi yang hidup tidak boleh bergantung pada GPU yang menyala. Jika pengenal baris dipakai, jalankan hasil yang sudah dihitung sebelumnya untuk halaman demo, dan jelaskan hal itu.
