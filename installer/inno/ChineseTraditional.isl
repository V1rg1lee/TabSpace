; Traditional Chinese (Taiwan) for Inno Setup 6.7.3.
; Translated from Files/Default.isl in jrsoftware/issrc, tag is-6_7_3.
; TabSpace-specific messages are in ../languages/zh-TW.isl.

[LangOptions]
LanguageName=繁體中文
LanguageID=$0404
LanguageCodePage=950

[Messages]

; *** Application titles
SetupAppTitle=安裝程式
SetupWindowTitle=%1 安裝程式
UninstallAppTitle=解除安裝
UninstallAppFullTitle=解除安裝 %1

; *** Misc. common
InformationTitle=資訊
ConfirmTitle=確認
ErrorTitle=錯誤

; *** SetupLdr messages
SetupLdrStartupMessage=即將安裝 %1。要繼續嗎？
LdrCannotCreateTemp=無法建立暫存檔。已中止安裝
LdrCannotExecTemp=無法執行暫存目錄中的檔案。已中止安裝
HelpTextNote=

; *** Startup error messages
LastErrorMessage=%1。%n%n錯誤 %2：%3
SetupFileMissing=安裝目錄中缺少檔案 %1。請修正此問題，或重新取得一份程式。
SetupFileCorrupt=安裝檔案已損毀。請重新取得一份程式。
SetupFileCorruptOrWrongVer=安裝檔案已損毀，或與此版本的安裝程式不相容。請修正此問題，或重新取得一份程式。
InvalidParameter=命令列中指定了無效的參數：%n%n%1
SetupAlreadyRunning=安裝程式已在執行中。
WindowsVersionNotSupported=此程式不支援您電腦目前使用的 Windows 版本。
WindowsServicePackRequired=此程式需要 %1 Service Pack %2 或更新版本。
NotOnThisPlatform=此程式無法在 %1 上執行。
OnlyOnThisPlatform=此程式必須在 %1 上執行。
OnlyOnTheseArchitectures=此程式只能安裝在適用於下列處理器架構的 Windows 版本上：%n%n%1
WinVersionTooLowError=此程式需要 %1 %2 版或更新版本。
WinVersionTooHighError=此程式無法安裝在 %1 %2 版或更新版本上。
AdminPrivilegesRequired=您必須以系統管理員身分登入才能安裝此程式。
PowerUserPrivilegesRequired=您必須以系統管理員或進階使用者群組成員的身分登入，才能安裝此程式。
SetupAppRunningError=安裝程式偵測到 %1 正在執行。%n%n請關閉此程式的所有執行個體，然後按一下 [確定] 繼續，或按一下 [取消] 結束。
UninstallAppRunningError=解除安裝程式偵測到 %1 正在執行。%n%n請關閉此程式的所有執行個體，然後按一下 [確定] 繼續，或按一下 [取消] 結束。

; *** Startup questions
PrivilegesRequiredOverrideTitle=選擇安裝模式
PrivilegesRequiredOverrideInstruction=選擇安裝模式
PrivilegesRequiredOverrideText1=您可以為所有使用者安裝 %1（需要系統管理員權限），也可以只為自己安裝。
PrivilegesRequiredOverrideText2=您可以只為自己安裝 %1，也可以為所有使用者安裝（需要系統管理員權限）。
PrivilegesRequiredOverrideAllUsers=為所有使用者安裝(&A)
PrivilegesRequiredOverrideAllUsersRecommended=為所有使用者安裝（建議）(&A)
PrivilegesRequiredOverrideCurrentUser=只為我安裝(&M)
PrivilegesRequiredOverrideCurrentUserRecommended=只為我安裝（建議）(&M)

; *** Misc. errors
ErrorCreatingDir=安裝程式無法建立目錄「%1」
ErrorTooManyFilesInDir=目錄「%1」中的檔案過多，無法在其中建立檔案

; *** Setup common messages
ExitSetupTitle=結束安裝程式
ExitSetupMessage=安裝尚未完成。若現在結束，將不會安裝此程式。%n%n您可以稍後再次執行安裝程式以完成安裝。%n%n要結束安裝程式嗎？
AboutSetupMenuItem=關於安裝程式(&A)…
AboutSetupTitle=關於安裝程式
AboutSetupMessage=%1 %2 版%n%3%n%n%1 首頁：%n%4
AboutSetupNote=
TranslatorNote=

; *** Buttons
ButtonBack=< 上一步(&B)
ButtonNext=下一步(&N) >
ButtonInstall=安裝(&I)
ButtonOK=確定
ButtonCancel=取消
ButtonYes=是(&Y)
ButtonYesToAll=全部皆是(&A)
ButtonNo=否(&N)
ButtonNoToAll=全部皆否(&O)
ButtonFinish=完成(&F)
ButtonBrowse=瀏覽(&B)…
ButtonWizardBrowse=瀏覽(&R)…
ButtonNewFolder=新增資料夾(&M)

; *** "Select Language" dialog messages
SelectLanguageTitle=選擇安裝語言
SelectLanguageLabel=請選擇安裝時要使用的語言。

; *** Common wizard text
ClickNext=按一下 [下一步] 繼續，或按一下 [取消] 結束安裝程式。
BeveledLabel=
BrowseDialogTitle=瀏覽資料夾
BrowseDialogLabel=請從下方清單選擇資料夾，然後按一下 [確定]。
NewFolderName=新增資料夾

; *** "Welcome" wizard page
WelcomeLabel1=歡迎使用 [name] 安裝精靈
WelcomeLabel2=即將在您的電腦上安裝 [name/ver]。%n%n建議您先關閉其他所有應用程式，再繼續安裝。

; *** "Password" wizard page
WizardPassword=密碼
PasswordLabel1=此安裝程式受密碼保護。
PasswordLabel3=請輸入密碼，然後按一下 [下一步] 繼續。密碼區分大小寫。
PasswordEditLabel=密碼(&P)：
IncorrectPassword=密碼不正確。請再試一次。

; *** "License Agreement" wizard page
WizardLicense=授權合約
LicenseLabel=繼續之前，請先閱讀下列重要資訊。
LicenseLabel3=請閱讀下列授權合約。您必須接受合約條款才能繼續安裝。
LicenseAccepted=我接受合約條款(&A)
LicenseNotAccepted=我不接受合約條款(&D)

; *** "Information" wizard pages
WizardInfoBefore=資訊
InfoBeforeLabel=繼續之前，請先閱讀下列重要資訊。
InfoBeforeClickLabel=準備好後，請按一下 [下一步] 繼續安裝。
WizardInfoAfter=資訊
InfoAfterLabel=繼續之前，請先閱讀下列重要資訊。
InfoAfterClickLabel=準備好後，請按一下 [下一步] 繼續安裝。

; *** "User Information" wizard page
WizardUserInfo=使用者資訊
UserInfoDesc=請輸入您的資訊。
UserInfoName=使用者名稱(&U)：
UserInfoOrg=組織(&O)：
UserInfoSerial=序號(&S)：
UserInfoNameRequired=請輸入名稱。

; *** "Select Destination Location" wizard page
WizardSelectDir=選擇安裝位置
SelectDirDesc=要將 [name] 安裝在哪裡？
SelectDirLabel3=安裝程式會將 [name] 安裝到下列資料夾。
SelectDirBrowseLabel=按一下 [下一步] 繼續。若要選擇其他資料夾，請按一下 [瀏覽]。
DiskSpaceGBLabel=至少需要 [gb] GB 的可用磁碟空間。
DiskSpaceMBLabel=至少需要 [mb] MB 的可用磁碟空間。
CannotInstallToNetworkDrive=無法安裝到網路磁碟機。
CannotInstallToUNCPath=無法安裝到 UNC 路徑。
InvalidPath=請輸入含磁碟機代號的完整路徑，例如：%n%nC:\APP%n%n或使用下列格式的 UNC 路徑：%n%n\\server\share
InvalidDrive=您選擇的磁碟機或 UNC 共用位置不存在或無法存取。請選擇其他位置。
DiskSpaceWarningTitle=磁碟空間不足
DiskSpaceWarning=安裝至少需要 %1 KB 的可用空間，但所選磁碟機只剩 %2 KB。%n%n仍要繼續嗎？
DirNameTooLong=資料夾名稱或路徑過長。
InvalidDirName=資料夾名稱無效。
BadDirName32=資料夾名稱不可包含下列任何字元：%n%n%1
DirExistsTitle=資料夾已存在
DirExists=下列資料夾已存在：%n%n%1%n%n仍要安裝到此資料夾嗎？
DirDoesntExistTitle=資料夾不存在
DirDoesntExist=下列資料夾不存在：%n%n%1%n%n要建立此資料夾嗎？

; *** "Select Components" wizard page
WizardSelectComponents=選擇元件
SelectComponentsDesc=要安裝哪些元件？
SelectComponentsLabel2=勾選要安裝的元件，取消勾選不需要的元件。準備好後，請按一下 [下一步] 繼續。
FullInstallation=完整安裝
; if possible don't translate 'Compact' as 'Minimal' (I mean 'Minimal' in your language)
CompactInstallation=精簡安裝
CustomInstallation=自訂安裝
NoUninstallWarningTitle=元件已存在
NoUninstallWarning=安裝程式偵測到這部電腦已安裝下列元件：%n%n%1%n%n取消勾選這些元件並不會解除安裝。%n%n仍要繼續嗎？
ComponentSize1=%1 KB
ComponentSize2=%1 MB
ComponentsDiskSpaceGBLabel=目前選取的項目至少需要 [gb] GB 的磁碟空間。
ComponentsDiskSpaceMBLabel=目前選取的項目至少需要 [mb] MB 的磁碟空間。

; *** "Select Additional Tasks" wizard page
WizardSelectTasks=選擇其他工作
SelectTasksDesc=要執行哪些其他工作？
SelectTasksLabel2=請選擇安裝 [name] 時要一併執行的工作，然後按一下 [下一步]。

; *** "Select Start Menu Folder" wizard page
WizardSelectProgramGroup=選擇 [開始] 功能表資料夾
SelectStartMenuFolderDesc=要將程式捷徑放在哪裡？
SelectStartMenuFolderLabel3=安裝程式會在 [開始] 功能表的下列資料夾中建立程式捷徑。
SelectStartMenuFolderBrowseLabel=按一下 [下一步] 繼續。若要選擇其他資料夾，請按一下 [瀏覽]。
MustEnterGroupName=請輸入資料夾名稱。
GroupNameTooLong=資料夾名稱或路徑過長。
InvalidGroupName=資料夾名稱無效。
BadGroupName=資料夾名稱不可包含下列任何字元：%n%n%1
NoProgramGroupCheck2=不建立 [開始] 功能表資料夾(&D)

; *** "Ready to Install" wizard page
WizardReady=準備安裝
ReadyLabel1=一切就緒，可以開始在您的電腦上安裝 [name]。
ReadyLabel2a=按一下 [安裝] 繼續。若要檢查或變更設定，請按一下 [上一步]。
ReadyLabel2b=按一下 [安裝] 繼續安裝。
ReadyMemoUserInfo=使用者資訊：
ReadyMemoDir=安裝位置：
ReadyMemoType=安裝類型：
ReadyMemoComponents=選取的元件：
ReadyMemoGroup=[開始] 功能表資料夾：
ReadyMemoTasks=其他工作：

; *** TDownloadWizardPage wizard page and DownloadTemporaryFile
DownloadingLabel2=正在下載檔案…
ButtonStopDownload=停止下載(&S)
StopDownload=確定要停止下載嗎？
ErrorDownloadAborted=已中止下載
ErrorDownloadFailed=下載失敗：%1 %2
ErrorDownloadSizeFailed=無法取得檔案大小：%1 %2
ErrorProgress=進度無效：%1 / %2
ErrorFileSize=檔案大小無效：預期為 %1，實際為 %2

; *** TExtractionWizardPage wizard page and ExtractArchive
ExtractingLabel=正在解壓縮檔案…
ButtonStopExtraction=停止解壓縮(&S)
StopExtraction=確定要停止解壓縮嗎？
ErrorExtractionAborted=已中止解壓縮
ErrorExtractionFailed=解壓縮失敗：%1

; *** Archive extraction failure details
ArchiveIncorrectPassword=密碼不正確
ArchiveIsCorrupted=壓縮檔已損毀
ArchiveUnsupportedFormat=不支援此壓縮檔格式

; *** "Preparing to Install" wizard page
WizardPreparing=正在準備安裝
PreparingDesc=正在準備將 [name] 安裝到您的電腦。
PreviousInstallNotCompleted=上一次安裝或移除程式的作業尚未完成。您必須重新啟動電腦才能完成該作業。%n%n重新啟動電腦後，請再次執行安裝程式以完成 [name] 的安裝。
CannotContinue=無法繼續安裝。請按一下 [取消] 結束。
ApplicationsFound=下列應用程式正在使用安裝程式需要更新的檔案。建議您允許安裝程式自動關閉這些應用程式。
ApplicationsFound2=下列應用程式正在使用安裝程式需要更新的檔案。建議您允許安裝程式自動關閉這些應用程式。安裝完成後，安裝程式會嘗試重新啟動這些應用程式。
CloseApplications=自動關閉應用程式(&A)
DontCloseApplications=不要關閉應用程式(&D)
ErrorCloseApplications=安裝程式無法自動關閉所有應用程式。建議您先關閉所有正在使用待更新檔案的應用程式，再繼續安裝。
PrepareToInstallNeedsRestart=安裝程式必須重新啟動您的電腦。重新啟動後，請再次執行安裝程式以完成 [name] 的安裝。%n%n要立即重新啟動嗎？

; *** "Installing" wizard page
WizardInstalling=正在安裝
InstallingLabel=正在將 [name] 安裝到您的電腦，請稍候。

; *** "Setup Completed" wizard page
FinishedHeadingLabel=已完成 [name] 的安裝
FinishedLabelNoIcons=已在您的電腦上安裝 [name]。
FinishedLabel=已在您的電腦上安裝 [name]。您可以使用安裝時建立的捷徑啟動應用程式。
ClickFinish=按一下 [完成] 結束安裝程式。
FinishedRestartLabel=必須重新啟動電腦才能完成 [name] 的安裝。要立即重新啟動嗎？
FinishedRestartMessage=必須重新啟動電腦才能完成 [name] 的安裝。%n%n要立即重新啟動嗎？
ShowReadmeCheck=是，檢視 README 檔案
YesRadio=是，立即重新啟動電腦(&Y)
NoRadio=否，稍後再自行重新啟動電腦(&N)
; used for example as 'Run MyProg.exe'
RunEntryExec=執行 %1
; used for example as 'View Readme.txt'
RunEntryShellExec=檢視 %1

; *** "Setup Needs the Next Disk" stuff
ChangeDiskTitle=安裝程式需要下一張磁片
SelectDiskLabel2=請插入第 %1 張磁片，然後按一下 [確定]。%n%n如果檔案不在下方顯示的資料夾中，請輸入正確的路徑或按一下 [瀏覽]。
PathLabel=路徑(&P)：
FileNotInDir2=在「%2」中找不到檔案「%1」。請插入正確的磁片或選擇其他資料夾。
SelectDirectoryLabel=請指定下一張磁片的位置。

; *** Installation phase messages
SetupAborted=安裝未完成。%n%n請修正問題後再次執行安裝程式。
AbortRetryIgnoreSelectAction=選擇動作
AbortRetryIgnoreRetry=重試(&T)
AbortRetryIgnoreIgnore=忽略錯誤並繼續(&I)
AbortRetryIgnoreCancel=取消安裝
RetryCancelSelectAction=選擇動作
RetryCancelRetry=重試(&T)
RetryCancelCancel=取消

; *** Installation status messages
StatusClosingApplications=正在關閉應用程式…
StatusCreateDirs=正在建立目錄…
StatusExtractFiles=正在解壓縮檔案…
StatusDownloadFiles=正在下載檔案…
StatusCreateIcons=正在建立捷徑…
StatusCreateIniEntries=正在建立 INI 項目…
StatusCreateRegistryEntries=正在建立登錄項目…
StatusRegisterFiles=正在登錄檔案…
StatusSavingUninstall=正在儲存解除安裝資訊…
StatusRunProgram=正在完成安裝…
StatusRestartingApplications=正在重新啟動應用程式…
StatusRollback=正在復原變更…

; *** Misc. errors
ErrorInternal2=內部錯誤：%1
ErrorFunctionFailedNoCode=%1 失敗
ErrorFunctionFailed=%1 失敗，代碼 %2
ErrorFunctionFailedWithMessage=%1 失敗，代碼 %2。%n%3
ErrorExecutingProgram=無法執行檔案：%n%1

; *** Registry errors
ErrorRegOpenKey=開啟登錄機碼時發生錯誤：%n%1\%2
ErrorRegCreateKey=建立登錄機碼時發生錯誤：%n%1\%2
ErrorRegWriteKey=寫入登錄機碼時發生錯誤：%n%1\%2

; *** INI errors
ErrorIniEntry=在檔案「%1」中建立 INI 項目時發生錯誤。

; *** File copying errors
FileAbortRetryIgnoreSkipNotRecommended=略過此檔案（不建議）(&S)
FileAbortRetryIgnoreIgnoreNotRecommended=忽略錯誤並繼續（不建議）(&I)
SourceIsCorrupted=來源檔案已損毀
SourceDoesntExist=來源檔案「%1」不存在
SourceVerificationFailed=來源檔案驗證失敗：%1
VerificationSignatureDoesntExist=簽章檔「%1」不存在
VerificationSignatureInvalid=簽章檔「%1」無效
VerificationKeyNotFound=簽章檔「%1」使用未知的金鑰
VerificationFileNameIncorrect=檔案名稱不正確
VerificationFileTagIncorrect=檔案標記不正確
VerificationFileSizeIncorrect=檔案大小不正確
VerificationFileHashIncorrect=檔案雜湊值不正確
ExistingFileReadOnly2=現有檔案已設為唯讀，無法取代。
ExistingFileReadOnlyRetry=移除唯讀屬性並重試(&R)
ExistingFileReadOnlyKeepExisting=保留現有檔案(&K)
ErrorReadingExistingDest=讀取現有檔案時發生錯誤：
FileExistsSelectAction=選擇動作
FileExists2=檔案已存在。
FileExistsOverwriteExisting=覆寫現有檔案(&O)
FileExistsKeepExisting=保留現有檔案(&K)
FileExistsOverwriteOrKeepAll=對後續的衝突採取相同動作(&D)
ExistingFileNewerSelectAction=選擇動作
ExistingFileNewer2=現有檔案的版本比即將安裝的版本新。
ExistingFileNewerOverwriteExisting=覆寫現有檔案(&O)
ExistingFileNewerKeepExisting=保留現有檔案（建議）(&K)
ExistingFileNewerOverwriteOrKeepAll=對後續的衝突採取相同動作(&D)
ErrorChangingAttr=變更現有檔案的屬性時發生錯誤：
ErrorCreatingTemp=在目的地目錄中建立檔案時發生錯誤：
ErrorReadingSource=讀取來源檔案時發生錯誤：
ErrorCopying=複製檔案時發生錯誤：
ErrorDownloading=下載檔案時發生錯誤：
ErrorExtracting=解壓縮檔案時發生錯誤：
ErrorReplacingExistingFile=取代現有檔案時發生錯誤：
ErrorRestartReplace=RestartReplace 失敗：
ErrorRenamingTemp=重新命名目的地目錄中的檔案時發生錯誤：
ErrorRegisterServer=無法登錄 DLL/OCX：%1
ErrorRegSvr32Failed=RegSvr32 失敗，結束代碼為 %1
ErrorRegisterTypeLib=無法登錄型別程式庫：%1

; *** Uninstall display name markings
; used for example as 'My Program (32-bit)'
UninstallDisplayNameMark=%1 (%2)
; used for example as 'My Program (32-bit, All users)'
UninstallDisplayNameMarks=%1 (%2, %3)
UninstallDisplayNameMark32Bit=32 位元
UninstallDisplayNameMark64Bit=64 位元
UninstallDisplayNameMarkAllUsers=所有使用者
UninstallDisplayNameMarkCurrentUser=目前的使用者

; *** Post-installation errors
ErrorOpeningReadme=開啟 README 檔案時發生錯誤。
ErrorRestartingComputer=安裝程式無法重新啟動電腦。請手動重新啟動。

; *** Uninstaller messages
UninstallNotFound=檔案「%1」不存在，無法解除安裝。
UninstallOpenError=無法開啟檔案「%1」，因此無法解除安裝
UninstallUnsupportedVer=此版本的解除安裝程式無法辨識解除安裝記錄檔「%1」的格式，因此無法解除安裝
UninstallUnknownEntry=解除安裝記錄中有未知的項目 (%1)
ConfirmUninstall=確定要完整移除 %1 及其所有元件嗎？
UninstallOnlyOnWin64=只能在 64 位元 Windows 上解除安裝此程式。
OnlyAdminCanUninstall=只有具備系統管理員權限的使用者才能解除安裝此程式。
UninstallStatusLabel=正在從您的電腦移除 %1，請稍候。
UninstalledAll=已從您的電腦移除 %1。
UninstalledMost=已解除安裝 %1。%n%n部分項目無法移除。您可以手動移除這些項目。
UninstalledAndNeedsRestart=必須重新啟動電腦才能完成 %1 的解除安裝。%n%n要立即重新啟動嗎？
UninstallDataCorrupted=檔案「%1」已損毀，無法解除安裝

; *** Uninstallation phase messages
ConfirmDeleteSharedFileTitle=要移除共用檔案嗎？
ConfirmDeleteSharedFile2=系統顯示目前沒有程式使用下列共用檔案。要讓解除安裝程式移除此檔案嗎？%n%n若仍有程式使用此檔案，移除後可能會導致這些程式無法正常運作。若不確定，請選擇 [否]。保留此檔案不會影響系統。
SharedFileNameLabel=檔案名稱：
SharedFileLocationLabel=位置：
WizardUninstalling=解除安裝進度
StatusUninstalling=正在解除安裝 %1…

; *** Shutdown block reasons
ShutdownBlockReasonInstallingApp=正在安裝 %1。
ShutdownBlockReasonUninstallingApp=正在解除安裝 %1。

; The custom messages below aren't used by Setup itself, but if you make
; use of them in your scripts, you'll want to translate them.

[CustomMessages]

NameAndVersion=%1 %2 版
AdditionalIcons=其他捷徑：
CreateDesktopIcon=建立桌面捷徑(&D)
CreateQuickLaunchIcon=建立快速啟動捷徑(&Q)
ProgramOnTheWeb=%1 網站
UninstallProgram=解除安裝 %1
LaunchProgram=啟動 %1
AssocFileExtension=將 %1 與 %2 副檔名建立關聯(&A)
AssocingFileExtension=正在將 %1 與 %2 副檔名建立關聯…
AutoStartProgramGroupDescription=啟動：
AutoStartProgram=自動啟動 %1
AddonHostProgramNotFound=在您選擇的資料夾中找不到 %1。%n%n仍要繼續嗎？
