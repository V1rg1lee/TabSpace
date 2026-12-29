<!-- Translation of README.md, version 4128d425d43a. The English page prevails. -->
<p align="center"><img src="../../../assets/tabspace.svg" alt="Logo TabSpace" width="104"></p>

<h1 align="center">TabSpace</h1>

<p align="center"><b>Rapikan desktop Windows Anda.</b><br>
Tab lintas aplikasi, tampilan terbagi, Mission Control, dan ruang tersendiri untuk tiap layar dalam satu program ringan yang berjalan langsung di Windows.</p>

<p align="center"><a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.1"><img alt="Unduh TabSpace 0.6.1-alpha.1" src="https://img.shields.io/badge/Download-v0.6.1--alpha.1-brightgreen?style=for-the-badge"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img alt="Beri bintang untuk TabSpace di GitHub" src="https://img.shields.io/badge/Star-on%20GitHub-4257C9?style=for-the-badge&amp;logo=github"></a></p>

<p align="center">
<a href="QUICKSTART.md#persyaratan"><img alt="Windows 11 64-bit" src="https://img.shields.io/badge/Windows%2011-x64-4257C9"></a>
<a href="../../../ARCHITECTURE.md"><img alt="Ditulis dalam Rust" src="https://img.shields.io/badge/Rust-native-4257C9"></a>
<a href="../../../LICENSE"><img alt="Lisensi MIT" src="https://img.shields.io/badge/license-MIT-2F6F7E"></a>
<a href="KNOWN-ISSUES.md"><img alt="Versi alfa" src="https://img.shields.io/badge/state-alpha-B3541E"></a>
</p>

<p align="center">
<a href="#unduh-tabspace"><b>Unduh</b></a> · <a href="QUICKSTART.md"><b>Panduan cepat</b></a> · <a href="USER_GUIDE.md"><b>Panduan pengguna</b></a> · <a href="KNOWN-ISSUES.md">Masalah yang diketahui</a> · <a href="#bacaan-lanjutan">Semua panduan</a>
</p>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · Bahasa Indonesia · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a></p>
<!-- end of the languages -->

![Demo menyeret terminal ke grup agar menjadi tab, menampilkan dua tab berdampingan, menyeret jendela ke ruang lain di Mission Control, beralih ruang secara terpisah di dua layar, memutar video layar penuh di ruang tersendiri, dan memulihkan ruang kerja dari palet perintah](../../images/tabspace.gif)

*TabSpace berjalan di dua layar dengan kecepatan sebenarnya. [Tonton videonya](../../images/tabspace.mp4).*

Sepuluh jendela terbuka, tetapi yang di depan selalu saja jendela yang salah. TabSpace menyatukan jendela yang sering Anda gunakan bersama dalam satu bilah tab, **meski berasal dari aplikasi yang berbeda**. Anda bisa memindahkan editor, terminal, dan dokumentasinya sekaligus, mengubah ukurannya bersama-sama, atau membawanya ke ruang lain. Cari jendela berdasarkan nama atau lihat semuanya di satu layar.

- **Jendela tetap berfungsi seperti biasa.** TabSpace tidak menyisipkan kode ke jendela, tidak mengaitkan diri ke program lain, dan tidak berjalan dengan hak administrator. Saat Anda keluar, semua jendela kembali ke tempat semula.
- **Ringan.** Satu program Rust berukuran 2 MB, memakai sekitar 7 MB memori privat untuk satu grup. Saat tidak digunakan, tidak ada aktivitas yang terukur. [Lihat angkanya](#penggunaan-sumber-daya).
- **Semua tetap di komputer Anda.** Tidak memerlukan hak administrator atau akun. Tidak ada kode jaringan maupun telemetri. Versi portabel tidak memerlukan instalasi.

> **Versi alfa.** Baru diuji di satu komputer. Pelajari dulu cara keluar. Tekan **`Ctrl+Alt+Shift+Q`** untuk mengembalikan semua jendela ke tempat semula dan keluar dari TabSpace.
> Setelah itu, baca [masalah yang diketahui](KNOWN-ISSUES.md).

## Unduh TabSpace

Anda memerlukan Windows 11 64-bit. Tidak perlu hak administrator atau komponen tambahan.

Di [halaman rilis](https://github.com/V1rg1lee/TabSpace/releases), unduh salah satu dari dua berkas berikut. Isi programnya sama.

- **Penginstal** `TabSpace-<version>-win-x64-setup.exe` menginstal TabSpace hanya untuk Anda. Anda dapat memilih pintasan dan opsi lain, memperbarui tanpa kehilangan pengaturan, serta menghapus instalasi hingga tuntas.
- **Versi portabel** `TabSpace-<version>-win-x64-portable.zip`. Ekstrak ke folder milik Anda lalu jalankan `tabspace.exe`.

Kedua berkas belum ditandatangani secara digital sehingga Windows mungkin memperingatkan bahwa penerbitnya tidak dikenal. [Panduan cepat](QUICKSTART.md) menjelaskan setiap langkah, termasuk cara memeriksa berkas. [Memilih versi, memperbarui, dan menghapus instalasi](INSTALL.md)

**Dari kode sumber.** Setelah menyiapkan Git, Rust 1.88 atau yang lebih baru, dan alat C++ Visual Studio, jalankan perintah berikut:

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Ikon akan muncul di dekat jam.

## Fitur TabSpace

### Tab lintas aplikasi

Tekan `Ctrl+Alt+G` untuk menyatukan jendela dalam satu bilah. Letakkan jendela di bilah untuk menambahkannya, atau seret tab keluar untuk memisahkannya. Anda dapat menyematkan, menamai, mewarnai, dan mengurutkan tab. Arahkan penunjuk ke tab untuk melihat pratinjau atau pilih beberapa tab untuk memindahkannya sekaligus. Aplikasi yang berjalan dengan hak administrator dikecualikan. [Tab](../../TABS.md)

![Terminal diletakkan di bilah grup yang berisi editor dan riwayat. Kartu kecil menunjukkan posisi tujuannya](../../images/real-tabs.png)

### Tampilan terbagi

Lihat dua hingga empat tab dari satu grup sekaligus, berjajar mendatar atau tersusun dari atas ke bawah. Seret garis pemisah untuk mengubah ukuran panel. Seluruh grup tetap dapat dipindahkan sekaligus. [Tampilan terbagi](../../LAYOUTS.md)

![Editor dan terminal berdampingan di bawah satu bilah tab](../../images/real-split.png)

### Mission Control

Tekan `Ctrl+Alt+M` untuk melihat semua ruang, grup, dan jendela di satu layar dengan pratinjau langsung. Ketik untuk mencari atau seret grup ke ruang lain. [Fitur Mission Control](USER_GUIDE.md#mission-control)

| Semua di satu layar | Dari satu ruang ke ruang lain |
|---|---|
| ![Mission Control dengan ruang di bagian atas serta grup dan jendela di bawahnya](../../images/real-mission.png) | ![Jendela diseret ke ruang lain dengan kartu kecil yang menunjukkan tujuannya](../../images/real-mission-drag.png) |

### Ruang tersendiri untuk tiap layar

Windows mengganti desktop di semua layar sekaligus. Dengan opsi ini, **satu layar dapat beralih ruang sementara layar lain tetap di ruangnya**. Fitur eksperimental ini secara default dinonaktifkan. [Panduan dan batasan](../../SCREEN-SPACES.md)

![Layar utama beralih ke ruang “Research”, layar kedua tidak berubah](../../images/real-screens.png)

|  | Desktop Windows | Ruang per layar |
|---|---|---|
| Dibuat oleh | Windows. TabSpace memindahkan grup antardesktop | TabSpace, sebagai tambahan untuk desktop Windows |
| Peralihan | Semua layar sekaligus | Satu layar saja atau semuanya jika ditautkan |
| Cara beralih | Usap dengan empat jari, `Win+Ctrl+arrows`, Tampilan Tugas | Mission Control, palet perintah, pintasan, atau gestur pilihan Anda |
| Bilah tugas dan Alt+Tab Windows | Menampilkan jendela di desktop saat ini | Menampilkan semua jendela. Pilih jendela untuk beralih ke ruangnya |

### Ruang kerja

Beri nama dan simpan grup, posisi, serta tata letak suatu proyek untuk dipulihkan di lain waktu. TabSpace menampilkan pratinjau sebelum memindahkan jendela. Aplikasi yang belum terbuka hanya dijalankan atas permintaan Anda. Tidak ada yang ditutup dan Anda dapat mengurungkan pemulihan. [Ruang kerja](../../WORKSPACES.md)

![Pratinjau hasil pemulihan sebelum jendela berpindah](../../images/real-workspace.png)

### Kendalikan semuanya dari keyboard

Gunakan `Ctrl+Alt+P` untuk mencari perintah, tab, grup, ruang, dan ruang kerja berdasarkan nama. Tekan `Ctrl+Alt+S` untuk beralih antargrup dan jendela. Semua pintasan dapat diubah. Untuk skrip, gunakan [baris perintah](../../CLI.md). [Perintah](../../COMMANDS.md)

| Palet perintah | Pintasan |
|---|---|
| ![Palet perintah menampilkan ruang kerja tersimpan yang ditemukan berdasarkan nama](../../images/real-palette.png) | ![Halaman untuk mengubah semua pintasan](../../images/shortcuts-light.png) |

### Fitur opsional

Semua fitur berikut awalnya nonaktif. Masing-masing memiliki tombol untuk kembali ke pengaturan semula.

- **`Alt+Tab` per grup** dan **satu tombol bilah tugas per grup**. [Panduan](../../INTEGRATION.md)
- **Sudut dan tepi layar, gestur mouse**. [Kontrol input](../../INPUTS.md), [panel sentuh](../../GESTURES.md)
- **Aturan** untuk jendela baru, misalnya “Masukkan terminal ke grup *Development*”. [Aturan](../../WORKSPACES.md)
- **Ruang tersendiri untuk aplikasi layar penuh**, dirancang juga untuk mesin virtual. **Belum diuji dengan mesin virtual sungguhan**, baru disimulasikan. [Perincian](../../VIRTUAL-MACHINES.md)

## Empat istilah

|  |  |
|---|---|
| **Tab** | Representasi satu jendela pada bilah tab |
| **Grup** | Sekumpulan jendela yang berbagi satu bilah dan berpindah bersama |
| **Ruang** | Tempat grup dan jendela berada, yaitu desktop Windows atau [ruang di satu layar](../../SCREEN-SPACES.md) |
| **Ruang kerja** | Berkas berisi susunan yang Anda simpan dengan nama tertentu untuk dipulihkan nanti. Jendela tetap berada di ruang masing-masing |

## Jika terjadi masalah

Untuk menampilkan satu tab, TabSpace menempatkan jendela lain dalam grup **tepat di luar area layar**. Jendela tersebut tidak ditutup, diminimalkan, atau disembunyikan. Itulah sebabnya Anda perlu tahu cara mengembalikannya.

|  |  |
|---|---|
| Anda keluar atau menekan `Ctrl+Alt+Shift+Q` | Semua jendela kembali |
| TabSpace berhenti tiba-tiba | Proses kedua, yaitu proses pengawas, mengembalikan jendela dalam beberapa detik |
| Keduanya berhenti pada saat yang sama | Jendela dapat tetap berada di luar layar **hingga** Anda mengeklik dua kali `restore-windows.cmd` atau menjalankan kembali TabSpace |

Semua situasi ini diuji di satu komputer dengan jendela yang dibuat khusus untuk pengujian. Tidak ada program yang bisa menjamin lebih dari itu. Simpan pekerjaan Anda seperti biasa. [Langkah pemulihan](RECOVERY.md)

## Penggunaan sumber daya

Satu grup berisi tiga jendela di satu komputer, 28 Desember 2026. Tiap program dijalankan dua kali secara bergantian.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Memori privat | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Dari klik tab hingga jendela aktif, median | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Dari klik tab hingga tampilan layar berubah, median | 45,7 / 45,7 ms | 177 / 175 ms |
| Jarak antarpanel saat tampilan terbagi digeser lewat bilah judul salah satu panel, persentil ke-95 | 22 / 22 px | **14 / 14 px** |

Baca angka ini dengan hati-hati. Pengukuran dilakukan pada versi lama. Versi 0.6.1-alpha.1 [hanya dibandingkan dengan 0.6.0](../../BENCHMARKS.md#languages-061-alpha1) (7,0 MB, waktu hingga tampilan berubah 47,5 dan 48,3 ms). [WindowTabs](https://github.com/leafOfTree/WindowTabs) memiliki fitur yang tidak tersedia di TabSpace. Penggunaan memorinya mencakup runtime .NET. Hasilnya akan berbeda di komputer lain. [Metode dan hasil lengkap](../../BENCHMARKS.md)

## Bacaan lanjutan

| Penggunaan |  |
|---|---|
| Mulai | [Panduan cepat](QUICKSTART.md) · [Instalasi, pembaruan, dan penghapusan](INSTALL.md) · [Panduan pengguna](USER_GUIDE.md) · [Pemulihan](RECOVERY.md) · [Masalah yang diketahui](KNOWN-ISSUES.md) |
| Penataan | [Tab](../../TABS.md) · [Tampilan terbagi](../../LAYOUTS.md) · [Ruang kerja dan aturan](../../WORKSPACES.md) · [Ruang per layar](../../SCREEN-SPACES.md) · [Mesin virtual](../../VIRTUAL-MACHINES.md) |
| Kontrol | [Perintah](../../COMMANDS.md) · [Pintasan, sudut, dan tepi](../../INPUTS.md) · [Panel sentuh](../../GESTURES.md) · [Pengalih, Alt+Tab, dan bilah tugas](../../INTEGRATION.md) · [Baris perintah](../../CLI.md) |

| Tentang proyek |  |
|---|---|
| Kondisi terkini | [Status](../../STATUS.md) · [Kompatibilitas](../../COMPATIBILITY.md) · [Pengukuran](../../BENCHMARKS.md) · [Siap untuk versi alfa?](../../READINESS.md) |
| Cara kerja | [Arsitektur](../../../ARCHITECTURE.md) · [Format ruang kerja](../../PROFILES.md) |
| Perkembangan | [Peta jalan](../../../ROADMAP.md) · [Riwayat perubahan](../../../CHANGELOG.md) |

## Ikut berkontribusi

[Laporkan masalah atau sampaikan ide](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Kontribusi, kompilasi, dan pengujian](../../../CONTRIBUTING.md) · [Laporkan masalah keamanan](../../../SECURITY.md)

**Bantu menerjemahkan.** Antarmuka aslinya ditulis dalam bahasa Inggris. Untuk menambahkan bahasa, cukup tambahkan satu berkas teks tanpa perlu mengompilasi ulang. [Cara menerjemahkan](../../../TRANSLATING.md)

## Lisensi

Lisensi [MIT](../../../LICENSE) membebaskan Anda untuk menggunakan, mengubah, dan membagikan program dengan tetap menyertakan pemberitahuan hak cipta. Tidak ada jaminan. Lihat [pemberitahuan](../../../THIRD-PARTY-NOTICES.txt) untuk komponen pihak ketiga dalam berkas yang dapat dijalankan.
