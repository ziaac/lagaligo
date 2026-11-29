# Pilot ekstraksi kamus (satu kolom)

Berkas `kb_0135_L.pilot.jsonl` adalah hasil membaca satu kolom (halaman PDF 135, kolom kiri, halaman cetak 1047) oleh asisten koding, untuk mengukur kerja dan kualitas sebelum memutuskan cara menjalankan 268 halaman.

Yang dicatat per entri: lema Belanda, catatan Belanda, dan daftar bacaan (bentuk Latin, nomor varian).

Batas yang harus diketahui:
- **Belum diverifikasi.** Status semua baris `pilot_unverified`. Akurasi belum diukur karena belum ada himpunan emas.
- **Diakritik tidak dipertahankan.** Tanda di atas huruf (â, å, ô, ñg dan sebagainya) disederhanakan menjadi huruf dasar. Cetakan lama itu kabur dan pembacaan tanda tidak bisa dibuktikan. Untuk keperluan memetakan ke Lontara, perbedaan konsonan lebih penting daripada diakritik vokal, tetapi pembedaan e dan é akan hilang.
- **Ejaan Belanda lama dipertahankan** (oe untuk u, dj untuk j, tj untuk c).
- Bacaan yang meragukan pada cetakan: `boenroe`, `poengo`, `tasabbe`, `oewae`, `anjtjoeroe`.
- Aksara Lontara pada kamus tidak ditranskripsi. Untuk aplikasi, Lontara akan dihasilkan dari bacaan Latin oleh mesin ortografi, dan gambar kamus tetap menjadi bukti.

Volume yang terukur dari pilot ini: satu kolom berisi 22 entri dan sekitar 40 bacaan. Dengan sekitar 530 kolom, seluruh kamus berkisar ribuan entri.
