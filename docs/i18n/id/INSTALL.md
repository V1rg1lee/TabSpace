<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Instalasi, pembaruan, dan penghapusan

Kedua versi berisi dua program yang sama dan berjalan di Windows 11 64-bit tanpa hak administrator.

|  | Penginstal | Versi portabel |
|---|---|---|
| Berkas | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Untuk | Sebagian besar pengguna | Flashdisk USB, uji coba, atau komputer yang tidak mengizinkan instalasi |
| Lokasi | `%LocalAppData%\Programs\TabSpace` atau folder pilihan Anda | Folder tempat Anda mengekstrak arsip |
| Pintasan dan mulai bersama Windows | Pilih saat instalasi | Atur mulai bersama Windows di **Pengaturan** > **Umum** TabSpace |
| Pengaturan | Di folder `state` di samping program | Sama seperti versi terinstal |
| Pembaruan | Jalankan penginstal versi baru | Ganti berkas program, pertahankan `state` |
| Penghapusan | **Pengaturan > Aplikasi > Aplikasi yang diinstal** | Hapus folder |

Keduanya belum ditandatangani secara digital. Windows mungkin memperingatkan bahwa penerbitnya tidak dikenal. [Cara mengatasinya](QUICKSTART.md#2-jalankan). Jangan nonaktifkan perlindungan Windows untuk menjalankan TabSpace.

## Penginstal

Pilih bahasa penginstal terlebih dahulu. Anda akan memilih bahasa TabSpace pada tahap berikutnya.

Pilih folder lalu tentukan konfigurasi awal.

- **Standar (disarankan)**. Tab, tampilan terbagi, Mission Control, dan pintasan. `Alt+Tab` dan bilah tugas tetap berfungsi seperti biasa di Windows.
- **Lanjutan**. Selain fitur standar, `Alt+Tab` menampilkan grup dan tiap grup memiliki satu tombol di bilah tugas.

![Halaman penginstal untuk memilih konfigurasi awal](../../images/installer.png)

Di halaman berikutnya, Anda dapat memilih tiap opsi secara terpisah, yaitu pintasan, mulai bersama Windows, `Alt+Tab`, bilah tugas, dan fitur eksperimental [Ruang per layar](../../SCREEN-SPACES.md) yang nonaktif dalam kedua konfigurasi. Semua opsi dapat diubah nanti di **Pengaturan** TabSpace. Opsi [Ruang tersendiri untuk aplikasi layar penuh](../../SCREEN-SPACES.md) tidak ditampilkan di sini karena Anda perlu memilih daftar aplikasi di TabSpace.

Penginstal tidak menambahkan layanan atau driver, tidak menginstal apa pun untuk pengguna lain di komputer ini, dan tidak mengharuskan Anda memulai ulang komputer.

## Pembaruan

Jalankan penginstal versi baru. Folder, pengaturan, grup, ruang kerja, bahasa, dan opsi dipertahankan tanpa ditanyakan lagi. Hanya bahasa penginstal yang perlu dipilih setiap kali.

Jika TabSpace sedang berjalan, semua jendela akan dikembalikan ke tempat semula lalu TabSpace keluar, sama seperti saat Anda menekan `Ctrl+Alt+Shift+Q`. Penginstal memeriksa keberhasilan proses ini. Jika gagal, **tidak ada perubahan**. Penginstal tidak pernah menutup paksa TabSpace. Grup akan dibentuk kembali saat TabSpace dijalankan lagi.

## Penghapusan

Buka **Pengaturan > Aplikasi > Aplikasi yang diinstal > TabSpace > Hapus instalan**. TabSpace mengembalikan semua jendela ke tempat semula lalu keluar. Jika masih ada kemungkinan jendela berada di luar layar, proses penghapusan berhenti dan berkas untuk memulihkan jendela tetap disimpan. Lihat [Pemulihan](RECOVERY.md).

Pengaturan, grup, dan ruang kerja tetap disimpan kecuali Anda meminta untuk menghapusnya. Jika Anda menginstal ulang di folder yang sama, semuanya akan tersedia kembali. Berkas yang tidak dibuat oleh TabSpace tidak pernah dihapus.

## Dua versi di satu komputer

Hanya satu salinan TabSpace yang dapat berjalan pada satu waktu, apa pun versinya. Menjalankan salinan kedua akan membuka daftar jendela yang dapat dikelompokkan di salinan pertama.

Penginstal membiarkan versi portabel beserta pengaturannya di tempat semula dan tidak akan menimpanya. Untuk memindahkan pengaturan, keluar dari TabSpace lalu salin **folder `state`** dari versi portabel ke folder versi terinstal. Aktifkan **Mulai bersama Windows** di versi yang ingin Anda gunakan. Windows memakai satu entri mulai otomatis untuk kedua versi.

## Instalasi tanpa interaksi

| Opsi penginstal | Fungsi |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Instal tanpa menampilkan jendela. Kode 0 berarti selesai, kode lain berarti tidak ada perubahan |
| `/DIR="C:\My folder"` | Folder tujuan |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Aktifkan hanya opsi ini saat instalasi pertama |
| `/LANG=en` | Bahasa |
| `/LOG="file"` | Catat tindakan yang dilakukan. Log memuat jalur berkas di komputer Anda |

Program penghapus instalasi `unins000.exe` di folder TabSpace juga menerima opsi pertama dan terakhir serta `/REMOVESETTINGS=yes`.
