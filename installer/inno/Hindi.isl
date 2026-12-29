; Hindi translation for TabSpace, based on Inno Setup 6.7.3 Files/Default.isl.
; https://github.com/jrsoftware/issrc/blob/is-6_7_3/Files/Default.isl
; Modified language resource. See LICENSE.txt in this directory.

[LangOptions]
LanguageName=हिन्दी
LanguageID=$0439
LanguageCodePage=0

[Messages]

; *** Application titles
SetupAppTitle=सेटअप
SetupWindowTitle=सेटअप - %1
UninstallAppTitle=अनइंस्टॉल करें
UninstallAppFullTitle=%1 को अनइंस्टॉल करें

; *** Misc. common
InformationTitle=जानकारी
ConfirmTitle=पुष्टि करें
ErrorTitle=त्रुटि

; *** SetupLdr messages
SetupLdrStartupMessage=इससे %1 इंस्टॉल होगा। क्या आप आगे बढ़ना चाहते हैं?
LdrCannotCreateTemp=अस्थायी फ़ाइल नहीं बनाई जा सकी। सेटअप रोक दिया गया
LdrCannotExecTemp=अस्थायी फ़ोल्डर में फ़ाइल नहीं चलाई जा सकी। सेटअप रोक दिया गया
HelpTextNote=

; *** Startup error messages
LastErrorMessage=%1.%n%nत्रुटि %2: %3
SetupFileMissing=इंस्टॉलेशन फ़ोल्डर में %1 फ़ाइल नहीं है। समस्या ठीक करें या प्रोग्राम की नई कॉपी लें।
SetupFileCorrupt=सेटअप की फ़ाइलें खराब हैं। प्रोग्राम की नई कॉपी लें।
SetupFileCorruptOrWrongVer=सेटअप की फ़ाइलें खराब हैं या सेटअप के इस संस्करण के साथ काम नहीं करतीं। समस्या ठीक करें या प्रोग्राम की नई कॉपी लें।
InvalidParameter=कमांड लाइन पर अमान्य पैरामीटर दिया गया है:%n%n%1
SetupAlreadyRunning=सेटअप पहले से चल रहा है।
WindowsVersionNotSupported=यह प्रोग्राम आपके कंप्यूटर पर चल रहे Windows के संस्करण के साथ काम नहीं करता।
WindowsServicePackRequired=इस प्रोग्राम के लिए %1 का सर्विस पैक %2 या उसके बाद का संस्करण ज़रूरी है।
NotOnThisPlatform=यह प्रोग्राम %1 पर नहीं चलेगा।
OnlyOnThisPlatform=यह प्रोग्राम %1 पर ही चलाएँ।
OnlyOnTheseArchitectures=यह प्रोग्राम सिर्फ़ Windows के उन संस्करणों पर इंस्टॉल हो सकता है जो इन प्रोसेसर आर्किटेक्चर के लिए बने हैं:%n%n%1
WinVersionTooLowError=इस प्रोग्राम के लिए %1 का संस्करण %2 या उससे नया संस्करण ज़रूरी है।
WinVersionTooHighError=यह प्रोग्राम %1 के संस्करण %2 या उससे नए संस्करण पर इंस्टॉल नहीं हो सकता।
AdminPrivilegesRequired=यह प्रोग्राम इंस्टॉल करने के लिए व्यवस्थापक के रूप में साइन इन करें।
PowerUserPrivilegesRequired=यह प्रोग्राम इंस्टॉल करने के लिए व्यवस्थापक या Power Users समूह के सदस्य के रूप में साइन इन करें।
SetupAppRunningError=सेटअप ने पाया कि %1 अभी चल रहा है।%n%nइस प्रोग्राम की सभी चल रही कॉपियाँ बंद करें। फिर आगे बढ़ने के लिए ठीक है या बाहर निकलने के लिए रद्द करें पर क्लिक करें।
UninstallAppRunningError=अनइंस्टॉल करते समय पता चला कि %1 अभी चल रहा है।%n%nइस प्रोग्राम की सभी चल रही कॉपियाँ बंद करें। फिर आगे बढ़ने के लिए ठीक है या बाहर निकलने के लिए रद्द करें पर क्लिक करें।

; *** Startup questions
PrivilegesRequiredOverrideTitle=इंस्टॉलेशन का तरीका चुनें
PrivilegesRequiredOverrideInstruction=इंस्टॉल करने का तरीका चुनें
PrivilegesRequiredOverrideText1=आप %1 को सभी उपयोगकर्ताओं के लिए (व्यवस्थापक के अधिकार ज़रूरी हैं) या सिर्फ़ अपने लिए इंस्टॉल कर सकते हैं।
PrivilegesRequiredOverrideText2=आप %1 को सिर्फ़ अपने लिए या सभी उपयोगकर्ताओं के लिए (व्यवस्थापक के अधिकार ज़रूरी हैं) इंस्टॉल कर सकते हैं।
PrivilegesRequiredOverrideAllUsers=सभी उपयोगकर्ताओं के लिए इंस्टॉल करें (&A)
PrivilegesRequiredOverrideAllUsersRecommended=सभी उपयोगकर्ताओं के लिए इंस्टॉल करें (सुझाया गया) (&A)
PrivilegesRequiredOverrideCurrentUser=सिर्फ़ मेरे लिए इंस्टॉल करें (&M)
PrivilegesRequiredOverrideCurrentUserRecommended=सिर्फ़ मेरे लिए इंस्टॉल करें (सुझाया गया) (&M)

; *** Misc. errors
ErrorCreatingDir=सेटअप “%1” फ़ोल्डर नहीं बना सका
ErrorTooManyFilesInDir=“%1” फ़ोल्डर में पहले से बहुत ज़्यादा फ़ाइलें हैं, इसलिए नई फ़ाइल नहीं बनाई जा सकी

; *** Setup common messages
ExitSetupTitle=सेटअप से बाहर निकलें
ExitSetupMessage=सेटअप पूरा नहीं हुआ है। अभी बाहर निकलने पर प्रोग्राम इंस्टॉल नहीं होगा।%n%nइंस्टॉलेशन पूरा करने के लिए आप बाद में सेटअप फिर चला सकते हैं।%n%nसेटअप से बाहर निकलें?
AboutSetupMenuItem=सेटअप के बारे में… (&A)
AboutSetupTitle=सेटअप के बारे में
AboutSetupMessage=%1 संस्करण %2%n%3%n%n%1 का होम पेज:%n%4
AboutSetupNote=
TranslatorNote=

; *** Buttons
ButtonBack=< पीछे (&B)
ButtonNext=आगे (&N) >
ButtonInstall=इंस्टॉल करें (&I)
ButtonOK=ठीक है
ButtonCancel=रद्द करें
ButtonYes=हाँ (&Y)
ButtonYesToAll=सभी के लिए हाँ (&A)
ButtonNo=नहीं (&N)
ButtonNoToAll=सभी के लिए नहीं (&O)
ButtonFinish=समाप्त करें (&F)
ButtonBrowse=ब्राउज़ करें… (&B)
ButtonWizardBrowse=ब्राउज़ करें… (&R)
ButtonNewFolder=नया फ़ोल्डर बनाएँ (&M)

; *** "Select Language" dialog messages
SelectLanguageTitle=सेटअप की भाषा चुनें
SelectLanguageLabel=इंस्टॉलेशन के दौरान इस्तेमाल की जाने वाली भाषा चुनें।

; *** Common wizard text
ClickNext=जारी रखने के लिए आगे या सेटअप से बाहर निकलने के लिए रद्द करें पर क्लिक करें।
BeveledLabel=
BrowseDialogTitle=फ़ोल्डर खोजें
BrowseDialogLabel=नीचे दी गई सूची में फ़ोल्डर चुनें और ठीक है पर क्लिक करें।
NewFolderName=नया फ़ोल्डर

; *** "Welcome" wizard page
WelcomeLabel1=[name] सेटअप विज़ार्ड में आपका स्वागत है
WelcomeLabel2=इससे आपके कंप्यूटर पर [name/ver] इंस्टॉल होगा।%n%nआगे बढ़ने से पहले बाकी सभी ऐप बंद कर लेना बेहतर है।

; *** "Password" wizard page
WizardPassword=पासवर्ड
PasswordLabel1=इस इंस्टॉलेशन के लिए पासवर्ड ज़रूरी है।
PasswordLabel3=पासवर्ड डालें और आगे पर क्लिक करें। पासवर्ड में बड़े और छोटे अक्षर अलग माने जाते हैं।
PasswordEditLabel=पासवर्ड (&P):
IncorrectPassword=आपने गलत पासवर्ड डाला है। फिर कोशिश करें।

; *** "License Agreement" wizard page
WizardLicense=लाइसेंस अनुबंध
LicenseLabel=आगे बढ़ने से पहले नीचे दी गई ज़रूरी जानकारी पढ़ें।
LicenseLabel3=नीचे दिया गया लाइसेंस अनुबंध पढ़ें। इंस्टॉलेशन जारी रखने के लिए आपको इसकी शर्तें स्वीकार करनी होंगी।
LicenseAccepted=मुझे अनुबंध स्वीकार है (&A)
LicenseNotAccepted=मुझे अनुबंध स्वीकार नहीं है (&D)

; *** "Information" wizard pages
WizardInfoBefore=जानकारी
InfoBeforeLabel=आगे बढ़ने से पहले नीचे दी गई ज़रूरी जानकारी पढ़ें।
InfoBeforeClickLabel=जब आप सेटअप जारी रखने के लिए तैयार हों, तो आगे पर क्लिक करें।
WizardInfoAfter=जानकारी
InfoAfterLabel=आगे बढ़ने से पहले नीचे दी गई ज़रूरी जानकारी पढ़ें।
InfoAfterClickLabel=जब आप सेटअप जारी रखने के लिए तैयार हों, तो आगे पर क्लिक करें।

; *** "User Information" wizard page
WizardUserInfo=उपयोगकर्ता की जानकारी
UserInfoDesc=अपनी जानकारी भरें।
UserInfoName=उपयोगकर्ता नाम (&U):
UserInfoOrg=संगठन (&O):
UserInfoSerial=सीरियल नंबर (&S):
UserInfoNameRequired=नाम भरना ज़रूरी है।

; *** "Select Destination Location" wizard page
WizardSelectDir=इंस्टॉलेशन का स्थान चुनें
SelectDirDesc=[name] कहाँ इंस्टॉल करें?
SelectDirLabel3=सेटअप [name] को इस फ़ोल्डर में इंस्टॉल करेगा।
SelectDirBrowseLabel=जारी रखने के लिए आगे पर क्लिक करें। कोई और फ़ोल्डर चुनने के लिए ब्राउज़ करें पर क्लिक करें।
DiskSpaceGBLabel=डिस्क पर कम से कम [gb] GB खाली जगह चाहिए।
DiskSpaceMBLabel=डिस्क पर कम से कम [mb] MB खाली जगह चाहिए।
CannotInstallToNetworkDrive=नेटवर्क ड्राइव पर इंस्टॉल नहीं किया जा सकता।
CannotInstallToUNCPath=UNC पथ पर इंस्टॉल नहीं किया जा सकता।
InvalidPath=ड्राइव अक्षर सहित पूरा पथ डालें, जैसे:%n%nC:\APP%n%nया इस रूप में UNC पथ डालें:%n%n\\server\share
InvalidDrive=चुनी गई ड्राइव या UNC शेयर मौजूद नहीं है या उस तक पहुँच नहीं है। दूसरा विकल्प चुनें।
DiskSpaceWarningTitle=डिस्क पर पर्याप्त जगह नहीं है
DiskSpaceWarning=इंस्टॉल करने के लिए कम से कम %1 KB खाली जगह चाहिए, लेकिन चुनी गई ड्राइव पर केवल %2 KB उपलब्ध है।%n%nफिर भी जारी रखें?
DirNameTooLong=फ़ोल्डर का नाम या पथ बहुत लंबा है।
InvalidDirName=फ़ोल्डर का नाम मान्य नहीं है।
BadDirName32=फ़ोल्डर के नाम में ये वर्ण नहीं हो सकते:%n%n%1
DirExistsTitle=फ़ोल्डर पहले से मौजूद है
DirExists=यह फ़ोल्डर पहले से मौजूद है:%n%n%1%n%nफिर भी इसी फ़ोल्डर में इंस्टॉल करें?
DirDoesntExistTitle=फ़ोल्डर मौजूद नहीं है
DirDoesntExist=यह फ़ोल्डर मौजूद नहीं है:%n%n%1%n%nक्या इसे बनाया जाए?

; *** "Select Components" wizard page
WizardSelectComponents=घटक चुनें
SelectComponentsDesc=कौन से घटक इंस्टॉल करें?
SelectComponentsLabel2=जो घटक इंस्टॉल करने हैं उन्हें चुनें और जो नहीं चाहिए उनका चयन हटाएँ। फिर आगे पर क्लिक करें।
FullInstallation=पूरा इंस्टॉलेशन
CompactInstallation=कम जगह वाला इंस्टॉलेशन
CustomInstallation=अपनी पसंद के अनुसार इंस्टॉलेशन
NoUninstallWarningTitle=घटक पहले से मौजूद हैं
NoUninstallWarning=सेटअप ने पाया कि ये घटक आपके कंप्यूटर पर पहले से इंस्टॉल हैं:%n%n%1%n%nइनका चयन हटाने से ये अनइंस्टॉल नहीं होंगे।%n%nफिर भी जारी रखें?
ComponentSize1=%1 KB
ComponentSize2=%1 MB
ComponentsDiskSpaceGBLabel=चुने गए घटकों के लिए डिस्क पर कम से कम [gb] GB जगह चाहिए।
ComponentsDiskSpaceMBLabel=चुने गए घटकों के लिए डिस्क पर कम से कम [mb] MB जगह चाहिए।

; *** "Select Additional Tasks" wizard page
WizardSelectTasks=अतिरिक्त कार्य चुनें
SelectTasksDesc=और कौन से कार्य करने हैं?
SelectTasksLabel2=[name] इंस्टॉल करते समय सेटअप से जो अतिरिक्त कार्य करवाने हैं उन्हें चुनें, फिर आगे पर क्लिक करें।

; *** "Select Start Menu Folder" wizard page
WizardSelectProgramGroup=स्टार्ट मेनू का फ़ोल्डर चुनें
SelectStartMenuFolderDesc=प्रोग्राम के शॉर्टकट कहाँ बनाएँ?
SelectStartMenuFolderLabel3=सेटअप स्टार्ट मेनू के इस फ़ोल्डर में प्रोग्राम के शॉर्टकट बनाएगा।
SelectStartMenuFolderBrowseLabel=जारी रखने के लिए आगे पर क्लिक करें। कोई और फ़ोल्डर चुनने के लिए ब्राउज़ करें पर क्लिक करें।
MustEnterGroupName=फ़ोल्डर का नाम भरना ज़रूरी है।
GroupNameTooLong=फ़ोल्डर का नाम या पथ बहुत लंबा है।
InvalidGroupName=फ़ोल्डर का नाम मान्य नहीं है।
BadGroupName=फ़ोल्डर के नाम में ये वर्ण नहीं हो सकते:%n%n%1
NoProgramGroupCheck2=स्टार्ट मेनू में फ़ोल्डर न बनाएँ (&D)

; *** "Ready to Install" wizard page
WizardReady=इंस्टॉल करने के लिए तैयार
ReadyLabel1=सेटअप आपके कंप्यूटर पर [name] इंस्टॉल करने के लिए तैयार है।
ReadyLabel2a=जारी रखने के लिए इंस्टॉल करें पर क्लिक करें। सेटिंग्स देखने या बदलने के लिए पीछे पर क्लिक करें।
ReadyLabel2b=जारी रखने के लिए इंस्टॉल करें पर क्लिक करें।
ReadyMemoUserInfo=उपयोगकर्ता की जानकारी:
ReadyMemoDir=इंस्टॉलेशन का स्थान:
ReadyMemoType=सेटअप का प्रकार:
ReadyMemoComponents=चुने गए घटक:
ReadyMemoGroup=स्टार्ट मेनू का फ़ोल्डर:
ReadyMemoTasks=अतिरिक्त कार्य:

; *** TDownloadWizardPage wizard page and DownloadTemporaryFile
DownloadingLabel2=फ़ाइलें डाउनलोड हो रही हैं…
ButtonStopDownload=डाउनलोड रोकें (&S)
StopDownload=क्या आप वाकई डाउनलोड रोकना चाहते हैं?
ErrorDownloadAborted=डाउनलोड रोक दिया गया
ErrorDownloadFailed=डाउनलोड नहीं हो सका: %1 %2
ErrorDownloadSizeFailed=आकार का पता नहीं चल सका: %1 %2
ErrorProgress=प्रगति का मान अमान्य है: %2 में से %1
ErrorFileSize=फ़ाइल का आकार अमान्य है: %1 की जगह %2 मिला

; *** TExtractionWizardPage wizard page and ExtractArchive
ExtractingLabel=फ़ाइलें निकाली जा रही हैं…
ButtonStopExtraction=फ़ाइलें निकालना रोकें (&S)
StopExtraction=क्या आप वाकई फ़ाइलें निकालना रोकना चाहते हैं?
ErrorExtractionAborted=फ़ाइलें निकालना रोक दिया गया
ErrorExtractionFailed=फ़ाइलें नहीं निकाली जा सकीं: %1

; *** Archive extraction failure details
ArchiveIncorrectPassword=पासवर्ड गलत है
ArchiveIsCorrupted=संग्रह फ़ाइल खराब है
ArchiveUnsupportedFormat=संग्रह फ़ाइल का यह फ़ॉर्मैट समर्थित नहीं है

; *** "Preparing to Install" wizard page
WizardPreparing=इंस्टॉलेशन की तैयारी
PreparingDesc=सेटअप आपके कंप्यूटर पर [name] इंस्टॉल करने की तैयारी कर रहा है।
PreviousInstallNotCompleted=पिछले प्रोग्राम को इंस्टॉल करने या हटाने का काम पूरा नहीं हुआ था। उसे पूरा करने के लिए कंप्यूटर को रीस्टार्ट करना होगा।%n%nरीस्टार्ट करने के बाद [name] का इंस्टॉलेशन पूरा करने के लिए सेटअप फिर चलाएँ।
CannotContinue=सेटअप आगे नहीं बढ़ सकता। बाहर निकलने के लिए रद्द करें पर क्लिक करें।
ApplicationsFound=इन ऐप में ऐसी फ़ाइलें इस्तेमाल हो रही हैं जिन्हें सेटअप को अपडेट करना है। बेहतर होगा कि आप सेटअप को ये ऐप अपने आप बंद करने दें।
ApplicationsFound2=इन ऐप में ऐसी फ़ाइलें इस्तेमाल हो रही हैं जिन्हें सेटअप को अपडेट करना है। बेहतर होगा कि आप सेटअप को ये ऐप अपने आप बंद करने दें। इंस्टॉलेशन पूरा होने पर सेटअप इन ऐप को फिर से खोलने की कोशिश करेगा।
CloseApplications=ऐप अपने आप बंद करें (&A)
DontCloseApplications=ऐप बंद न करें (&D)
ErrorCloseApplications=सेटअप सभी ऐप अपने आप बंद नहीं कर सका। आगे बढ़ने से पहले उन सभी ऐप को बंद कर दें जो अपडेट की जाने वाली फ़ाइलें इस्तेमाल कर रहे हैं।
PrepareToInstallNeedsRestart=सेटअप को आपका कंप्यूटर रीस्टार्ट करना होगा। रीस्टार्ट करने के बाद [name] का इंस्टॉलेशन पूरा करने के लिए सेटअप फिर चलाएँ।%n%nअभी रीस्टार्ट करें?

; *** "Installing" wizard page
WizardInstalling=इंस्टॉल हो रहा है
InstallingLabel=कृपया प्रतीक्षा करें। सेटअप आपके कंप्यूटर पर [name] इंस्टॉल कर रहा है।

; *** "Setup Completed" wizard page
FinishedHeadingLabel=[name] सेटअप विज़ार्ड का अंतिम चरण
FinishedLabelNoIcons=आपके कंप्यूटर पर [name] इंस्टॉल हो गया है।
FinishedLabel=आपके कंप्यूटर पर [name] इंस्टॉल हो गया है। बनाए गए शॉर्टकट से ऐप खोलें।
ClickFinish=सेटअप से बाहर निकलने के लिए समाप्त करें पर क्लिक करें।
FinishedRestartLabel=[name] का इंस्टॉलेशन पूरा करने के लिए सेटअप को आपका कंप्यूटर रीस्टार्ट करना होगा। अभी रीस्टार्ट करें?
FinishedRestartMessage=[name] का इंस्टॉलेशन पूरा करने के लिए सेटअप को आपका कंप्यूटर रीस्टार्ट करना होगा।%n%nअभी रीस्टार्ट करें?
ShowReadmeCheck=हाँ, README फ़ाइल दिखाएँ
YesRadio=हाँ, कंप्यूटर अभी रीस्टार्ट करें (&Y)
NoRadio=नहीं, कंप्यूटर बाद में रीस्टार्ट करें (&N)
RunEntryExec=%1 चलाएँ
RunEntryShellExec=%1 देखें

; *** "Setup Needs the Next Disk" stuff
ChangeDiskTitle=सेटअप को अगली डिस्क चाहिए
SelectDiskLabel2=डिस्क %1 डालें और ठीक है पर क्लिक करें।%n%nअगर इस डिस्क की फ़ाइलें नीचे दिखाए गए फ़ोल्डर के बजाय किसी और फ़ोल्डर में हैं, तो सही पथ डालें या ब्राउज़ करें पर क्लिक करें।
PathLabel=पथ (&P):
FileNotInDir2=“%2” में “%1” फ़ाइल नहीं मिली। सही डिस्क डालें या दूसरा फ़ोल्डर चुनें।
SelectDirectoryLabel=अगली डिस्क का स्थान बताएँ।

; *** Installation phase messages
SetupAborted=सेटअप पूरा नहीं हुआ।%n%nसमस्या ठीक करके सेटअप फिर चलाएँ।
AbortRetryIgnoreSelectAction=कार्रवाई चुनें
AbortRetryIgnoreRetry=फिर कोशिश करें (&T)
AbortRetryIgnoreIgnore=त्रुटि को अनदेखा करके जारी रखें (&I)
AbortRetryIgnoreCancel=इंस्टॉलेशन रद्द करें
RetryCancelSelectAction=कार्रवाई चुनें
RetryCancelRetry=फिर कोशिश करें (&T)
RetryCancelCancel=रद्द करें

; *** Installation status messages
StatusClosingApplications=ऐप बंद किए जा रहे हैं…
StatusCreateDirs=फ़ोल्डर बनाए जा रहे हैं…
StatusExtractFiles=फ़ाइलें निकाली जा रही हैं…
StatusDownloadFiles=फ़ाइलें डाउनलोड हो रही हैं…
StatusCreateIcons=शॉर्टकट बनाए जा रहे हैं…
StatusCreateIniEntries=INI प्रविष्टियाँ बनाई जा रही हैं…
StatusCreateRegistryEntries=रजिस्ट्री प्रविष्टियाँ बनाई जा रही हैं…
StatusRegisterFiles=फ़ाइलें पंजीकृत की जा रही हैं…
StatusSavingUninstall=अनइंस्टॉल करने की जानकारी सहेजी जा रही है…
StatusRunProgram=इंस्टॉलेशन पूरा हो रहा है…
StatusRestartingApplications=ऐप फिर से खोले जा रहे हैं…
StatusRollback=बदलाव वापस लिए जा रहे हैं…

; *** Misc. errors
ErrorInternal2=आंतरिक त्रुटि: %1
ErrorFunctionFailedNoCode=%1 विफल रहा
ErrorFunctionFailed=%1 विफल रहा, कोड %2
ErrorFunctionFailedWithMessage=%1 विफल रहा, कोड %2।%n%3
ErrorExecutingProgram=फ़ाइल नहीं चलाई जा सकी:%n%1

; *** Registry errors
ErrorRegOpenKey=रजिस्ट्री कुंजी खोलने में त्रुटि:%n%1\%2
ErrorRegCreateKey=रजिस्ट्री कुंजी बनाने में त्रुटि:%n%1\%2
ErrorRegWriteKey=रजिस्ट्री कुंजी में लिखने में त्रुटि:%n%1\%2

; *** INI errors
ErrorIniEntry=“%1” फ़ाइल में INI प्रविष्टि बनाने में त्रुटि हुई।

; *** File copying errors
FileAbortRetryIgnoreSkipNotRecommended=यह फ़ाइल छोड़ें (सुझाया नहीं जाता) (&S)
FileAbortRetryIgnoreIgnoreNotRecommended=त्रुटि को अनदेखा करके जारी रखें (सुझाया नहीं जाता) (&I)
SourceIsCorrupted=स्रोत फ़ाइल खराब है
SourceDoesntExist=स्रोत फ़ाइल “%1” मौजूद नहीं है
SourceVerificationFailed=स्रोत फ़ाइल सत्यापित नहीं हो सकी: %1
VerificationSignatureDoesntExist=हस्ताक्षर फ़ाइल “%1” मौजूद नहीं है
VerificationSignatureInvalid=हस्ताक्षर फ़ाइल “%1” अमान्य है
VerificationKeyNotFound=हस्ताक्षर फ़ाइल “%1” में अज्ञात कुंजी का इस्तेमाल हुआ है
VerificationFileNameIncorrect=फ़ाइल का नाम गलत है
VerificationFileTagIncorrect=फ़ाइल का टैग गलत है
VerificationFileSizeIncorrect=फ़ाइल का आकार गलत है
VerificationFileHashIncorrect=फ़ाइल का हैश गलत है
ExistingFileReadOnly2=मौजूदा फ़ाइल बदली नहीं जा सकी क्योंकि यह सिर्फ़ पढ़ने के लिए है।
ExistingFileReadOnlyRetry=सिर्फ़ पढ़ने का प्रतिबंध हटाकर फिर कोशिश करें (&R)
ExistingFileReadOnlyKeepExisting=मौजूदा फ़ाइल रखें (&K)
ErrorReadingExistingDest=मौजूदा फ़ाइल पढ़ते समय त्रुटि हुई:
FileExistsSelectAction=कार्रवाई चुनें
FileExists2=फ़ाइल पहले से मौजूद है।
FileExistsOverwriteExisting=मौजूदा फ़ाइल बदलें (&O)
FileExistsKeepExisting=मौजूदा फ़ाइल रखें (&K)
FileExistsOverwriteOrKeepAll=आगे भी ऐसे मामलों में यही करें (&D)
ExistingFileNewerSelectAction=कार्रवाई चुनें
ExistingFileNewer2=मौजूदा फ़ाइल उस फ़ाइल से नई है जिसे सेटअप इंस्टॉल करना चाहता है।
ExistingFileNewerOverwriteExisting=मौजूदा फ़ाइल बदलें (&O)
ExistingFileNewerKeepExisting=मौजूदा फ़ाइल रखें (सुझाया गया) (&K)
ExistingFileNewerOverwriteOrKeepAll=आगे भी ऐसे मामलों में यही करें (&D)
ErrorChangingAttr=मौजूदा फ़ाइल की विशेषताएँ बदलते समय त्रुटि हुई:
ErrorCreatingTemp=गंतव्य फ़ोल्डर में फ़ाइल बनाते समय त्रुटि हुई:
ErrorReadingSource=स्रोत फ़ाइल पढ़ते समय त्रुटि हुई:
ErrorCopying=फ़ाइल कॉपी करते समय त्रुटि हुई:
ErrorDownloading=फ़ाइल डाउनलोड करते समय त्रुटि हुई:
ErrorExtracting=संग्रह से फ़ाइलें निकालते समय त्रुटि हुई:
ErrorReplacingExistingFile=मौजूदा फ़ाइल बदलते समय त्रुटि हुई:
ErrorRestartReplace=RestartReplace विफल रहा:
ErrorRenamingTemp=गंतव्य फ़ोल्डर में फ़ाइल का नाम बदलते समय त्रुटि हुई:
ErrorRegisterServer=DLL/OCX पंजीकृत नहीं हो सका: %1
ErrorRegSvr32Failed=RegSvr32 विफल रहा। निकास कोड %1
ErrorRegisterTypeLib=टाइप लाइब्रेरी पंजीकृत नहीं हो सकी: %1

; *** Uninstall display name markings
UninstallDisplayNameMark=%1 (%2)
UninstallDisplayNameMarks=%1 (%2, %3)
UninstallDisplayNameMark32Bit=32-बिट
UninstallDisplayNameMark64Bit=64-बिट
UninstallDisplayNameMarkAllUsers=सभी उपयोगकर्ता
UninstallDisplayNameMarkCurrentUser=वर्तमान उपयोगकर्ता

; *** Post-installation errors
ErrorOpeningReadme=README फ़ाइल खोलते समय त्रुटि हुई।
ErrorRestartingComputer=सेटअप कंप्यूटर को रीस्टार्ट नहीं कर सका। कृपया खुद रीस्टार्ट करें।

; *** Uninstaller messages
UninstallNotFound=“%1” फ़ाइल मौजूद नहीं है। अनइंस्टॉल नहीं हो सकता।
UninstallOpenError=“%1” फ़ाइल नहीं खोली जा सकी। अनइंस्टॉल नहीं हो सकता
UninstallUnsupportedVer=अनइंस्टॉलर का यह संस्करण “%1” अनइंस्टॉल लॉग फ़ाइल का फ़ॉर्मैट नहीं पहचानता। अनइंस्टॉल नहीं हो सकता
UninstallUnknownEntry=अनइंस्टॉल लॉग में अज्ञात प्रविष्टि (%1) मिली
ConfirmUninstall=क्या आप वाकई %1 और उसके सभी घटक पूरी तरह हटाना चाहते हैं?
UninstallOnlyOnWin64=इसे केवल 64-बिट Windows पर अनइंस्टॉल किया जा सकता है।
OnlyAdminCanUninstall=केवल व्यवस्थापक के अधिकार वाला उपयोगकर्ता ही इसे अनइंस्टॉल कर सकता है।
UninstallStatusLabel=कृपया प्रतीक्षा करें। आपके कंप्यूटर से %1 हटाया जा रहा है।
UninstalledAll=आपके कंप्यूटर से %1 हटा दिया गया है।
UninstalledMost=%1 अनइंस्टॉल हो गया है।%n%nकुछ आइटम नहीं हटाए जा सके। आप उन्हें खुद हटा सकते हैं।
UninstalledAndNeedsRestart=%1 को पूरी तरह अनइंस्टॉल करने के लिए कंप्यूटर रीस्टार्ट करना होगा।%n%nअभी रीस्टार्ट करें?
UninstallDataCorrupted=“%1” फ़ाइल खराब है। अनइंस्टॉल नहीं हो सकता

; *** Uninstallation phase messages
ConfirmDeleteSharedFileTitle=साझा फ़ाइल हटाएँ?
ConfirmDeleteSharedFile2=सिस्टम के अनुसार अब कोई भी प्रोग्राम इस साझा फ़ाइल का इस्तेमाल नहीं कर रहा है। क्या अनइंस्टॉल करते समय यह फ़ाइल हटा दें?%n%nअगर कोई प्रोग्राम अब भी इस फ़ाइल का इस्तेमाल करता है, तो इसे हटाने से वह ठीक से काम नहीं कर पाएगा। संदेह हो तो “नहीं” चुनें। फ़ाइल को सिस्टम पर रहने देने से कोई नुकसान नहीं होगा।
SharedFileNameLabel=फ़ाइल का नाम:
SharedFileLocationLabel=स्थान:
WizardUninstalling=अनइंस्टॉल की स्थिति
StatusUninstalling=%1 हटाया जा रहा है…

; *** Shutdown block reasons
ShutdownBlockReasonInstallingApp=%1 इंस्टॉल हो रहा है।
ShutdownBlockReasonUninstallingApp=%1 अनइंस्टॉल हो रहा है।


[CustomMessages]

NameAndVersion=%1 संस्करण %2
AdditionalIcons=अतिरिक्त शॉर्टकट:
CreateDesktopIcon=डेस्कटॉप पर शॉर्टकट बनाएँ (&D)
CreateQuickLaunchIcon=क्विक लॉन्च में शॉर्टकट बनाएँ (&Q)
ProgramOnTheWeb=वेब पर %1
UninstallProgram=%1 अनइंस्टॉल करें
LaunchProgram=%1 खोलें
AssocFileExtension=%1 को %2 फ़ाइल एक्सटेंशन से जोड़ें (&A)
AssocingFileExtension=%1 को %2 फ़ाइल एक्सटेंशन से जोड़ा जा रहा है…
AutoStartProgramGroupDescription=स्टार्टअप:
AutoStartProgram=%1 अपने आप शुरू करें
AddonHostProgramNotFound=चुने गए फ़ोल्डर में %1 नहीं मिला।%n%nफिर भी जारी रखें?
