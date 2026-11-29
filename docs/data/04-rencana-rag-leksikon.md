# Rencana leksikon dan RAG dari kamus (pilihan A)

Ini inti dari penggunaan data. Hasilnya adalah tabel entri terstruktur dengan bukti halaman, yang dipakai aplikasi untuk memeringkat kandidat bacaan dan menjelaskan makna.

## 1. Bentuk halaman kamus (dari halaman contoh)

- Dua kolom per halaman, dipisah garis vertikal. Entri bisa berlanjut ke kolom atau halaman berikutnya, dan kata bisa terpotong di ujung baris dengan tanda hubung.
- Satu entri: lema Belanda (kadang dengan penjelasan Belanda dalam kurung), koma, kata dalam Lontara cetak, bacaan Latin dalam kurung dengan diakritik, dan penomoran varian ("N°. 2"). Satu lema bisa memuat beberapa pasangan Lontara dan Latin.
- Ejaan Belanda lama (misalnya "oe" untuk bunyi u), jadi pencarian perlu normalisasi.
- Tepi pindaian kadang berderau (bagian kanan halaman contoh).

## 2. Alur

| Tahap | Apa | Keluaran |
|---|---|---|
| 1. Render | Sudah selesai oleh `convert_pdfs.py`: `dictionary/master/kb_XXXX.webp` | Gambar 300 dpi abu-abu |
| 2. Bagi kolom | Potong tiap halaman menjadi dua kolom dengan menemukan garis vertikal | Dua gambar per halaman |
| 3. Ekstraksi entri | Model visi membaca satu kolom dan mengeluarkan JSON bertipe sesuai skema di bagian 3 | Entri mentah dengan bidang dan halaman asal |
| 4. Verifikasi deterministik | Mesin ortografi proyek mengubah bacaan Latin yang telah dinormalisasi menjadi Lontara dan membandingkannya dengan Lontara hasil ekstraksi | Status per entri |
| 5. Audit sampel | Manusia memeriksa 200 entri acak terhadap gambar | Himpunan emas dan angka akurasi |
| 6. Muat | Entri masuk ke SQLite (dengan pencarian teks penuh) dan opsional indeks vektor | Leksikon yang dipakai aplikasi |

Prinsip pemisahan: model yang mengekstrak tidak menilai hasilnya sendiri. Penilainya mesin deterministik. Entri yang gagal verifikasi tidak dibuang, diberi status dan tampil sebagai "tidak terperiksa". (Aturan 18 dan 60.)

Pemetaan diakritik kamus ke ejaan proyek (misalnya tanda untuk bunyi sengau dan tanda panjang) harus ditulis sebagai tabel tersendiri yang bisa diuji, dan disepakati sebelum tahap 4 dijalankan. Entri yang bergantung pada pemetaan yang belum jelas ditandai, bukan ditebak.

## 3. Skema data

Tabel `entries`:

| Kolom | Isi |
|---|---|
| `entry_id` | `kb_{halaman}_{kolom}_{nomor urut}` |
| `page_id` | `kb_XXXX`, rujukan ke gambar |
| `column` | `L` atau `R` |
| `dutch` | lema Belanda, sesuai tulisan |
| `dutch_note` | penjelasan dalam kurung, jika ada |
| `lontara` | Lontara Unicode hasil ekstraksi |
| `latin_raw` | bacaan Latin persis seperti tercetak |
| `latin_norm` | bacaan Latin setelah dipetakan ke ejaan proyek |
| `variant_no` | angka setelah "N°", jika ada |
| `status` | `verified`, `mismatch`, `unchecked`, `extract_failed` |
| `verify_note` | alasan jika bukan `verified` |
| `extractor` | nama dan versi model ekstraksi |
| `box` | koordinat kotak entri pada kolom, jika tersedia |

Tabel `pages`: `page_id`, `printed_page` (jika terbaca), `columns_found`, `extract_status`.

Setiap hasil yang ditampilkan di aplikasi memuat `page_id` dan kutipan gambar, supaya pengguna bisa memeriksa langsung ke sumbernya.

## 4. Biaya dan volume (aturan 76 dan 77)

- Volume dasar: 268 halaman dikali 2 kolom dikali 1 putaran sama dengan 536 panggilan. Dua putaran (ekstraksi lalu pemeriksaan ulang yang berbeda) sama dengan 1.072.
- Sebelum menjalankan massal: jalankan 3 halaman contoh, ukur biaya dan kualitas, lalu hitung total dan beri tahu sebelum lanjut.
- Pilih penyedia atau model setelah mengecek harga dan batas terbaru. Jangan dari ingatan. Jika memakai API berbayar, pasang batas biaya.
- Keluaran model tidak dipercaya bentuknya: validasi terhadap skema di kode, tolak yang tidak valid, dan siapkan jalur tanpa model (entri dibiarkan `extract_failed`, bukan diisi karangan).
- Jika dijalankan di Brev dengan model lokal, ikuti runbook di `03-rencana-pelatihan-brev.md` bagian 5.

## 5. Pencarian dan pemeringkatan

| Kebutuhan | Cara | Dipengaruhi model? |
|---|---|---|
| Cari kata Lontara atau bacaan Latin | Pencocokan tepat dan pencarian teks penuh | Tidak |
| Memeringkat kandidat bacaan | Kandidat dari mesin ortografi. Peringkat naik jika kandidat ada di leksikon dengan status `verified`, dilampiri halaman kamus | Tidak |
| Cari lewat arti (Belanda, Indonesia, Inggris) | Pencarian teks penuh pada `dutch`, ditambah indeks vektor multibahasa dengan normalisasi ejaan Belanda lama | Embedding saja, tidak memengaruhi peringkat kandidat |
| Penjelasan makna | Model bahasa menjawab dari entri yang diambil dan wajib mengutip `entry_id` | Hanya penyajian |

Terjemahan Belanda ke Indonesia, jika dibuat, disimpan di kolom terpisah dan diberi label "terjemahan mesin". Jangan menimpa teks asli.

Jawaban "tidak ditemukan" adalah hasil yang sah. Model tidak boleh mengisinya.

Pilihan model embedding dan penyimpanan vektor ditentukan setelah mengecek opsi dan versi terbaru. Mulai tanpa vektor: pencarian teks penuh sudah menutupi kebutuhan inti.

## 6. Evaluasi

Himpunan emas dibuat dari audit sampel (`templates/lexicon_gold_set.csv`), dengan pemeriksa manusia dan tanggal.

| Ukuran | Cara | Catatan |
|---|---|---|
| Akurasi per bidang | Bandingkan `dutch`, `lontara`, `latin_raw` dengan himpunan emas | Laporkan per bidang, jangan satu angka gabungan |
| Pemulihan entri | Berapa persen entri emas ditemukan oleh ekstraksi | Termasuk entri yang terlewat |
| Tingkat `verified` | Persentase entri lolos verifikasi mesin | Bukan ukuran akurasi, hanya konsistensi dengan aturan |
| Pemeringkatan | Pada kata dari sampel transkripsi naskah: apakah bacaan benar masuk 1 teratas dan 5 teratas | Bergantung pada transkripsi, jadi baru bisa setelah ada label |
| Cakupan | Persen kata sampel naskah yang ada di leksikon | Menguji klaim hubungan kamus dengan naskah |
| Penolakan | Kata yang sengaja tidak ada: harus menjawab "tidak ditemukan" | Uji halusinasi |

## 7. Batas yang ditampilkan

- Peringkat mencerminkan keberadaan di leksikon, bukan kebenaran bacaan dalam konteks.
- Leksikon memakai ejaan dan penafsiran satu kamus abad ke-19, dan kata yang tidak ada di dalamnya tidak bisa diperingkat.
- Cakupan huruf dan halaman yang tidak sempurna dicantumkan terbuka di aplikasi, sesuai hasil pemeriksaan cakupan di `00-inventaris-dan-format.md` bagian 6.

## 8. Hak dan sumber

Isi tabel sumber di `00-inventaris-dan-format.md` bagian 6 sebelum data kamus dipakai di aplikasi publik atau video. Kutip kamus dengan judul, penyusun, tahun, dan sumber pindaian.
