# Ekstraksi kamus dengan model visi

Tujuan: mengubah 207 halaman kamus (PDF 2 sampai 208, sekitar 414 kolom) menjadi tabel entri: lema Belanda dan bacaan Latin tiap kata Bugis, lengkap dengan halaman asal. Aksara Lontara pada kamus sengaja tidak ditranskripsi. Lontara akan dihasilkan dari bacaan Latin oleh mesin ortografi, dan gambar halaman tetap menjadi bukti.

## Alur dan skrip

| Langkah | Skrip | Keluaran |
|---|---|---|
| 1. Potong kolom | `scripts/data-prep/split_dictionary_columns.py` | `dictionary/columns/` |
| 2. Baca dengan model | `scripts/dictionary-extract/extract_columns.py` | `dictionary/extraction/<label>/slices.jsonl` |
| 3. Gabung dua model | `scripts/dictionary-extract/merge_models.py` | `dictionary/lexicon/<nama>/entries.jsonl` |

Semua di bawah `E:\pre-project\lagaligo-processed`.

Skrip ekstraksi memotong tiap kolom menjadi 3 potongan sekitar 940 piksel pada baris kosong, mengirim tiap potongan ke model, dan menerima JSON. Fitur pengaman: batas biaya (`--max-usd`), percobaan ulang hanya untuk kegagalan sementara (maksimal 3, jedanya dicatat), kegagalan masuk akun/biaya/lokasi menghentikan proses, balasan divalidasi di kode dan tidak diperbaiki dengan menebak, hasil bisa dilanjutkan, dan kunci tidak pernah dicetak.

## Pemilihan model (uji pada satu kolom, halaman PDF 135 kiri)

Enam model berhasil membaca kolom itu. Kesepakatan bacaan Latin setelah diakritik disamakan (persen identik):

| | Opus 5.5 | Gemini 4 Hydrogen | GPT-6.2 Sol | Pilot manual | Sonnet 5.5 | Gemma 4 31B |
|---|---|---|---|---|---|---|
| Opus 5.5 | | 93 | 84 | 89 | 64 | 50 |
| Gemini 4 Hydrogen | 93 | | 86 | 91 | 61 | 52 |
| GPT-6.2 Sol | 84 | 86 | | 84 | 57 | 45 |

Opus, Hydrogen, dan GPT-6.2 Sol sepakat dengan hampir 100 persen dalam selisih satu huruf. Sonnet 5.5 sering membaca "â" sebagai "û". Gemma 4 31B paling menyimpang.

Model lain yang dicoba dan hasilnya:
- Qwen3.8 27B dan Nemotron 3.5 Super VL (CoreWeave): sebagian atau semua balasan kosong karena seluruh batas keluaran habis untuk bernalar. Tidak dipakai.
- Gemini 3.8 Flash: sebagian balasan kosong atau terpotong. Tidak dipakai.
- CoreWeave menerima permintaan dari jaringan pemilik (tidak ada 403). Pembatasan lokasi tidak jadi masalah pada uji ini.

Uji lebih besar, 12 kolom tersebar di abjad (halaman 8, 40, 75, 110, 150, 190, kiri dan kanan), untuk dua model terpilih:

| Ukuran | Hasil |
|---|---|
| Bacaan yang identik antara Hydrogen dan GPT-6.2 Sol | 490 dari 504 (97%) |
| Dalam selisih satu huruf | 494 dari 504 (98%) |
| Kepala entri Hydrogen yang ditemukan di GPT | 261 dari 267 (98%) |
| Potongan gagal | 1 dari 36 pada masing-masing model (balasan kosong atau tanpa JSON) |
| Biaya per kolom | Hydrogen $0,019, GPT-6.2 Sol $0,040 |

Satu potongan menyimpang jauh (`kb_0150_R_s2`, 47 persen sepakat).

Penggabungan pilot 12 kolom: 274 entri, 250 `agree`, 4 `near`, 7 `check`, 13 `single` (kebanyakan dari dua potongan yang gagal dan tercatat di `gaps.jsonl`).

## Run penuh

| Run | Model | Perkiraan biaya 414 kolom | Batas |
|---|---|---|---|
| `full-gemini4h` | google:gemini@4-hydrogen (Runware) | sekitar $7,8 | $12 |
| `full-gpt62sol` | openai:gpt@6.2-sol (Runware) | sekitar $16,7 | $28 |

Perkiraan dari uji 12 kolom, belum dari run penuh. Batas total $40.

Cara menjalankan ulang (aman diulang, hanya mengerjakan potongan yang belum selesai):

```powershell
python scripts\dictionary-extract\extract_columns.py --provider runware --api openai --model google:gemini@4-hydrogen --price-in 1.5 --price-out 10 --max-usd 12 --workers 8 --max-tokens 16384 --label full-gemini4h
python scripts\dictionary-extract\extract_columns.py --provider runware --api openai --model openai:gpt@6.2-sol --price-in 2 --price-out 10 --max-usd 28 --workers 8 --max-tokens 16384 --token-param max_completion_tokens --label full-gpt62sol
python scripts\dictionary-extract\merge_models.py --a full-gemini4h --b full-gpt62sol --out full
```

## Keandalan dan susunan akhir (tiga model)

Pengamatan dari run penuh yang sedang berjalan (angka saat dicatat, bukan akhir):

| Model | Potongan selesai | Gagal | Catatan |
|---|---|---|---|
| GPT-6.2 Sol | 1.167 dari 1.242 | 0 | Cepat, tanpa kegagalan, biaya sesuai perkiraan ($15,14) |
| Gemini 4 Hydrogen | 433 dari 451 | 18 (4%) | Lambat, balasan kosong atau terpotong. Paling sepakat dengan model lain pada uji satu kolom |

Satu kecelakaan tercatat: dua proses Hydrogen berjalan bersamaan (peluncuran `nohup` pertama ternyata tidak mati, lalu saya meluncurkan ulang). Keduanya mengerjakan potongan yang sama dan membayar dua kali, sekitar $2,7 terbuang. Proses duplikat sudah dihentikan, dan baris ganda di `slices.jsonl` tidak merusak data karena baris terbaru untuk satu potongan yang dipakai.

Susunan akhir yang dipakai:
1. **Model A: Gemini 4 Hydrogen** (ejaan dan diakritiknya dipertahankan) dan **Model B: GPT-6.2 Sol** membaca semua potongan. Setelah Hydrogen selesai, jalankan ulang untuk potongan yang gagal.
2. **Verifikator: Claude Opus 5.5** membaca hanya potongan yang dipersengketakan (`disputed_slices.txt`). Opus paling andal pada uji kesepakatan, tetapi paling mahal, jadi dipakai hanya di tempat yang menentukan.
3. Tiap bacaan yang diperselisihkan diputuskan dengan suara terbanyak (dua dari tiga model, setelah diakritik disamakan). Tanpa mayoritas, bacaan ditandai `low`, tidak dipilih secara diam-diam.

Hasil pada pilot 12 kolom dengan susunan ini (274 entri, 541 bacaan, 7 dari 36 potongan dipersengketakan):

| Ukuran | Hasil |
|---|---|
| Entri sepakat sejak awal (A sama dengan B) | 256 |
| Entri diselesaikan verifikator | 17 |
| Entri belum terselesaikan | 1 (halaman 8, akibat potongan yang gagal) |
| Bacaan berkeyakinan tinggi | 539 dari 541 |

Perkiraan biaya verifikator untuk seluruh kamus: sekitar 19 persen potongan dipersengketakan, sekitar $0,037 per potongan, jadi sekitar $9 sampai $13. Total seluruh ekstraksi sekitar $40, termasuk $2,7 yang terbuang.

Perintah untuk tahap verifikator:

```powershell
python scripts\dictionary-extract\merge_models.py --a full-gemini4h --b full-gpt62sol --out full
python scripts\dictionary-extract\extract_columns.py --provider runware --api anthropic --model anthropic:claude@opus-5.5 --price-in 4 --price-out 20 --max-usd 16 --workers 8 --slice-list E:\pre-project\lagaligo-processed\dictionary\lexicon\full\disputed_slices.txt --label full-opus55
python scripts\dictionary-extract\merge_models.py --a full-gemini4h --b full-gpt62sol --c full-opus55 --out full-verified
```

## Hasil penggabungan penuh bacaan Latin (Hydrogen dan GPT-6.2 Sol)

Kedua model membaca 1.242 dari 1.242 potongan. Hydrogen dijalankan ulang dengan `--reasoning-effort low` untuk 476 potongan terakhir (biaya sebenarnya $7,69, sekitar $0,016 per potongan).

| Ukuran | Hasil |
|---|---|
| Entri | 8.598 |
| Sepakat (`agree`) | 8.042 (93,5%) |
| Hampir sepakat (`near`, beda satu huruf) | 451 |
| Perlu dicek (`check`) | 96 |
| Hanya dari satu model (`single`) | 9 |
| Bacaan Latin | 18.760: identik 17.249 (92%), hampir 434, berbeda 1.077 |
| Potongan yang dipersengketakan | 433 dari 1.242 (35%) |
| Entri dengan jumlah bacaan berbeda | 30 |

Dibanding pilot (19% potongan dipersengketakan), seluruh kamus lebih banyak sengketa. Pilot 12 kolom ternyata terlalu optimistis.

Satu perbaikan pada skrip penggabung: baris `ok` kini selalu diutamakan di atas baris gagal untuk potongan yang sama, supaya sejalan dengan skrip pembaca (dua proses Hydrogen sempat menulis ke berkas yang sama).

## Aksara Lontara pada kamus

Awalnya Lontara tidak dibaca (asumsi bahwa model tidak bisa membaca glif, yang belum diuji). Setelah diuji, ternyata model mengeluarkan string Unicode Buginese yang sah, dan hasilnya sangat konsisten.

| Uji | Hasil |
|---|---|
| Probe satu potongan (15 kata): Opus 5.5, GPT-6.2 Sol, Gemini 4 Hydrogen | Identik 15 dari 15, semua string di blok U+1A00 sampai U+1A1F |
| Mode "hanya Lontara" (tanpa meminta Latin), GPT-6.2 Sol dan Hydrogen pada potongan yang sama | Identik 15 dari 15 dan 20 dari 20, dan identik dengan probe sebelumnya |
| Pemeriksaan mata (render font di samping gambar cetak) | Jumlah glif per kata cocok, bentuknya sejalan, pada sebagian kecil entri |

Yang belum terbukti: bahwa model benar-benar membaca glifnya dan tidak menurunkannya dari bacaan Latin yang tampak di gambar yang sama. Kesepakatan antar model tidak bisa membedakan keduanya. Karena itu hasil ini ditandai sebagai bacaan model, bukan fakta, dan harus diaudit mata.

Susunan yang dipakai (paling tahan banting dari yang tersedia):
1. **Pembacaan terpisah.** Permintaan Lontara tidak meminta Latin, supaya kedua bacaan tidak saling menurunkan dalam satu jawaban. Skrip: `extract_columns.py --task lontara`.
2. **Dua model independen:** GPT-6.2 Sol dan Gemini 4 Hydrogen membaca semua 1.242 potongan. Perkiraan biaya GPT $25, Hydrogen $3 sampai $8 (ekstrapolasi dari uji 4 potongan).
3. **Pemeriksaan jumlah.** Jumlah kata Lontara dalam satu entri harus sama dengan jumlah bacaan Latinnya. Jika beda, tidak ada bacaan entri itu yang diberi Lontara, dan entri ditandai `lontara_count_differs`. Ini sudah menangkap kasus nyata pada uji.
4. **Verifikator (Opus 5.5)** membaca hanya potongan yang dipersengketakan (`disputed_lontara_slices.txt`). Bacaan yang diputuskan oleh dua dari tiga model ditandai `resolved`, yang tidak punya mayoritas ditandai `unresolved` dengan keyakinan rendah.
5. **Audit mata.** Pratinjau memperlihatkan gambar cetakan di samping Lontara hasil render (bukan bentuk huruf cetakan asli, melainkan Noto Sans Buginese). Lontara merah berarti belum ada mayoritas.

Run yang berjalan: `full-lontara-gpt62sol` (batas $32) dan `full-lontara-gemini4h` (batas $12). Perintah setelah keduanya selesai:

```powershell
python scripts\dictionary-extract\merge_lontara.py --lexicon full-verified --a full-lontara-gemini4h --b full-lontara-gpt62sol
python scripts\dictionary-extract\extract_columns.py --task lontara --provider runware --api anthropic --model anthropic:claude@opus-5.5 --price-in 4 --price-out 20 --max-usd 15 --workers 8 --slice-list E:\pre-project\lagaligo-processed\dictionary\lexicon\full-verified\disputed_lontara_slices.txt --label full-lontara-opus55
python scripts\dictionary-extract\merge_lontara.py --lexicon full-verified --a full-lontara-gemini4h --b full-lontara-gpt62sol --c full-lontara-opus55
python scripts\dictionary-extract\build_preview.py --lexicon full-verified --disputed 12 --agreed 6
```

Hasilnya `entries_final.jsonl`: tiap bacaan punya `final` (Latin), `lontara`, dan status kesepakatan untuk keduanya.

## Koreksi biaya dan pelajaran dari Hydrogen

Penjaga biaya awal hanya menghitung `completion_tokens`. Gemini 4 Hydrogen melaporkan **token berpikir tersembunyi terpisah** (`reasoning_tokens`) dan menagihnya, jadi biaya Hydrogen yang tercatat di log jauh di bawah biaya sebenarnya. Contoh satu potongan: `completion_tokens` 3, `reasoning_tokens` 16.381, `total_tokens` 17.788. GPT-6.2 Sol tidak terkena karena `completion_tokens`-nya sudah memuat token berpikir. Penghitungan sudah diperbaiki (token keluar = total dikurangi masukan), jadi run baru melaporkan biaya sebenarnya. Biaya Hydrogen dari run lama tidak bisa dihitung ulang dari log. Perkiraan kasar saya: puluhan dolar, bukan $5 seperti yang tertulis. Angka pasti ada di dasbor Runware.

Temuan lain:
- Dengan setelan bawaan, Hydrogen kadang menghabiskan seluruh batas keluaran (16.381 token) untuk berpikir dan mengembalikan balasan **kosong**. Pada potongan yang sama hal ini terjadi tiga kali berturut-turut, jadi mengulang dengan setelan sama sia-sia, dan tiap kegagalan menagih sekitar $0,16.
- Dengan `--reasoning-effort low` balasannya valid dalam 19 detik (2.400 token berpikir, 400 token jawaban), sekitar $0,03 per potongan, dua kali GPT-6.2 Sol.
- Gemini 3.8 Flash (setelan low) murah ($0,002 per potongan) tetapi lemah: sepakat dengan GPT hanya 12 dari 19 kata, dan satu balasan JSON rusak. Tidak dipakai.
- Kedua run Hydrogen (Latin dan Lontara) dihentikan di tengah jalan. Hasil yang sudah ada tetap tersimpan dan skrip bisa dilanjutkan.

Perkiraan biaya yang sudah dikoreksi (ekstrapolasi, bukan pengukuran):

| Tahap | Perkiraan |
|---|---|
| Latin, sisa Hydrogen (sekitar 480 potongan, effort low) | sekitar $15 |
| Lontara, Hydrogen penuh (effort low) | sekitar $37 |
| Lontara, sisa GPT-6.2 Sol | sekitar $19 |
| Verifikator Opus 5.5, Latin lalu Lontara | sekitar $12 dan $15 |
| Terjemahan Inggris dan Indonesia | sekitar $3,5 |

## Hasil penuh: Latin dengan verifikator, terjemahan, dan Lontara

Latin dengan verifikator Opus 5.5 (433 potongan, $15,55): 8.598 entri, 8.042 sepakat, 419 diselesaikan verifikator, 137 belum terselesaikan (1,6%). Bacaan berkeyakinan rendah 596 dari 18.760 (3,2%).

Terjemahan Inggris dan Indonesia (GPT-6.2 Sol, $2,99): 8.579 lema unik, 237 ditandai ragu, 82 entri tanpa gloss.

Lontara (Hydrogen $27,16 dan GPT-6.2 Sol $22,84, keduanya 1.242 dari 1.242 potongan):

| Status Lontara per bacaan | Jumlah (dari 18.760) |
|---|---|
| `agree` (dua model sama) | 14.025 (75%) |
| `resolved_by_latin` (berbeda, diputuskan oleh jumlah gugus pada bacaan Latin) | 1.827 |
| `unresolved` | 524 |
| `one_model` | 394 |
| `missing` (jumlah kata Lontara tidak sama dengan jumlah bacaan Latin, 222 entri) | 1.990 |

Pola perbedaan Hydrogen dan GPT sangat sistematis: sekitar 1.600 dari 2.351 perbedaan adalah dua jenis, yaitu huruf sengau-awal (PA lawan MPA, KA lawan NGKA, RA lawan NRA, CA lawan NYCA) dan tanda vokal ᨛ (U+1A1B). Pemeriksaan mata pada satu contoh ("Aanbidden", sômp̃a) menunjukkan glif cetak berbentuk MPA, jadi GPT benar dan Hydrogen keliru di sana. Aturan penentu: untuk tiap jenis, jumlah huruf itu di Lontara harus sama dengan jumlah pola yang sesuai di bacaan Latin (mp, ngk, nr, nc, dan "å" untuk tanda ᨛ). Bila satu kandidat cocok dan satunya tidak, dipilih yang cocok (keyakinan sedang, `resolved_by_latin`). Aturan ini bergantung pada bacaan diakritik Latin, yang tidak seragam antar model, jadi keyakinannya sedang, bukan tinggi.

Pada 144 dari 222 entri dengan jumlah kata tidak cocok, dua model Lontara sepakat satu sama lain tentang jumlah kata, tetapi jumlahnya berbeda satu dari bacaan Latin (88 kurang satu, 49 lebih satu). Daftar Latin atau daftar Lontara salah di situ, dan itu tidak bisa diputuskan otomatis.

Untuk 674 potongan yang masih bermasalah, tahap berikutnya adalah verifikator Opus dengan permintaan berpasangan (Latin dan Lontara per kata), diperkirakan sekitar $44 (ekstrapolasi dari satu potongan probe). Ini belum dijalankan, menunggu persetujuan.

## Batas dan yang tidak diklaim

- **Kesepakatan bukan akurasi.** Dua model bisa membuat kesalahan yang sama. Kata yang kabur pada cetakan (misalnya "boe?iroe") membuat model berbeda atau ragu, dan itu justru yang ditandai `check`.
- Perbandingan dengan pembacaan manusia baru pada satu kolom, dan pembaca manusia itu (pilot manual) juga sebuah model. Angka akurasi yang sebenarnya hanya bisa diklaim setelah audit sampel oleh orang terhadap gambar.
- Diakritik dipertahankan sebagaimana dibaca model, tetapi tidak konsisten antar model. Perbandingan memakai huruf dasar. Pembedaan e dan é tidak boleh dianggap andal dari data ini.
- Lontara tidak dibaca. Entri tanpa mesin ortografi belum bisa diverifikasi terhadap aksara pada gambar.
- Halaman 209 ke atas (penjelasan gambar, daftar alfabetis, koreksi) tidak termasuk.
- Kunci API ada di `credentials/` dan tidak pernah masuk berkas keluaran atau log.

## Verifikator Opus untuk Lontara (2026-11-26)

Opus 5.5 membaca ulang 674 potongan yang bermasalah (hanya Lontara). 645 terbaca, 29 tetap gagal (balasan kosong atau JSON rusak berulang). Biaya sekitar $41.

| Status Lontara per bacaan | Sebelum | Sesudah |
|---|---|---|
| agree | 14025 | 14025 |
| resolved (Opus memilih salah satu, keyakinan tinggi) | 0 | 1158 |
| resolved_by_latin (keyakinan sedang) | 1827 | 1035 |
| unresolved | 524 | 158 |
| one_model | 394 | 394 |
| missing (jumlah kata tidak cocok) | 1990 | 1990 |

Opus tidak memperbaiki 222 entri yang jumlah kata Lontara-nya berbeda dari bacaan Latin, karena pembacaan hanya-Lontara tidak bisa dipasangkan per kata. Itu butuh permintaan berpasangan Latin dan Lontara, belum dikerjakan. Pilihan Opus adalah pemilihan di antara dua string model lain, bukan bukti akurasi; akurasi hanya diukur lewat audit manusia.
