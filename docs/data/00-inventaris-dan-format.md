# Inventaris data, format gambar, dan cara konversi

Sumber mentah ada di `E:\pre-project\lagaligo` (hanya dibaca, tidak diubah). Hasil konversi ditulis ke `E:\pre-project\lagaligo-processed`. Keduanya di luar repositori.

## 1. Isi sumber (diperiksa langsung dari berkas)

| Berkas | Halaman PDF | Halaman naskah | Ukuran |
|---|---|---|---|
| La Galigo - Part 1 | 197 | 196 | 321 MB |
| La Galigo - Part 2 | 205 | 204 | 327 MB |
| La Galigo - Part 3 | 241 | 240 | 367 MB |
| La Galigo - Part 4 | 292 | 291 | 414 MB |
| La Galigo - Part 5 | 255 | 254 | 359 MB |
| La Galigo - Part 6 | 255 | 254 | 357 MB |
| La Galigo - Part 7 | 251 | 250 | 364 MB |
| La Galigo - Part 8 | 227 | 226 | 329 MB |
| La Galigo - Part 9 | 221 | 220 | 330 MB |
| La Galigo - Part 10 | 223 | 222 | 323 MB |
| La Galigo - Part 11 | 395 | 394 | 616 MB |
| La Galigo - Part 12 | 243 | 242 | 362 MB |
| **Jumlah naskah** | 3.005 | **2.993** | sekitar 4,4 GB |
| kamus-bugis-belanda.pdf | 268 | 268 | 52 MB |

Fakta teknis naskah:
- PDF dibuat oleh pdiiif v0.2.8 dari IIIF Leiden. Halaman 1 adalah sampul (teks metadata), halaman berikutnya masing-masing satu gambar JPEG, sekitar 3000 x 4400 piksel, 1,4 sampai 2,4 MB.
- Tulisan tangan, rapi dan teratur. Contoh halaman PDF 101 pada Part 2 memuat nomor folio pensil "94", jadi nomor folio di kertas tidak sama dengan nomor urut pindaian.
- Teks sampul mengandung karakter rusak (misalnya "Wé" terbaca sebagai tanda tanya). Jangan dijadikan sumber metadata. Pakai IIIF manifest Leiden.
- Tidak ada transkripsi digital sama sekali.

Fakta teknis kamus:
- Tidak ada lapisan teks. Formatnya pindaian berlapis (DaVince, 2006), jadi tiap halaman harus dirender, tidak bisa diekstrak sebagai satu gambar.
- Isi halaman: lema Belanda, kata dalam aksara Lontara cetak, lalu bacaan Latin dalam kurung dengan tanda diakritik dan penomoran varian ("N°. 2"). Dua kolom per halaman.
- Identitas (dari halaman judul PDF halaman 1): "Boegineesch-Hollandsch Woordenboek, met Hollandsch-Boeginesche Woordenlijst, en Verklaring van een ... Ethnographischen Atlas", B. F. Matthes, 's-Gravenhage, 1874, dengan stempel Koninklijk Instituut voor Taal-, Land- en Volkenkunde. PDF ini memuat bagian belakang buku itu, bukan seluruhnya.
- Nomor halaman cetak = nomor halaman PDF + 912 (terukur di halaman PDF 20, 135, 200, 268). Isi per rentang halaman PDF, dari pemeriksaan visual: 1 judul, 2 sampai 208 daftar Belanda ke Bugis berkolom dua (halaman 2 adalah halaman "Register ... A", halaman cetak 915 dimulai di halaman PDF 3), 209 sampai 250 penjelasan gambar atau "platen" (sebagian selebar halaman penuh), 251 sampai 257 daftar alfabetis, 258 sampai 268 koreksi dan tambahan. Cakupan huruf dan keterbacaan seluruh halaman belum diperiksa. Lihat bagian 6.

## 2. Keputusan format

| Lapisan | Format | Alasan |
|---|---|---|
| Master naskah | JPEG asli, diekstrak bit-persis dari PDF | Tanpa penurunan kualitas, tanpa pembengkakan ukuran, bisa dibuktikan dengan sha256 di manifest |
| Salinan web naskah | WebP lossy, sisi panjang 2048 px, kualitas 82 | Didukung semua browser utama, Pillow mendukung langsung, dipakai untuk tampilan aplikasi |
| Miniatur naskah | WebP lossy, sisi panjang 480 px | Daftar halaman dan alat pelabelan |
| Master kamus | WebP lossless, 300 dpi, abu-abu | Hasil render (tidak ada gambar halaman untuk diekstrak), dipakai untuk OCR |
| Miniatur kamus | WebP lossy, sisi panjang 480 px | Pratinjau |

JXL dan AVIF tidak dipilih. JXL butuh plugin tambahan di Pillow dan dukungan browsernya belum saya verifikasi. AVIF lambat dienkode. Karena master tetap disimpan, format lain bisa dibuat belakangan tanpa kehilangan apa pun.

Perkiraan ukuran dari sampel 16 halaman naskah dan 8 halaman kamus (bukan pengukuran penuh): master naskah sekitar 4,3 GB, salinan web sekitar 0,7 GB, miniatur sekitar 0,05 GB, kamus sekitar 0,1 GB. Total sekitar 5,2 GB. Ruang kosong di E: saat diperiksa: 37 GB.

## 3. Penamaan dan tata letak

```
lagaligo-processed/
  manuscript/
    master/part02/lg02_0101.jpg
    web/part02/lg02_0101.webp
    thumb/part02/lg02_0101.webp
  dictionary/
    master/kb_0135.webp
    thumb/kb_0135.webp
  meta/part02.cover.txt
  manifest/pages.jsonl
  manifest/sources.json
  logs/convert-YYYYmmdd-HHMMSS.log
```

- Naskah: `lg{bagian 2 digit}_{halaman 4 digit}`. Halaman dihitung dari 1 setelah sampul (halaman PDF 2 menjadi 0001). Ini nomor urut pindaian, bukan folio pensil.
- Kamus: `kb_{halaman PDF 4 digit}`.
- Turunan satu halaman selalu memakai nama dasar yang sama di folder berbeda, jadi pemetaannya mekanis.
- `manifest/pages.jsonl`: satu objek per halaman (id, bagian, halaman, berkas sumber dan halaman PDF, jalur berkas, lebar, tinggi, ukuran, sha256 master, status, catatan).
- `manifest/sources.json`: jumlah yang diharapkan dibandingkan yang dihasilkan per sumber.

## 4. Cara menjalankan

Pasang dependensi:

```powershell
pip install -r scripts\data-prep\requirements.txt
```

Uji kecil dulu (keluaran ke folder uji, bukan ke folder hasil):

```powershell
python scripts\data-prep\convert_pdfs.py --parts 2 --limit 8 --out E:\pre-project\lagaligo-test
```

Konversi penuh:

```powershell
python scripts\data-prep\convert_pdfs.py
```

Periksa berkas terhadap manifest (keberadaan, hash master, berkas kosong):

```powershell
python scripts\data-prep\convert_pdfs.py --verify
```

Opsi yang berguna: `--parts 2,5,7`, `--no-dict`, `--no-manuscript`, `--workers N`, `--force`, `--web-edge`, `--dict-dpi`.

Waktu pada uji: 24 halaman selesai dalam 10 detik dengan 6 proses, termasuk waktu mulai. Waktu untuk 3.000 halaman penuh belum diukur.

## 5. Sifat skrip

- Aman diulang: halaman yang sudah jadi dikenali dan dilewati. Jalan ulang pada uji selesai dalam 2 detik.
- Tidak ada kegagalan yang diam. Halaman gagal dicatat dengan alasan, proses lanjut, kode keluar 1, dan sumbernya ditandai tidak lengkap di `sources.json`.
- Tulis atomik (berkas sementara lalu diganti), jadi proses yang terputus tidak meninggalkan berkas setengah jadi.
- `--verify` hanya memeriksa berkas terhadap manifest. Isi gambar tidak dinilai.

## 6. Hal yang masih terbuka

1. Cakupan kamus. Rentang halaman PDF sudah dipetakan (bagian 1), tetapi rentang huruf pada halaman 2 sampai 208 (dari "Aal" di halaman 2) sampai akhir daftar belum dicatat.
2. Sumber dan syarat pakai kamus. Isi tabel ini dari halaman tempat Anda mengunduhnya:

| Isian | Nilai |
|---|---|
| URL sumber | (isi) |
| Judul dan tahun terbit asli | (isi) |
| Pernyataan hak atau lisensi pindaian | (isi) |
| Tanggal unduh | (isi) |

3. Klaim bahwa kamus disusun berdasarkan naskah ini berasal dari Anda dan belum saya verifikasi. Jangan ditulis sebagai fakta di README atau video sebelum ada sumber yang bisa dikutip. Ukur saja secara empiris nanti: berapa persen kata dari sampel transkripsi naskah yang ditemukan di kamus.

## 7. Repositori dan pengungkapan

- Berkas PDF dan gambar hasil konversi tidak masuk repositori publik. Yang masuk: skrip, dokumen, manifest, dan beberapa gambar contoh kecil dengan kredit "Leiden University Libraries, NBG-Boeg 188".
- Karena aturan lomba mewajibkan semua pekerjaan dibuat selama periode kiriman dan mengharuskan pengungkapan materi yang sudah ada, tulis di README bahwa naskah dan kamus adalah data pihak ketiga yang diunduh dari sumber resminya, beserta tabel sumber di atas.
