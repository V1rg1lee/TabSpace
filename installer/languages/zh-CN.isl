; Texts of the installer of TabSpace that Inno Setup does not have. English is the reference: see TRANSLATING.md.
; A translation is a copy of this file named after the language, such as fr.isl, in UTF-8. Names on the left never change.
; %1 is replaced: keep it. %n is a new line.

[CustomMessages]
PresetTitle=选择初始配置
PresetAbout=你可以在下一页逐项调整，也可以稍后在 TabSpace 菜单中更改。
PresetStandard=标准（推荐）%n启用标签页、拆分视图、Mission Control 和快捷键。Alt+Tab 和任务栏仍由 Windows 管理。
PresetEnhanced=增强%n除标准功能外，按 Alt+Tab 可查看窗口组，每个窗口组在任务栏上共用一个按钮。

LanguageTitle=TabSpace 语言
LanguageAbout=可以选择与安装程序不同的语言，之后随时可以更改。

GroupShortcuts=快捷方式：
TaskStartMenu=开始菜单（含还原窗口的快捷方式）
TaskDesktop=桌面
GroupWindows=与 Windows 集成（可在 TabSpace 菜单中逐项关闭）：
TaskStartup=登录时启动 TabSpace
TaskAltTab=按 Alt+Tab 显示 TabSpace 窗口组
TaskTaskbar=每个窗口组共用一个任务栏按钮
GroupExperimental=实验性功能：
TaskScreenSpaces=每个屏幕使用独立空间

ShortcutRecovery=还原我的窗口 (TabSpace)
Launch=启动 TabSpace

MemoLanguage=TabSpace 语言：
MemoRunning=TabSpace 正在运行
MemoRunningText=在进行任何更改之前，TabSpace 将还原所有窗口并退出。
MemoOther=另一个 TabSpace 副本正在运行
MemoOtherText=%1%n该副本将还原所有窗口并退出，原位置和设置保持不变。本次安装将使用独立的设置。
MemoStartup=随 Windows 启动
MemoStartupText=安装后将改为启动此副本，取代当前随 Windows 启动的副本：%n%1

FolderPortable=此文件夹中已有 TabSpace 便携版。请选择其他文件夹，现有副本将保持不变。
FolderOther=TabSpace 已安装在其他文件夹中：%n%n%1%n%n如需更改安装文件夹，请先卸载。
FolderProtected=TabSpace 需要在程序所在的文件夹中保存设置，但无法写入此文件夹。请选择你自己的文件夹。

NotStopped=TabSpace 仍在运行。未进行任何更改。%n%n请从时钟旁的图标菜单中选择“全部还原并退出”，然后重试。
NotRestored=部分窗口可能尚未回到原位。未进行任何更改。%n%n请启动 TabSpace，按 Ctrl+Alt+Shift+Q 退出，然后重试。也可运行以下文件还原窗口：%n%n%1

UninstallSettings=是否同时删除设置、窗口组和工作方案？%n%n选择“否”可保留这些数据供下次安装使用。数据保存在：%n%1
