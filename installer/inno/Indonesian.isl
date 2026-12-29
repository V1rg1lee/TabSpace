; Modified for TabSpace from jrsoftware/issrc cbea1b6e3e14bf57f315abc1ef7b1af5c21bc744.
; Updated Windows terminology, wizard prompts and error messages. See LICENSE.txt.
; *** Inno Setup version 6.5.0+ Indonesian messages ***
;
; Untuk mengunduh terjemahan kontribusi-pengguna dari berkas ini, buka:
;   http://www.jrsoftware.org/files/istrans/
;
; Alih bahasa oleh: MozaikTM (mozaik.tm@gmail.com)
; Updated for Inno Setup 6.5.0+ by Edward Tie (famtie@freedom.nl)

[LangOptions]
LanguageName=Bahasa Indonesia
LanguageID=$0421
LanguageCodePage=0

[Messages]
SetupAppTitle=Penginstal
SetupWindowTitle=Penginstalan - %1
UninstallAppTitle=Penghapus instalasi
UninstallAppFullTitle=Hapus instalasi %1

InformationTitle=Informasi
ConfirmTitle=Konfirmasi
ErrorTitle=Galat

SetupLdrStartupMessage=%1 akan diinstal di komputer Anda. Lanjutkan?
LdrCannotCreateTemp=Tidak dapat membuat berkas sementara. Penginstalan dibatalkan
LdrCannotExecTemp=Tidak dapat menjalankan berkas di folder sementara. Penginstalan dibatalkan
HelpTextNote=

LastErrorMessage=%1.%n%nGalat %2: %3
SetupFileMissing=Berkas %1 hilang dari folder instalasi. Silakan atasi masalah ini atau dapatkan salinan program yang baru.
SetupFileCorrupt=Berkas penginstal telah rusak. Silakan dapatkan salinan program yang baru.
SetupFileCorruptOrWrongVer=Berkas penginstal telah rusak, atau tidak cocok dengan versi penginstal ini. Silakan atasi masalah ini atau dapatkan salinan program yang baru.
InvalidParameter=Parameter tidak valid terdapat pada baris perintah:%n%n%1
SetupAlreadyRunning=Penginstal sudah berjalan.
WindowsVersionNotSupported=Program ini tidak mendukung versi Windows yang berjalan pada komputer Anda.
WindowsServicePackRequired=Program ini memerlukan %1 Service Pack %2 atau yang lebih baru.
NotOnThisPlatform=Program ini tidak akan berjalan pada %1.
OnlyOnThisPlatform=Program ini harus dijalankan pada %1.
OnlyOnTheseArchitectures=Program ini hanya bisa diinstal pada versi Windows yang didesain untuk arsitektur prosesor berikut:%n%n%1
WinVersionTooLowError=Program ini memerlukan %1 versi %2 atau yang lebih baru.
WinVersionTooHighError=Program ini tidak dapat diinstal pada %1 versi %2 atau yang lebih baru.
AdminPrivilegesRequired=Anda harus masuk sebagai seorang administrator saat menginstal program ini.
PowerUserPrivilegesRequired=Anda harus masuk sebagai seorang administrator atau anggota grup Power Users saat menginstal program ini.
SetupAppRunningError=%1 sedang berjalan.%n%nTutup semua jendela program tersebut, lalu klik OK untuk melanjutkan atau Batal untuk keluar.
UninstallAppRunningError=%1 sedang berjalan.%n%nTutup semua jendela program tersebut, lalu klik OK untuk melanjutkan atau Batal untuk keluar.

;Inno6
PrivilegesRequiredOverrideTitle=Pilih Mode Instalasi
PrivilegesRequiredOverrideInstruction=Pilih mode instalasi
PrivilegesRequiredOverrideText1=%1 bisa diinstal untuk semua pengguna (perlu izin administratif), atau hanya Anda.
PrivilegesRequiredOverrideText2=%1 bisa diinstal hanya untuk Anda, atau semua pengguna (perlu izin administratif).
PrivilegesRequiredOverrideAllUsers=Instal untuk &semua pengguna
PrivilegesRequiredOverrideAllUsersRecommended=Instal untuk &semua pengguna (disarankan)
PrivilegesRequiredOverrideCurrentUser=Instal &hanya untuk saya
PrivilegesRequiredOverrideCurrentUserRecommended=Instal &hanya untuk saya (disarankan)
;Inno6

ErrorCreatingDir=Kami tidak dapat membuat folder "%1"
ErrorTooManyFilesInDir=Tidak dapat membuat berkas di folder "%1" karena berisi terlalu banyak berkas

ExitSetupTitle=Keluar dari penginstal
ExitSetupMessage=Penginstalan belum selesai. Jika Anda keluar sekarang, program tidak akan diinstal.%n%nAnda dapat menjalankan penginstal lagi nanti untuk menyelesaikan penginstalan.%n%nKeluar dari penginstal?
AboutSetupMenuItem=&Tentang Penginstal...
AboutSetupTitle=Tentang Penginstal
AboutSetupMessage=%1 versi %2%n%3%n%nSitus web %1:%n%4
AboutSetupNote=
TranslatorNote=

ButtonBack=&Kembali
ButtonNext=&Berikutnya
ButtonInstall=&Instal
ButtonOK=OK
ButtonCancel=Batal
ButtonYes=&Ya
ButtonYesToAll=Y&a semuanya
ButtonNo=&Tidak
ButtonNoToAll=T&idak semuanya
ButtonFinish=&Selesai
ButtonBrowse=&Telusuri...
ButtonWizardBrowse=&Telusuri...
ButtonNewFolder=B&uat folder baru

SelectLanguageTitle=Pilih bahasa penginstal
SelectLanguageLabel=Pilih bahasa yang akan digunakan selama penginstalan.

ClickNext=Klik Berikutnya untuk melanjutkan atau Batal untuk keluar.
BeveledLabel=
BrowseDialogTitle=Pilih folder
BrowseDialogLabel=Pilih folder dari daftar berikut, lalu klik OK.
NewFolderName=Folder Baru

WelcomeLabel1=Selamat datang di panduan penginstalan [name]
WelcomeLabel2=[name/ver] akan diinstal di komputer Anda.%n%nSebaiknya tutup semua aplikasi lain sebelum melanjutkan.

WizardPassword=Kata Sandi
PasswordLabel1=Instalasi ini dilindungi kata sandi.
PasswordLabel3=Masukkan kata sandi, lalu klik Berikutnya untuk melanjutkan. Perhatikan penggunaan huruf besar dan kecil.
PasswordEditLabel=&Kata Sandi:
IncorrectPassword=Kata sandi yang Anda masukkan salah. Silakan coba lagi.

WizardLicense=Kesepakatan Lisensi
LicenseLabel=Silakan baca informasi berikut sebelum melanjutkan.
LicenseLabel3=Silakan baca Kesepakatan Lisensi berikut. Anda harus setuju dengan syarat dari kesepakatan ini sebelum melanjutkan instalasi.
LicenseAccepted=Saya &menyetujui perjanjian ini
LicenseNotAccepted=Saya &tidak menyetujui perjanjian ini

WizardInfoBefore=Informasi
InfoBeforeLabel=Silakan baca informasi penting berikut sebelum melanjutkan.
InfoBeforeClickLabel=Saat Anda siap melanjutkan instalasi, klik Berikutnya.
WizardInfoAfter=Informasi
InfoAfterLabel=Silakan baca informasi penting berikut sebelum melanjutkan.
InfoAfterClickLabel=Saat Anda siap melanjutkan instalasi, klik Berikutnya.

WizardUserInfo=Informasi Pengguna
UserInfoDesc=Silakan masukkan informasi Anda.
UserInfoName=&Nama Pengguna:
UserInfoOrg=&Organisasi:
UserInfoSerial=&Nomor Seri:
UserInfoNameRequired=Wajib memasukkan nama.

WizardSelectDir=Pilih Lokasi Tujuan
SelectDirDesc=Di mana Anda ingin menginstal [name]?
SelectDirLabel3=[name] akan diinstal di folder berikut.
SelectDirBrowseLabel=Untuk melanjutkan, klik Berikutnya. Bila Anda ingin memilih folder lain, klik Telusuri.
;Inno6
DiskSpaceGBLabel=Diperlukan sedikitnya [gb] GB ruang bebas.
;Inno6
DiskSpaceMBLabel=Diperlukan sedikitnya [mb] MB ruang bebas.
CannotInstallToNetworkDrive=Kami tidak bisa menginstal ke disk jaringan.
CannotInstallToUNCPath=Kami tidak bisa menginstal ke alamat UNC.
InvalidPath=Anda wajib memasukkan alamat lengkap dengan huruf drive; contohnya:%n%nC:\APP%n%natau alamat UNC dalam bentuk:%n%n\\server\share
InvalidDrive=Disk atau alamat UNC yang Anda pilih tidak ada atau tidak dapat diakses. Silakan pilih yang lain.
DiskSpaceWarningTitle=Ruang Bebas Tidak Cukup
DiskSpaceWarning=Kami memerlukan sedikitnya %1 KB ruang bebas untuk menginstal, namun disk yang Anda pilih hanya memiliki %2 KB tersedia.%n%nLanjutkan?
DirNameTooLong=Nama folder atau alamat terlalu panjang.
InvalidDirName=Nama folder tidak valid.
BadDirName32=Nama folder tidak boleh mengandung karakter berikut:%n%n%1
DirExistsTitle=Folder Sudah Ada
DirExists=Folder:%n%n%1%n%nsudah ada. Tetap instal di folder tersebut?
DirDoesntExistTitle=Folder Tidak Ada
DirDoesntExist=Folder:%n%n%1%n%ntidak ada. Buat folder?

WizardSelectComponents=Pilih Komponen
SelectComponentsDesc=Komponen mana sajakah yang sebaiknya diinstal?
SelectComponentsLabel2=Centang komponen yang Anda inginkan; hapus centang dari komponen yang tidak Anda inginkan. Klik Berikutnya saat Anda siap melanjutkan.
FullInstallation=Instalasi penuh
CompactInstallation=Instalasi ringkas
CustomInstallation=Instalasi kustom
NoUninstallWarningTitle=Komponen Terinstal
NoUninstallWarning=Komponen berikut sudah terinstal di komputer Anda:%n%n%1%n%nMenghapus tanda centang tidak akan menghapus instalasi komponen tersebut.%n%nLanjutkan?
ComponentSize1=%1 KB
ComponentSize2=%1 MB
;Inno6
ComponentsDiskSpaceGBLabel=Pilihan saat ini memerlukan sedikitnya [gb] GB ruang bebas.
;Inno6
ComponentsDiskSpaceMBLabel=Pilihan saat ini memerlukan sedikitnya [mb] MB ruang bebas.

WizardSelectTasks=Pilih Tugas Tambahan
SelectTasksDesc=Tugas tambahan apa yang ingin Anda jalankan?
SelectTasksLabel2=Pilih tugas tambahan yang akan dijalankan saat menginstal [name], lalu klik Berikutnya.

WizardSelectProgramGroup=Pilih Folder menu Mulai
SelectStartMenuFolderDesc=Di manakah sebaiknya kami letakkan pintasan program?
SelectStartMenuFolderLabel3=Kami akan membuat pintasan program di folder menu Mulai berikut.
SelectStartMenuFolderBrowseLabel=Untuk melanjutkan, klik Berikutnya. Bila Anda ingin memilih folder lain, klik Telusuri.
MustEnterGroupName=Anda wajib memasukkan nama folder.
GroupNameTooLong=Nama folder atau alamat terlalu panjang.
InvalidGroupName=Nama folder tidak valid.
BadGroupName=Nama folder tidak boleh mengandung karakter berikut:%n%n%1
NoProgramGroupCheck2=&Jangan buat folder menu Mulai

WizardReady=Siap Menginstal
ReadyLabel1=Kami siap untuk memulai instalasi [name] pada komputer Anda.
ReadyLabel2a=Klik Instal untuk melanjutkan atau Kembali untuk meninjau atau mengubah pengaturan.
ReadyLabel2b=Klik Instal untuk melanjutkan.
ReadyMemoUserInfo=Informasi pengguna:
ReadyMemoDir=Lokasi tujuan:
ReadyMemoType=Tipe instalasi:
ReadyMemoComponents=Komponen terpilih:
ReadyMemoGroup=Folder menu Mulai:
ReadyMemoTasks=Tugas Tambahan:

;Inno6
ButtonStopDownload=&Setop Unduhan
StopDownload=Anda yakin ingin berhenti mengunduh?
ErrorDownloadAborted=Unduhan dibatalkan
ErrorDownloadFailed=Gagal mengunduh: %1 %2
ErrorDownloadSizeFailed=Gagal mendapatkan ukuran: %1 %2
ErrorProgress=Langkah tidak valid: %1 dari %2
ErrorFileSize=Ukuran berkas tidak valid: seharusnya %1, yang kami dapatkan %2

;Inno65
DownloadingLabel2=Mengunduh berkas...
;Inno65

; *** TExtractionWizardPage wizard page and Extract7ZipArchive
ButtonStopExtraction=&Hentikan ekstraksi
StopExtraction=Anda yakin ingin menghentikan ekstraksi?
ErrorExtractionAborted=Ekstraksi dibatalkan
ErrorExtractionFailed=Ekstraksi gagal: %1
;Inno6

;Inno65
ExtractingLabel=Mengekstrak berkas...

; *** Archive extraction failure details
ArchiveIncorrectPassword=Kata sandi salah
ArchiveIsCorrupted=Arsip rusak
ArchiveUnsupportedFormat=Format arsip tidak didukung
;Inno65
;Inno6

WizardPreparing=Bersiap Menginstal
PreparingDesc=Kami sedang bersiap menginstal [name] pada komputer Anda.
PreviousInstallNotCompleted=Penginstalan atau penghapusan instalasi sebelumnya belum selesai. Mulai ulang komputer untuk menyelesaikannya.%n%nSetelah itu, jalankan kembali penginstal untuk menyelesaikan penginstalan [name].
CannotContinue=Kami tidak bisa melanjutkan. Klik Batal untuk keluar.
ApplicationsFound=Aplikasi berikut tengah memakai berkas yang perlu kami perbarui. Disarankan agar Anda mengizinkan kami untuk menutupnya secara otomatis.
ApplicationsFound2=Aplikasi berikut tengah memakai berkas yang perlu kami perbarui. Disarankan agar Anda mengizinkan kami untuk menutupnya secara otomatis. Setelah penginstalan selesai, kami akan berusaha memulai ulang aplikasi tersebut.
CloseApplications=&Otomatis tutup aplikasi
DontCloseApplications=&Jangan tutup aplikasi
ErrorCloseApplications=Kami tidak dapat menutup semua aplikasi secara otomatis. Disarankan agar Anda menutup semua aplikasi yang memakai berkas yang perlu kami perbarui sebelum melanjutkan.
;Inno6
PrepareToInstallNeedsRestart=Kami perlu memulai ulang komputer Anda. Setelah itu, jalankan Penginstal kembali untuk menyelesaikan penginstalan [name].%n%nMulai ulang sekarang?
;Inno6

WizardInstalling=Menginstal
InstallingLabel=Silakan tunggu selagi kami menginstal [name] pada komputer Anda.

FinishedHeadingLabel=Penginstalan [name] selesai
FinishedLabelNoIcons=[name] sudah terinstal di komputer Anda.
FinishedLabel=[name] sudah terinstal di komputer Anda. Gunakan pintasan yang dibuat untuk menjalankan aplikasi.
ClickFinish=Klik Selesai untuk keluar dari penginstal.
FinishedRestartLabel=Untuk menyelesaikan penginstalan [name], kami perlu memulai ulang komputer Anda. Lakukan sekarang?
FinishedRestartMessage=Untuk menyelesaikan penginstalan [name], kami perlu memulai ulang komputer Anda.%n%nLakukan sekarang?
ShowReadmeCheck=Ya, saya ingin melihat berkas README
YesRadio=&Ya, mulai ulang komputer sekarang
NoRadio=&Tidak, saya akan memulai ulang komputer nanti
RunEntryExec=Jalankan %1
RunEntryShellExec=Lihat %1

ChangeDiskTitle=Masukkan disk berikutnya
SelectDiskLabel2=Silakan masukkan Disk %1 dan klik OK.%n%nBila berkas di dalam disk ini dapat ditemukan di folder lain selain yang ditampilkan di bawah, masukkan alamat yang benar atau klik Telusuri.
PathLabel=&Alamat:
FileNotInDir2=Berkas "%1" tidak dapat ditemukan di "%2". Silakan masukkan disk yang benar atau pilih folder lain.
SelectDirectoryLabel=Silakan tentukan lokasi disk berikutnya.

SetupAborted=Instalasi tidak lengkap.%n%nSilakan atasi masalah ini dan jalankan Penginstal kembali.
;Inno6
AbortRetryIgnoreSelectAction=Pilih tindakan
AbortRetryIgnoreRetry=&Coba lagi
AbortRetryIgnoreIgnore=&Abaikan galat dan teruskan
AbortRetryIgnoreCancel=Batalkan penginstalan
;Inno6

;Inno65
RetryCancelSelectAction=Pilih tindakan
RetryCancelRetry=&Coba lagi
RetryCancelCancel=Batal
;Inno65
;Inno6

StatusClosingApplications=Menutup aplikasi...
StatusCreateDirs=Membuat folder...
StatusExtractFiles=Mengekstrak berkas...
StatusDownloadFiles=Mengunduh berkas...
StatusCreateIcons=Membuat pintasan...
StatusCreateIniEntries=Membuat catatan INI...
StatusCreateRegistryEntries=Membuat entri registri...
StatusRegisterFiles=Meregistrasi berkas...
StatusSavingUninstall=Menyimpan informasi penghapusan instalasi...
StatusRunProgram=Mengakhiri instalasi...
StatusRestartingApplications=Menjalankan ulang aplikasi...
StatusRollback=Membatalkan perubahan...

ErrorInternal2=Galat internal: %1
ErrorFunctionFailedNoCode=%1 gagal
ErrorFunctionFailed=%1 gagal; kode %2
ErrorFunctionFailedWithMessage=%1 gagal; kode %2.%n%3
ErrorExecutingProgram=Tidak dapat mengeksekusi berkas:%n%1

ErrorRegOpenKey=Galat membuka kunci Registry:%n%1\%2
ErrorRegCreateKey=Galat membuat kunci Registry:%n%1\%2
ErrorRegWriteKey=Galat menulis kunci Registry:%n%1\%2

ErrorIniEntry=Galat membuat catatan INI dalam berkas "%1".

;Inno6
FileAbortRetryIgnoreSkipNotRecommended=&Lewati berkas ini (tidak disarankan)
FileAbortRetryIgnoreIgnoreNotRecommended=&Abaikan galat dan teruskan (tidak disarankan)
;Inno6

SourceIsCorrupted=Berkas asal telah rusak
SourceDoesntExist=Berkas asal "%1" tidak ada
SourceVerificationFailed=Verifikasi berkas asal gagal: %1
VerificationSignatureDoesntExist=Berkas tanda tangan "%1" tidak ada
VerificationSignatureInvalid=Berkas tanda tangan "%1" tidak valid
VerificationKeyNotFound=Berkas tanda tangan "%1" memakai kunci yang tidak dikenal
VerificationFileNameIncorrect=Nama berkas tidak valid
VerificationFileTagIncorrect=Tag berkas tidak valid
VerificationFileSizeIncorrect=Ukuran berkas tidak valid
VerificationFileHashIncorrect=Hash berkas tidak valid

;Inno6
ExistingFileReadOnly2=Berkas yang sudah ada tidak bisa ditimpa karena telah ditandai hanya-baca.
ExistingFileReadOnlyRetry=&Hapus atribut hanya-baca dan coba lagi
ExistingFileReadOnlyKeepExisting=&Pertahankan berkas yang sudah ada
FileExistsSelectAction=Pilih tindakan
FileExists2=Berkas sudah ada.
FileExistsOverwriteExisting=&Timpa berkas yang sudah ada
FileExistsKeepExisting=&Pertahankan berkas yang sudah ada
FileExistsOverwriteOrKeepAll=&Lakukan ini untuk semua konflik berikutnya
ExistingFileNewerSelectAction=Pilih tindakan
ExistingFileNewer2=Berkas yang sudah ada lebih baru dari berkas yang akan diinstal.
ExistingFileNewerOverwriteExisting=&Timpa berkas yang sudah ada
ExistingFileNewerKeepExisting=&Pertahankan berkas yang sudah ada (disarankan)
ExistingFileNewerOverwriteOrKeepAll=&Lakukan ini untuk semua konflik berikutnya
;Inno6
ErrorReadingExistingDest=Terjadi galat saat berusaha membaca berkas yang sudah ada:
ErrorChangingAttr=Terjadi galat saat berusaha mengubah atribut berkas yang sudah ada:
ErrorCreatingTemp=Terjadi galat saat berusaha membuat berkas di folder tujuan:
ErrorDownloading=Terjadi galat saat berusaha mengunduh berkas:
ErrorExtracting=Terjadi galat saat berusaha mengekstrak arsip:
ErrorReadingSource=Terjadi galat saat berusaha membaca berkas asal:
ErrorCopying=Terjadi galat saat berusaha menyalin berkas:
ErrorReplacingExistingFile=Terjadi galat saat berusaha menimpa berkas yang sudah ada:
ErrorRestartReplace=RestartReplace gagal:
ErrorRenamingTemp=Terjadi galat saat berusaha mengubah nama berkas di folder tujuan:
ErrorRegisterServer=Tidak dapat meregistrasi DLL/OCX: %1
ErrorRegSvr32Failed=RegSvr32 gagal dengan kode akhir %1
ErrorRegisterTypeLib=Tidak dapat mendaftarkan pustaka tipe: %1

;Inno6
UninstallDisplayNameMark=%1 (%2)
UninstallDisplayNameMarks=%1 (%2, %3)
UninstallDisplayNameMark32Bit=32-bit
UninstallDisplayNameMark64Bit=64-bit
UninstallDisplayNameMarkAllUsers=Semua pengguna
UninstallDisplayNameMarkCurrentUser=Pengguna saat ini
;Inno6

ErrorOpeningReadme=Terjadi galat saat berusaha membuka berkas README.
ErrorRestartingComputer=Kami gagal memulai ulang komputer. Silakan lakukan secara manual.

UninstallNotFound=Berkas "%1" tidak ada. Tidak bisa menghapus instalasi
UninstallOpenError=Berkas "%1" tidak dapat dibuka. Tidak bisa menghapus instalasi
UninstallUnsupportedVer=Berkas catatan penghapusan instalasi "%1" tidak dalam format yang kami kenali. Tidak bisa menghapus instalasi
UninstallUnknownEntry=Entri tak dikenal (%1) ditemukan dalam catatan penghapusan instalasi
ConfirmUninstall=Anda yakin ingin menghapus instalasi %1 beserta semua komponennya?
UninstallOnlyOnWin64=Instalasi program ini hanya dapat dihapus di Windows 64-bit.
OnlyAdminCanUninstall=Hanya pengguna dengan hak administrator yang dapat menghapus instalasi program ini.
UninstallStatusLabel=Silakan tunggu selagi %1 dihapus dari komputer Anda.
UninstalledAll=%1 berhasil dihapus dari komputer Anda.
UninstalledMost=Instalasi %1 telah dihapus.%n%nBeberapa item tidak dapat dihapus. Anda dapat menghapusnya secara manual.
UninstalledAndNeedsRestart=Komputer perlu dimulai ulang untuk menyelesaikan penghapusan instalasi %1.%n%nMulai ulang sekarang?
UninstallDataCorrupted=Berkas "%1" rusak. Tidak bisa menghapus instalasi

ConfirmDeleteSharedFileTitle=Hapus Berkas Bersama?
ConfirmDeleteSharedFile2=Sistem mengindikasi bahwa berkas bersama di bawah ini tidak lagi dipakai oleh program mana pun. Apa Anda ingin agar kami menghapusnya?%n%nBila masih ada program yang memakainya dan berkas ini dihapus, program tersebut dapat tidak berfungsi dengan semestinya. Bila Anda ragu, pilih Tidak. Membiarkan berkas ini pada sistem Anda takkan membahayakan.
SharedFileNameLabel=Nama berkas:
SharedFileLocationLabel=Lokasi:
WizardUninstalling=Status penghapusan instalasi
StatusUninstalling=Menghapus instalasi %1...

ShutdownBlockReasonInstallingApp=Menginstal %1.
ShutdownBlockReasonUninstallingApp=Menghapus instalasi %1.

[CustomMessages]
NameAndVersion=%1 versi %2
AdditionalIcons=Pintasan tambahan:
CreateDesktopIcon=Buat pintasan &desktop
CreateQuickLaunchIcon=Buat pintasan di &Luncur Cepat
ProgramOnTheWeb=%1 di Web
UninstallProgram=Hapus instalasi %1
LaunchProgram=Jalankan %1
AssocFileExtension=&Kaitkan %1 dengan ekstensi berkas %2
AssocingFileExtension=Mengaitkan %1 dengan ekstensi berkas %2...
AutoStartProgramGroupDescription=Mulai otomatis:
AutoStartProgram=Otomatis jalankan %1
AddonHostProgramNotFound=%1 tidak dapat ditemukan di folder yang Anda pilih.%n%nLanjutkan?
