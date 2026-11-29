# Strategi: melatih model khusus dan RAG

Dokumen ini menjawab satu pertanyaan: dari data yang ada, apa yang layak dilatih dan apa yang layak dijadikan RAG, dengan sisa waktu sampai tenggat lomba (4 Des 2026, 14:00 PT, yaitu 5 Des 05:00 WIB).

## 1. Apa yang sebenarnya dimiliki data ini

| Aset | Ada | Tidak ada |
|---|---|---|
| Naskah (2.993 halaman tulisan tangan) | Gambar beresolusi tinggi, tulisan rapi dan teratur | Transkripsi apa pun, sehingga tidak ada kebenaran dasar |
| Kamus (268 halaman cetak) | Tiga lapis sejajar: lema Belanda, kata Lontara cetak, bacaan Latin dengan diakritik dan penomoran varian | Teks digital, sehingga harus di-OCR dulu |

Dua kesimpulan yang mengarahkan semuanya:

1. **Hambatan utama adalah label, bukan komputasi.** Model pembaca naskah tidak bisa dilatih maupun dinilai tanpa pasangan gambar baris dan teks. Brev dan GPU tidak menyelesaikan itu.
2. **Kamus adalah aset yang paling berharga dan paling cepat dipakai.** Setiap entri memuat kata Lontara yang dipasangkan dengan bacaan Latin lengkap, termasuk konsonan akhir yang tidak ditulis Lontara. Itu persis data yang dibutuhkan mesin kandidat bacaan untuk memeringkat, dan tidak ada di tempat lain.

## 2. Pilihan dan penilaian jujur

| Pilihan | Isi | Syarat | Risiko | Saran |
|---|---|---|---|---|
| A. Leksikon dan RAG dari kamus | OCR kamus menjadi tabel entri terstruktur, indeks pencarian dan pemeringkatan kandidat | OCR dan verifikasi, tanpa pelabelan naskah | Rendah sampai sedang, bergantung kualitas OCR | **Inti. Kerjakan.** |
| B. Pilot pengenalan tulisan tangan baris naskah | Segmentasi baris lalu pengenal baris yang di-fine-tune | Minimal sekitar 500 sampai 1.000 baris yang ditranskripsi pembaca Lontara | Tinggi: tanpa label tidak bisa jalan, dan hasil awal bisa jelek | **Opsional, hanya jika label sudah ada. Dengan aturan berhenti.** |
| C. Melatih model bahasa atau LLM dari data ini | Model generatif Bugis | Korpus teks digital | Sangat tinggi: tidak ada korpus teks sampai transkripsi ada, dan volumenya akan kecil | **Jangan.** |
| D. Model visi siap pakai membaca naskah tanpa pelatihan | Uji nol-tembakan | Tidak ada | Rendah (hanya pengukuran) | **Lakukan sebagai garis dasar saja**, 10 baris, laporkan apa adanya |

Dua catatan tentang pilihan B:
- Melatih dulu pada Lontara cetak sintetis (dirender dari kata kamus dengan font Unicode) lalu menyetel pada tulisan tangan memang bisa dicoba, tetapi jarak antara huruf cetak dan tangan penyalin besar. Perlakukan sebagai percobaan, bukan janji.
- Karena baris naskah teratur, segmentasi baris bisa dicoba dulu dengan cara klasik (profil proyeksi) sebelum memakai model.

## 3. Rekomendasi

1. **Bangun A sampai selesai dan terukur.** Ini yang masuk ke aplikasi. Lihat `04-rencana-rag-leksikon.md`.
2. **Mulai pelabelan naskah sekarang secara paralel**, karena itu pekerjaan manusia yang paling lama dan menentukan B sekaligus episode demo. Lihat `02-protokol-pelabelan.md`.
3. **Putuskan B hanya setelah label ada.** Gerbangnya ada di `03-rencana-pelatihan-brev.md`. Jika gerbang tidak terpenuhi, B tidak dikerjakan dan itu bukan kegagalan.
4. **Jangan latih apa pun untuk "melatih saja".** Penilaian lomba menghargai strategi yang jelas dan pemakaian Kiro yang dalam. Model yang tidak terukur justru melemahkan klaim.

## 4. Pembagian peran di aplikasi (mengikuti aturan 60 sampai 63)

| Komponen | Tugas | Tidak boleh |
|---|---|---|
| Mesin ortografi (deterministik, diuji PBT) | Membentuk semua kandidat bacaan dan mengubah Latin ke Lontara | Dibantu atau digantikan model |
| Leksikon kamus (tabel dan pencarian) | Memeringkat kandidat berdasarkan entri yang ada, menyertakan halaman kamus sebagai bukti | Menambah kandidat yang tidak dihasilkan mesin |
| Model bahasa (jika dipakai) | Menjelaskan makna dan konteks dengan kutipan entri | Mengubah peringkat, menjawab tanpa entri, mengarang makna |
| Pengenal baris (jika B lolos) | Mengusulkan transkripsi baris naskah sebagai draf | Dianggap benar tanpa pemeriksaan pembaca |

Tiga tingkat yang ditampilkan di aplikasi, dengan nama masing-masing:
- **Dibuktikan**: hasil aturan ortografi.
- **Ditandai**: urutan menurut kamus, dengan halaman kamus sebagai rujukan.
- **Di luar jangkauan**: makna, konteks, dan pembacaan edisi ilmiah.

## 5. Pembagian data dan penilaian (berlaku untuk A dan B)

- Bekukan himpunan uji sebelum percobaan apa pun, dan jangan disentuh saat menyetel.
- Pisahkan menurut **bagian naskah**, bukan menurut halaman acak, supaya halaman bertetangga dari tangan penyalin yang sama tidak bocor antara latih dan uji. Saran awal: tahan satu bagian penuh untuk uji, satu untuk validasi.
- Untuk B ukur CER dan WER pada himpunan uji, laporkan per bagian. Untuk A ukur akurasi per bidang dan recall pemeringkatan.
- Catat setiap percobaan di `templates/experiment_log.csv` termasuk hash manifest data, benih acak, dan biaya.

## 6. Aturan berhenti yang diusulkan

Angka di bawah adalah usulan saya sebagai titik awal diskusi, belum berdasar pengukuran.

- B dikerjakan hanya jika sudah ada minimal 500 baris berlabel yang diperiksa pembaca.
- Jika setelah penyetelan wajar CER pada uji beku masih di atas 25 persen, B tidak dikirim sebagai fitur. Boleh disebut sebagai percobaan dengan angka apa adanya.
- Jika pemakaian GPU melewati anggaran yang disepakati, hentikan dan laporkan.

## 7. Yang tidak boleh diklaim

- Aplikasi tidak "membaca naskah otomatis" kecuali B lolos dengan angka terukur.
- Transkripsi naskah adalah bacaan seorang pembaca, bukan edisi filologis.
- Hubungan kamus dengan naskah belum terbukti, sampai ada sumber yang dikutip atau ukuran cakupan.
