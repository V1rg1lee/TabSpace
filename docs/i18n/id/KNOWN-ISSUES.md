<!-- Translation of docs/KNOWN-ISSUES.md, version 3b2412ed5cb5. The English page prevails. -->
# Masalah yang diketahui di 0.6.1-alpha.4

Versi alfa ini baru diuji di **satu komputer** (Windows 11 build 26300, dua layar dengan 120 dan 96 dpi) dan baru digunakan oleh beberapa orang. Ingat [cara keluar](RECOVERY.md) dan simpan pekerjaan Anda seperti biasa.

## Masalah yang mungkin terjadi

|  |  |
|---|---|
| Program belum ditandatangani secara digital | Penginstal dan TabSpace belum memiliki sertifikat. SmartScreen mungkin menampilkan peringatan saat pertama kali dijalankan dan Kontrol Aplikasi Cerdas dapat memblokir keduanya |
| Aplikasi yang berjalan dengan hak administrator | Windows tidak mengizinkan TabSpace memindahkan jendelanya sehingga aplikasi ini diabaikan |
| Penginstal | Diuji secara otomatis di komputer GitHub (Windows Server 2025, satu layar) dan secara manual oleh satu orang di Windows 11 |
| Windows 10, ARM, dan build Windows 11 lainnya | Belum diuji |
| Pembentukan ulang grup setelah Windows benar-benar dimulai ulang | Belum diuji |
| Pembaruan Windows | Pemindahan grup ke ruang lain bergantung pada komponen Windows yang tidak didokumentasikan. Jika komponen itu berubah, pemindahan berhenti berfungsi. Tab tetap berfungsi |
| TabSpace dan proses pengawas berhenti pada saat yang sama | Jendela bisa tetap berada di luar layar sampai Anda menjalankan `restore-windows.cmd` atau membuka kembali TabSpace |
| Tepat setelah menu Mulai terbuka | Klik pada tab dalam waktu kurang dari sepersepuluh detik mungkin diterima oleh menu |
| Satu bayangan (aktif sejak awal), tab dengan ukurannya sendiri | Diuji dengan jendela uji, hanya pada satu layar. Tab yang tidak ditampilkan menunggu di luar layar: jika bilah tugas atau aplikasinya sendiri menutup tab di sana, aplikasi mungkin terbuka di luar pandangan pada kali berikutnya. Sebaiknya tutup dari bilah tab |
| TabSpace mogok saat ruang per layar aktif | Pengujian hanya berhasil 2 dari 5 kali, penyebabnya belum diketahui, dan belum diulang sejak itu: perlu dua layar. Jika sebuah jendela tetap tidak terlihat, ikuti [panduan pemulihan](RECOVERY.md) |
| Membuka aplikasi dalam grup lewat `+` | Pernah gagal sekali saat pengujian. Jendela terbuka di luar grup. Penyebab belum diketahui |
| Bilah terlambat muncul 0,2 detik | Terjadi sekali dan belum terulang. Penyebab belum diketahui |
| Mengubah ukuran tampilan terbagi empat panel atau lebih dengan cepat | Latar belakang terlihat sesaat di dekat garis pemisah (pada 13% bingkai dengan empat panel, 32% dengan delapan). Aplikasi yang lambat memperbarui tampilan memperlihatkan area kosong |
| Berkas yang dilepaskan pada tab sebuah folder (belum dirilis) | Hanya dicoba dengan File Explorer di satu komputer. Jika folder tidak ditemukan, tidak ada yang terjadi dan berkas tetap di tempatnya |
| Panel di dalam panel, tumpukan, syarat aturan, gestur dari beberapa gerakan (belum dirilis) | Hanya dicoba dengan jendela uji, pada satu layar |
| Aplikasi sibuk yang diminimalkan sekitar sepersepuluh detik setelah tabnya diklik | Sesekali TabSpace memunculkannya kembali satu kali. Minimalkan lagi. Sudah diperbaiki dalam kode sumber, belum dirilis: sejak itu 15 dari 15 percobaan berhasil (`minimize-unannounced`) |
| Game layar penuh | Diabaikan. Game dengan perlindungan antikecurangan belum diuji |
| Browser layar penuh di ruang tersendiri | Belum diuji dengan Chrome, Edge, atau Firefox. Sudah diuji dengan video di VS Code |
| Narator dan pembaca layar lainnya | Bilah dibaca sebagai satu teks. Di Mission Control hanya elemen yang dipilih yang dibaca |

## Awalnya nonaktif

Fitur ini mengubah cara kerja Windows atau belum banyak diuji. Semuanya nonaktif sampai Anda mengaktifkannya dan [masing-masing dapat dinonaktifkan kembali](RECOVERY.md#cara-mengembalikan-kendali-ke-windows).

- **Ruang per layar** dan **ruang untuk aplikasi layar penuh** bersifat eksperimental. Windows tidak menyediakan fitur ini sehingga TabSpace menyimulasikannya dengan memindahkan jendela ke luar layar. Bilah tugas dan Alt+Tab Windows tetap menampilkan semua jendela. Pemutusan sambungan layar baru disimulasikan, belum diuji dengan mencabut kabel.
- **Mesin virtual** dikenali dari nama programnya. **Belum ada pengujian dengan mesin virtual sungguhan di VirtualBox, VMware, Hyper-V, atau dengan sesi jarak jauh sungguhan.**
- **Alt+Tab** yang ditangani TabSpace dan **satu tombol per grup** di bilah tugas.
- Sudut, tepi, gestur, aturan otomatis, dan mulai bersama Windows.

## Bahasa

Antarmuka tersedia dalam bahasa Inggris dan dua puluh terjemahan. Terjemahan telah diperiksa secara otomatis dan dilihat di satu komputer, tetapi **belum ditinjau oleh penutur asli**. [Kami menyambut koreksi](../../../TRANSLATING.md). Nama tombol tetap dalam bahasa Inggris. Dalam bahasa Arab, antarmuka disusun dari kanan ke kiri; ini baru dicoba dengan jendela uji, tanpa papan ketik Arab.

## Selengkapnya

[Kompatibilitas tiap aplikasi](../../COMPATIBILITY.md) · [Status dan prioritas](../../STATUS.md) · [Pengukuran](../../BENCHMARKS.md)
