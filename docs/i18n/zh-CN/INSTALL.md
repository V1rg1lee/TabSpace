<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# 安装、更新和卸载

两个版本包含相同的两个程序，均可在 64 位 Windows 11 上运行，无需管理员权限。

|  | 安装版 | 便携版 |
|---|---|---|
| 文件 | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| 适用场景 | 大多数用户 | U 盘、临时试用、禁止安装软件的计算机 |
| 存放位置 | `%LocalAppData%\Programs\TabSpace` 或自选文件夹 | 解压到的文件夹 |
| 快捷方式和随 Windows 启动 | 安装时选择 | 可在 TabSpace 的 **设置** > **常规** 中设置随 Windows 启动 |
| 设置 | 程序旁的 `state` 文件夹 | 相同 |
| 更新 | 运行新版安装程序 | 替换文件，保留 `state` |
| 卸载 | **设置 > 应用 > 安装的应用** | 删除文件夹 |

两个版本均未签名，Windows 可能会提示发布者未知。[处理方法](QUICKSTART.md#2-启动)。切勿为此关闭 Windows 的保护功能。

## 安装程序

安装程序首先询问自身使用的语言。TabSpace 的语言在后面的页面中选择。

先选择文件夹，再选择初始配置。

- **标准**：启用标签页、拆分视图、Mission Control 和快捷键。`Alt+Tab` 和任务栏仍由 Windows 管理。
- **增强**：除标准功能外，按 `Alt+Tab` 可查看窗口组，每个窗口组在任务栏上共用一个按钮。

![安装程序中选择初始配置的页面](../../images/installer.png)

下一页可以逐项设置快捷方式、随 Windows 启动、`Alt+Tab`、任务栏和实验性的[每屏独立空间](../../SCREEN-SPACES.md)。最后一项在两种配置中均默认关闭。所有选项稍后都能在 TabSpace 的**设置**中更改。[全屏专属空间](../../SCREEN-SPACES.md)需要指定应用列表，因此请在 TabSpace 中设置，安装时不提供此选项。

安装程序不会添加服务或驱动程序，也不会为计算机上的其他用户安装任何内容。安装后无需重启。

## 更新

运行新版安装程序即可。原来的文件夹、设置、窗口组、工作方案、语言和选项都会保留，无需重新选择。只有安装程序自身的语言每次都会询问。

如果 TabSpace 正在运行，它会先还原所有窗口并退出，效果与按 `Ctrl+Alt+Shift+Q` 相同。安装程序会检查这一步是否完成。如未完成，**不会进行任何更改**，也不会强制关闭 TabSpace。下次启动时会重新组成窗口组。

## 卸载

选择**设置 > 应用 > 安装的应用 > TabSpace > 卸载**。TabSpace 会还原所有窗口并退出。如果仍有窗口可能留在屏幕外，卸载会停止，并保留恢复窗口所需的文件。请参阅[恢复窗口](RECOVERY.md)。

除非你选择删除，否则设置、窗口组和工作方案都会保留。重新安装到同一文件夹即可继续使用。卸载程序只会删除 TabSpace 写入的文件。

## 在同一台计算机上使用两个版本

无论使用哪个版本，一次只能运行一个 TabSpace。启动第二个副本时，第一个副本会打开可组合窗口的列表。

安装程序会保留便携版的位置和设置，不允许覆盖安装。如需沿用这些设置，请退出 TabSpace，将便携版的 **`state` 文件夹**复制到安装版所在的文件夹。请在要保留的副本中启用**随 Windows 启动**，因为 Windows 只为两个版本保留一个启动项。

## 无人值守安装

| 安装程序选项 | 作用 |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | 不显示窗口。返回代码 0 表示安装完成，其他代码表示未进行任何更改 |
| `/DIR="C:\My folder"` | 指定安装位置 |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | 首次安装时只启用列出的选项 |
| `/LANG=en` | 指定语言 |
| `/LOG="file"` | 记录执行的操作。日志中包含本机路径 |

TabSpace 文件夹中的卸载程序 `unins000.exe` 也支持第一项和最后一项，另支持 `/REMOVESETTINGS=yes`。
