<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/id-dark.svg">
  <img src="../../images/readme/id-light.svg" width="100%" alt="TabSpace — Tab untuk aplikasi Windows Anda.">
</picture></p>

<p align="center"><strong>Satukan berbagai aplikasi dalam satu bilah tab, bagi tampilan, dan pindahkan jendela sekaligus.</strong><br>
Gratis dan sumber terbuka · Windows 11 x64 · Tanpa hak administrator, akun, atau telemetri.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/id-exe.svg" alt="Unduh penginstal (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/id-zip.svg" alt="Unduh versi portabel (.zip)"></a>
</p>

<p align="center"><strong>Versi alfa · Berkas tanpa tanda tangan digital</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Catatan rilis (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#persyaratan"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Ditulis dalam Rust"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
Suka TabSpace? Dukung pengembangannya dengan memberi bintang di GitHub.</p>

---

<p align="center"><a href="#fitur-tabspace">Fitur</a> · <a href="#unduh-tabspace">Unduh</a> · <a href="QUICKSTART.md">Panduan cepat</a> · <a href="USER_GUIDE.md">Panduan pengguna</a> · <a href="KNOWN-ISSUES.md">Masalah yang diketahui</a> · <a href="#bacaan-lanjutan">Semua panduan</a></p>

<details>
<summary>🌐 Baca dalam 21 bahasa</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · Bahasa Indonesia · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Tonton demo lengkap — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Tonton demo lengkap</strong></a> · <em>Presentasi animasi dengan suara.</em></p>

Sepuluh jendela terbuka, tetapi yang di depan selalu saja jendela yang salah. TabSpace menyatukan jendela yang sering Anda gunakan bersama dalam satu bilah tab, **meski berasal dari aplikasi yang berbeda**. Anda bisa memindahkan editor, terminal, dan dokumentasinya sekaligus, mengubah ukurannya bersama-sama, atau membawanya ke ruang lain. Cari jendela berdasarkan nama atau lihat semuanya di satu layar.

- **Jendela tetap berfungsi seperti biasa.** TabSpace tidak menyisipkan kode ke jendela, tidak mengaitkan diri ke program lain, dan tidak berjalan dengan hak administrator. Saat Anda keluar, semua jendela kembali ke tempat semula.
- **Ringan.** Satu program Rust berukuran 2 MB, memakai sekitar 7 MB memori privat untuk satu grup. Saat tidak digunakan, tidak ada aktivitas yang terukur. [Lihat angkanya](#penggunaan-sumber-daya).
- **Semua tetap di komputer Anda.** Tidak memerlukan hak administrator atau akun. Tidak ada kode jaringan maupun telemetri. Versi portabel tidak memerlukan instalasi.

> **Versi alfa.** Baru diuji di satu komputer. Pelajari dulu cara keluar. Tekan **`Ctrl+Alt+Shift+Q`** untuk mengembalikan semua jendela ke tempat semula dan keluar dari TabSpace.
> Setelah itu, baca [masalah yang diketahui](KNOWN-ISSUES.md).

## Unduh TabSpace

Anda memerlukan Windows 11 64-bit. Tidak perlu hak administrator atau komponen tambahan.

Di [halaman rilis](https://github.com/V1rg1lee/TabSpace/releases), unduh salah satu dari dua berkas berikut. Isi programnya sama.

- **Penginstal** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe` menginstal TabSpace hanya untuk Anda. Anda dapat memilih pintasan dan opsi lain, memperbarui tanpa kehilangan pengaturan, serta menghapus instalasi hingga tuntas.
- **Versi portabel** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`. Ekstrak ke folder milik Anda lalu jalankan `tabspace.exe`.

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

Lihat dua hingga delapan tab dari satu grup sekaligus, berdampingan, bertumpuk atas-bawah, atau dalam panel di dalam panel. Seret garis pemisah untuk mengubah ukuran panel. Seluruh grup tetap dapat dipindahkan sekaligus. [Tampilan terbagi](../../LAYOUTS.md)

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

Baca angka ini dengan hati-hati. Pengukuran dilakukan pada versi lama. Versi 0.6.1-alpha.5 [hanya dibandingkan dengan versi sebelumnya](../../BENCHMARKS.md#security-and-performance-work-061-alpha5), dengan layar lain (6,9 MB, waktu hingga tampilan berubah 62,1 ms). [WindowTabs](https://github.com/leafOfTree/WindowTabs) memiliki fitur yang tidak tersedia di TabSpace. Penggunaan memorinya mencakup runtime .NET. Hasilnya akan berbeda di komputer lain. [Metode dan hasil lengkap](../../BENCHMARKS.md)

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

[Bintang di GitHub juga membantu orang lain menemukan TabSpace.](https://github.com/V1rg1lee/TabSpace)

[Laporkan masalah atau sampaikan ide](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Kontribusi, kompilasi, dan pengujian](../../../CONTRIBUTING.md) · [Laporkan masalah keamanan](../../../SECURITY.md)

**Bantu menerjemahkan.** Antarmuka aslinya ditulis dalam bahasa Inggris. Untuk menambahkan bahasa, cukup tambahkan satu berkas teks tanpa perlu mengompilasi ulang. [Cara menerjemahkan](../../../TRANSLATING.md)

## Lisensi

Lisensi [MIT](../../../LICENSE) membebaskan Anda untuk menggunakan, mengubah, dan membagikan program dengan tetap menyertakan pemberitahuan hak cipta. Tidak ada jaminan. Lihat [pemberitahuan](../../../THIRD-PARTY-NOTICES.txt) untuk komponen pihak ketiga dalam berkas yang dapat dijalankan.
