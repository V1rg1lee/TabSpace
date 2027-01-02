<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Pemulihan

Untuk menampilkan satu tab, TabSpace memindahkan jendela lain dalam grup tepat ke luar area layar. Jendela tersebut tetap berfungsi seperti biasa dan aplikasinya tetap berjalan jika TabSpace berhenti. Namun, jendela yang tertinggal di luar layar tidak akan terlihat hingga dikembalikan. TabSpace mengembalikannya saat keluar. Jika TabSpace berhenti tiba-tiba, proses kedua yang disebut proses pengawas akan melakukannya. Ikuti langkah berikut jika jendela belum kembali.

## Coba sesuai urutan berikut

|  | Tindakan | Hasil |
|---|---|---|
| 1 | Tekan **`Ctrl+Alt+Shift+Q`** | Semua jendela kembali ke tempat semula dan TabSpace keluar |
| 2 | Ikon di dekat jam > **Pulihkan semua dan keluar** | Hasilnya sama |
| 3 | Jika TabSpace diinstal, pilih menu Mulai > **Pulihkan posisi jendela saya (TabSpace)**. Atau klik dua kali **`restore-windows.cmd`** di folder program atau jalankan `.\tabspace.exe restore` | Perintah yang sama dijalankan dari luar. Jika TabSpace sudah berhenti atau tidak merespons dalam tiga detik, posisi jendela dipulihkan dari jurnal pemulihan |
| 4 | Akhiri `tabspace.exe` di Manajer Tugas (`Ctrl+Shift+Esc`) | Proses pengawas mengembalikan jendela dalam beberapa detik |
| 5 | Jalankan kembali `tabspace.exe` lalu keluar | Saat dimulai, TabSpace mengembalikan jendela yang tertinggal di luar layar setelah program berhenti secara tidak normal |

Jika hanya jendela di ruang lain pada satu layar yang tidak terlihat, pilih ikon > **Tampilkan semua jendela dari semua ruang**. TabSpace tetap berjalan.

## Jika jendela masih tidak terlihat

Anda dapat menggunakan Windows saja, tanpa TabSpace.

1. Beralih ke jendela dengan `Alt+Tab` atau klik tombolnya di bilah tugas.
2. Tekan `Win+Shift+←` atau `Win+Shift+→` untuk memindahkan jendela aktif ke layar lain. Tekan `Win+↑` untuk memaksimalkannya.
3. Gunakan `Win+Tab` untuk memeriksa apakah jendela berada di desktop lain.

Jika suatu aplikasi sudah berhenti sendiri, aplikasi itu tidak lagi terlihat di bilah tugas. TabSpace hanya menutup jendela atas permintaan Anda.

## Setelah komputer dimulai ulang

Seperti biasa, jendela lama sudah tidak ada. Grup akan dibentuk kembali saat Anda membuka aplikasi yang sama. Untuk mencegahnya, tetapkan `regroup = no` dalam `state\settings.txt`.

## Jika proses instalasi atau penghapusan berhenti

Tidak ada perubahan sebelum TabSpace keluar dan semua jendela kembali. Pesan akan memberi tahu Anda syarat mana yang belum terpenuhi.

1. **TabSpace masih berjalan**. Ikuti langkah 1, 2, dan 4 di atas lalu coba lagi.
2. **Sebagian jendela mungkin belum kembali ke tempat semula**. Ikuti langkah 3 atau 5 lalu coba lagi. Jika pesan muncul lagi, periksa jendela seperti dijelaskan di atas. Jika semuanya sudah terlihat, ganti nama `state\journal.txt` lalu coba lagi.

Jangan hapus folder TabSpace selama ada jendela di luar layar. Folder itu berisi berkas yang diperlukan untuk memulihkannya.

## Jika pengaturan membuat TabSpace tidak bisa dijalankan

1. Keluar dari TabSpace.
2. Ganti nama folder `state` di samping `tabspace.exe`. Saat dijalankan lagi, TabSpace membuat folder baru dengan pengaturan default.
3. Folder lama masih berisi grup, aturan, dan ruang kerja (`state\profiles`). Salin kembali yang Anda perlukan.

Baris yang rusak dalam berkas pengaturan atau bahasa diabaikan sehingga TabSpace tetap dapat dijalankan.

## Cara mengembalikan kendali ke Windows

| Opsi yang awalnya nonaktif | Cara menonaktifkan |
|---|---|
| Alt+Tab membuka pengalih, grup di bilah tugas | Ikon > **Pengaturan** > **Pengalih dan Windows** > **Kembalikan kendali ke Windows** |
| Tiap layar memiliki ruang tersendiri | Ikon > **Pengaturan** > **Ruang** |
| Sudut, tepi, dan gestur | Ikon > **Pengaturan** > **Sudut, tepi, dan gestur** |
| Mulai bersama Windows | Ikon > **Pengaturan** > **Umum** > **Mulai bersama Windows** |

## Laporkan masalah

[Buat laporan](https://github.com/V1rg1lee/TabSpace/issues/new/choose) dengan menyertakan tindakan terakhir dan versi yang digunakan. Berkas `state\diagnostic.log` dapat membantu karena memuat nama program, posisi, dan waktu tanpa judul jendela. **Baca isinya sebelum mengirim** dan jangan kirim isi folder `state` lainnya.

## Yang sudah diuji

Semua skenario diuji di satu komputer menggunakan jendela uji. Skenarionya meliputi penghentian paksa saat menyeret, mengganti desktop, menggunakan layar penuh, atau memulihkan ruang kerja, penghentian kedua proses secara berurutan, simulasi layar yang terputus, dan jurnal yang rusak. Jika TabSpace **dan** proses pengawas berhenti pada saat yang sama, jendela tidak akan kembali hingga Anda melakukan langkah 3 atau 5.
