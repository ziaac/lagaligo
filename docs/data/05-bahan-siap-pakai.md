# Bahan siap pakai dan yang masih menunggu

Pembagian kerja yang disepakati: bahan (data, suara, huruf, leksikon, model) disiapkan lebih dulu, lalu Kiro membangun aplikasinya. Dokumen ini mencatat apa yang sudah ada, di mana, dan apa yang belum.

Catatan untuk write-up lomba: semua bahan di bawah disiapkan di luar Kiro dengan asisten koding lain, dan harus diungkapkan begitu di README. Bagian yang dinilai sebagai pemakaian Kiro adalah aplikasinya (spec, steering, hooks, PBT, MCP), jadi bagian itu harus benar-benar dikerjakan lewat Kiro.

## Sudah ada

| Bahan | Lokasi | Skrip | Status |
|---|---|---|---|
| Halaman naskah per berkas (master JPEG, web, miniatur) | `E:\pre-project\lagaligo-processed\manuscript\` | `scripts/data-prep/convert_pdfs.py` | Dibuat. Periksa dengan `--verify`. |
| Halaman kamus (master lossless, miniatur) | `E:\pre-project\lagaligo-processed\dictionary\` | idem | Dibuat. |
| Tabel 145 huruf dan suku kata dari Unicode | `resources/lontara-letters/letters.csv` | `scripts/data-prep/build_letter_table.py` | Jadi. Romanisasi "e" dan "é" belum divalidasi. |
| Suara 138 suku kata (rekaman sendiri) | `resources/lontara-letters/audio/` + `audio_manifest.csv` | `scripts/data-prep/split_recording.py` | Jadi, sudah didengarkan pemilik rekaman. 114 klip bertanda clipping. |
| Gambar 145 huruf (PNG transparan) | `resources/lontara-letters/glyphs/` + `glyphs_contact_sheet.png` | `scripts/data-prep/render_glyphs.py` | Jadi, sudah diperiksa lewat lembar kontak. |
| Font dan lisensinya (Noto Sans Buginese, SIL OFL 1.1) | `resources/fonts/noto-sans-buginese/` | unduhan dari repositori resmi Noto | Jadi. SHA256 font: 43ec6080918da3d25c04cf143eb7639c616391a56a6593da537783a9f84d77f6. |
| Potongan dua kolom halaman kamus (kolom kiri, kanan, dan strip judul) | `E:\pre-project\lagaligo-processed\dictionary\columns\` + `manifest/dictionary_columns.jsonl` | `scripts/data-prep/split_dictionary_columns.py` | 207 halaman (PDF 2 sampai 208) terpotong, 621 berkas. 47 halaman bergaris lemah ditinjau lewat `dictionary/columns_review.jpg` dan terlihat pas. Halaman 85 dan 91 diatur manual (`dictionary_manual_rules.json`). Halaman 209 ke atas sengaja tidak dipotong. |
| Potongan baris naskah | `E:\pre-project\lagaligo-processed\lines\` | `scripts/data-prep/segment_lines.py` | Skrip jadi dan diuji: 21 baris tepat pada 4 halaman uji, kotak rapat. |
| Pilot ekstraksi kamus (1 kolom, 22 entri) | `docs/data/pilot/` | dibaca manual | Belum diverifikasi. |

## Fakta yang ditemukan saat menyiapkan bahan

- Naskah: 21 baris per halaman pada 4 halaman uji dari Bagian 2. Angka ini belum diperiksa pada bagian lain.
- Kamus: PDF ini adalah bagian belakang "Boegineesch-Hollandsch Woordenboek met Hollandsch-Boeginesche Woordenlijst" oleh B. F. Matthes (1874), bukan seluruh buku. Nomor halaman cetak = nomor halaman PDF + 912 (terukur di PDF halaman 20, 135, 200, dan 268). Daftar Belanda ke Bugis berkolom dua ada di halaman PDF 2 sampai 208. Halaman 209 sampai 250 adalah penjelasan gambar (sebagian selebar halaman), 251 sampai 257 daftar alfabetis, 258 sampai 268 koreksi. Lema "Afgod" ada di halaman PDF 8.
- Bagian ini bukan kamus Bugis ke Belanda. Jika yang dimaksud "kamus yang disusun dari naskah" adalah kamus Bugis ke Belanda, itu belum ada di folder ini.
- Halaman kamus punya satu garis kolom putus-putus yang posisinya berbeda tiap halaman, jadi pemotongan memakai deteksi per halaman.
- Halaman PDF 1 dan 268 tidak berkolom (tidak ada garis pemisah), jadi tidak dipotong otomatis.
- Pemotongan baris naskah tidak dijalankan untuk semua halaman. Skripnya serial dan membuat sekitar 21 gambar per halaman, jadi dijalankan hanya untuk halaman yang akan ditranskripsi: `python scripts\data-prep\segment_lines.py --parts 2 --pages 90-110 --overlay`.

## Belum dikerjakan, dan siapa yang menentukan

| Hal | Hambatan | Keputusan |
|---|---|---|
| Ekstraksi seluruh kamus menjadi tabel entri | **Sedang berjalan** lewat API Runware dengan dua model (Gemini 4 Hydrogen dan GPT-6.2 Sol) pada 414 kolom, batas total $40. Rincian, hasil uji model, dan perintah di `06-ekstraksi-kamus.md` | Setelah selesai: gabungkan (`merge_models.py`), lalu audit sampel oleh Anda |
| Leksikon kecil khusus halaman demo | Butuh transkripsi halaman demo | Lebih cepat dan lebih jujur untuk MVP |
| Transkripsi naskah (bahan pelatihan dan demo) | Butuh pembaca Lontara | Siapa pembacanya? |
| Pelatihan model pembaca naskah | Butuh minimal sekitar 500 baris berlabel | Menunggu transkripsi |
| Indeks vektor untuk pencarian arti | Butuh entri kamus terstruktur | Menunggu ekstraksi |
| Konfirmasi "e", "é", dan nama "Tappu" | Butuh pembaca atau penutur | Menunggu |

## Temuan 2026-11-30 (halaman demo dan pembacaan naskah)

- Halaman demo pilihan pemilik: Part 1, halaman PDF 10, nama berkas `lg01_0009` (lingkaran "1" di pojok, baris judul bergaris merah). `segment_lines.py --parts 1 --pages 9 --overlay` menemukan 22 kotak (judul + baris isi). Overlay: `lagaligo-processed\overlay\lg01_0009.jpg`. Jumlah baris belum dihitung manual.
- Garis dasar pilihan D (`01-strategi-model-dan-rag.md`) sudah dijalankan pada 22 baris halaman itu dengan `scripts/manuscript/transcribe_lines.py`. Gemini 4 Hydrogen, Opus 5.5, dan GPT-6.2 Sol tidak sepakat (kesamaan rata-rata antarmodel 0,09 sampai 0,25). Opus mengembalikan 11 balasan kosong, Hydrogen mengulang pola (mengarang), GPT banyak `?`. Biaya total sekitar $1,6. Kesimpulan: bacaan model tidak dipakai di aplikasi. Hasil mentah di `lagaligo-processed\manuscript-draft\lg01_0009\`.
- Sumber luar yang diperiksa dan tidak dipakai: artikel YOLOv8 JUMPTECH 2025 (23 huruf dasar, angka tidak konsisten, data tidak dibagikan), dataset Kaggle "Aksara Lontara" (3.078 huruf asli tulisan spidol modern x 6 augmentasi, 23 kelas, tanpa tanda vokal, lisensi Unknown, disimpan di `E:\pre-project\kaggle-aksara-lontara`), model HuggingFace `minggo-commits/aksara-lontara-classifier` (berkas ditandai Suspicious oleh HuggingFace, tidak diunduh).
- **Edisi 2017 jilid 1 dan 2 memuat transkripsi Latin Bugis per halaman naskah**, dengan penanda `[n]` (368 penanda di jilid 1, 386 di jilid 2, muncul di teks Bugis dan terjemahan), jadi mencakup kira-kira Part 1 dan Part 2 naskah. Halaman naskah 1 dimulai di halaman buku 62 dengan judul "IA NAÉ PAMMULANNA SUREQ GALIGOÉ". Jilid 4 (OCR kita) dan 5 sampai 12 hanya terjemahan Indonesia, tanpa teks Bugis.
- Hak edisi itu: halaman hak cipta menyatakan "© KITLV-Jakarta, Hak cipta dilindungi" (Obor 2017; draf transkripsi Muhammad Salim, editor Fachruddin Ambo Enre). Ini lebih ketat dari pernyataan CC BY-NC tingkat situs di oxis.org. Pemakaian pribadi untuk uji dan rujukan; memuat teksnya di repo, aplikasi, atau video butuh izin tertulis.

## Saran urutan

1. Putuskan cara ekstraksi kamus (tiga pilihan di atas). Pilihan realistis untuk sisa waktu: ekstraksi terbatas atau model terbuka di Brev yang diuji dulu pada kolom pilot.
2. Dapatkan satu pembaca Lontara untuk satu halaman demo (21 baris) dan konfirmasi huruf.
3. Setelah itu, bahan cukup untuk Kiro membangun aplikasi.
