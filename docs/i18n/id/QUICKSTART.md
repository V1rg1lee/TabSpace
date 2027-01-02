<!-- Translation of docs/QUICKSTART.md, version 34787ed9a89c. The English page prevails. -->
# Panduan cepat

Hanya perlu sepuluh menit untuk mengunduh TabSpace dan membuat grup pertama. Anda tidak perlu memahami pemrograman.

## Persyaratan

- **Windows 11 64-bit** dengan prosesor Intel atau AMD. Windows 10 dan ARM belum diuji.
- Tidak perlu apa pun lagi, termasuk hak administrator, paket Visual C++, atau akun.

TabSpace masih berupa **versi alfa yang baru diuji di satu komputer**. Simpan pekerjaan Anda sebelum mencoba dan baca [masalah yang diketahui](KNOWN-ISSUES.md).

## 1. Unduh

1. Buka [halaman rilis](https://github.com/V1rg1lee/TabSpace/releases). Proyek ini hanya menerbitkan berkas di sana. Unduh `SHA256SUMS.txt` dan salah satu dari dua berkas berikut. Keduanya berisi program yang sama.
   - `TabSpace-<version>-win-x64-setup.exe` adalah **penginstal** yang cocok untuk sebagian besar pengguna.
   - `TabSpace-<version>-win-x64-portable.zip` adalah **versi portabel** yang tidak memerlukan instalasi. [Pilih yang mana?](INSTALL.md)
2. **Periksa berkas.** Di folder unduhan, klik kanan area kosong > **Buka di Terminal**, lalu jalankan:

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   Hasilnya harus sesuai dengan nilai dalam `SHA256SUMS.txt` tanpa membedakan huruf besar dan kecil. Jika berbeda, hapus berkas yang diunduh.
3. Khusus versi portabel, klik kanan arsip > **Ekstrak Semua…** lalu pilih folder milik Anda, misalnya `Documents\TabSpace`. Hindari `Program Files` karena TabSpace menyimpan pengaturan di samping program.

## 2. Jalankan

- **Penginstal**. Klik dua kali dan ikuti petunjuknya. Jika ragu, pilih **Standar (disarankan)**. Semua opsi dapat diubah nanti.
- **Versi portabel**. Klik dua kali `tabspace.exe` di folder hasil ekstraksi.

Ikon muncul di dekat jam. Jika tersembunyi di balik panah `^`, seret ikon keluar agar selalu terlihat.

**Windows mungkin memperingatkan bahwa penerbitnya tidak dikenal** karena program ini belum ditandatangani secara digital. Jika hasil pemeriksaan di atas sesuai, pilih **Info selengkapnya**, lalu **Tetap jalankan**. Jika komputer memblokir program tanpa memberi pilihan karena Kontrol Aplikasi Cerdas atau kebijakan perusahaan, TabSpace tidak dapat dijalankan di komputer itu. Jangan nonaktifkan perlindungan Windows untuk menjalankannya.

## 3. Pelajari cara keluar

| Tujuan | Caranya |
|---|---|
| Kembalikan semua jendela dan keluar | Tekan **`Ctrl+Alt+Shift+Q`** atau pilih ikon > **Pulihkan semua dan keluar** |
| Lakukan hal yang sama jika tidak ada respons | Menu Mulai > **Pulihkan posisi jendela saya (TabSpace)** atau jalankan `restore-windows.cmd` di samping `tabspace.exe` |

Dalam kedua kasus, aplikasi Anda tetap terbuka. Lihat [Pemulihan](RECOVERY.md).

## 4. Buat grup

1. Buka dua atau tiga jendela, misalnya browser, folder, dan dokumen teks.
2. Tekan **`Ctrl+Alt+G`**. Pilih jendela dengan tombol panah dan Space, lalu tekan Enter.
3. Sebuah bilah muncul di atas jendela, dengan satu tab per jendela. Klik tab atau gunakan `Ctrl+Alt+→` dan `Ctrl+Alt+←`.

Seret bilah untuk memindahkan semua jendela grup sekaligus. Coba juga tindakan berikut.

| Tujuan | Caranya |
|---|---|
| Tambahkan jendela | Seret bilah judul jendela lalu lepaskan di bilah tab |
| Pisahkan jendela | Seret tab keluar dari bilah |
| Lihat dua jendela sekaligus | Seret tab ke atas jendelanya sendiri di dekat salah satu sisi. Tunggu hingga area itu berwarna biru, lalu lepaskan untuk membuka [tampilan terbagi](../../LAYOUTS.md) |
| Lihat opsi lain | Klik kanan tab |

![Terminal diletakkan di bilah grup. Kartu kecil menunjukkan posisi tujuannya](../../images/real-tabs.png)

## 5. Lihat semuanya

Tekan **`Ctrl+Alt+M`** untuk membuka Mission Control. Ruang berada di atas, grup dan jendelanya di bawah. Klik item untuk beralih ke sana, seret ke ruang lain, ketik untuk mencari, atau tekan `Escape` untuk menutup.

| Tombol |  |
|---|---|
| `Ctrl+Alt+P` | Palet perintah. Ketik tindakan yang ingin dilakukan |
| `Ctrl+Alt+S` | Pengalih. Daftar grup dan jendela, dimulai dari yang terakhir digunakan |

Untuk mengubah pintasan, pilih ikon > **Pengaturan** > **Pintasan keyboard**. Untuk mengganti bahasa, pilih ikon > **Pengaturan** > **Umum** > **Bahasa**.

## Fitur yang awalnya nonaktif

Di ikon > **Pengaturan**, Anda dapat mengaktifkan `Alt+Tab` per grup, satu tombol per grup di bilah tugas, sudut, tepi, dan gestur, aturan otomatis, ruang per layar, ruang untuk aplikasi layar penuh, serta mulai bersama Windows. [Fungsi dan batasan tiap fitur](KNOWN-ISSUES.md#awalnya-nonaktif)

## Hapus instalasi

- **Versi terinstal**. Buka **Pengaturan > Aplikasi > Aplikasi yang diinstal > TabSpace > Hapus instalan** di Windows. Anda akan ditanya apakah pengaturan juga akan dihapus.
- **Versi portabel**. Jika **Pengaturan** > **Umum** > **Mulai bersama Windows** aktif, nonaktifkan. Tekan `Ctrl+Alt+Shift+Q` untuk keluar, lalu hapus foldernya. Pengaturan dan ruang kerja ada di subfolder `state`. Simpan salinannya jika mungkin diperlukan lagi.

[Selengkapnya](INSTALL.md#penghapusan)

## Jika terjadi masalah

Baca [Pemulihan](RECOVERY.md) jika jendela hilang dari layar, lalu [laporkan masalah](https://github.com/V1rg1lee/TabSpace/issues/new/choose). Sebutkan tindakan terakhir, versi (di nama berkas), dan apa yang Anda lihat. Jangan kirim cuplikan layar pribadi atau judul dokumen.

Berikutnya: [Panduan pengguna](USER_GUIDE.md)
