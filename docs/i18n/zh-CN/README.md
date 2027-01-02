<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/zh-CN-dark.svg">
  <img src="../../images/readme/zh-CN-light.svg" width="100%" alt="TabSpace — 给 Windows 应用加上标签页">
</picture></p>

<p align="center"><strong>把不同应用放在同一个标签栏中，分屏查看，一起移动窗口。</strong><br>
免费开源 · Windows 11 x64 · 无需管理员权限或账号，不收集遥测数据。</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/zh-CN-exe.svg" alt="下载安装程序 (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/zh-CN-zip.svg" alt="下载便携版 (.zip)"></a>
</p>

<p align="center"><strong>状态：Alpha 版 · 文件未签名</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">发行说明 (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#系统要求"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="用 Rust 编写"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
喜欢 TabSpace？欢迎在 GitHub 上为项目点亮星标，支持后续开发。</p>

---

<p align="center"><a href="#功能介绍">功能</a> · <a href="#获取-tabspace">获取 TabSpace</a> · <a href="QUICKSTART.md">快速入门</a> · <a href="USER_GUIDE.md">用户指南</a> · <a href="KNOWN-ISSUES.md">已知问题</a> · <a href="#全部指南">全部指南</a></p>

<details>
<summary>🌐 阅读其他语言版本（共 21 种）</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · 简体中文 · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="观看完整演示 — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>观看完整演示</strong></a> · <em>带声音的动画介绍。</em></p>

开了十个窗口，最上面的却总不是你想要的那个。TabSpace 能把相关窗口放在同一条标签栏下，**即使它们来自不同应用**。编辑器、终端和文档可以一起移动、调整大小和切换空间。你既可以按名称查找其中一个窗口，也可以在一个屏幕上查看全部内容。

- **窗口仍是普通窗口。** TabSpace 不向窗口注入任何内容，不把窗口挂接到其他程序，也不以管理员身份运行。退出时，所有窗口都会回到原位。
- **轻量。** 用 Rust 编写，程序仅 2 MB。打开一个窗口组时约占 7 MB 专用内存，空闲时测不到明显的处理器活动。[查看实测数据](#资源占用和响应速度)。
- **完全在本地运行。** 无需管理员权限或账户，不含网络代码，也不收集遥测数据。便携版无需安装。

> **Alpha 版。** 仅在一台计算机上测试过。请先记住 **`Ctrl+Alt+Shift+Q`**，它会还原所有窗口并退出。然后阅读[已知问题](KNOWN-ISSUES.md)。

## 获取 TabSpace

需要 64 位 Windows 11，无需管理员权限或其他组件。

在[版本发布页](https://github.com/V1rg1lee/TabSpace/releases)任选一个文件。两者包含相同的程序。

- **安装程序** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe`：仅为当前用户安装，提供快捷方式和自选功能，更新时保留设置，卸载时可彻底清理。
- **便携版** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`：将文件解压到自己的文件夹中，然后启动 `tabspace.exe`。

两个文件均未签名，Windows 可能会提示发布者未知。[快速入门](QUICKSTART.md)介绍了每个步骤，包括文件验证。[选择版本、更新和卸载](INSTALL.md)

**从源代码构建。** 准备好 Git、Rust 1.88 或更高版本以及 Visual Studio 的 C++ 工具，然后运行以下命令。

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

时钟旁会出现一个图标。

## 功能介绍

### 跨应用标签页

按 `Ctrl+Alt+G` 将多个窗口放到同一条标签栏下。将窗口拖放到标签栏上即可添加，将标签页拖出即可分离。你可以固定标签页、为其命名、设置颜色和排序，悬停查看预览，或选中多个标签页一起移动。以管理员身份运行的应用不参与分组。[标签页](../../TABS.md)

![将终端拖到已有编辑器和历史记录的窗口组标签栏上，提示卡片显示放下后的位置。](../../images/real-tabs.png)

### 拆分视图

同一窗口组可同时显示两至八个标签页，左右并排、上下排列，或在窗格中再分窗格。拖动分隔线可调整大小，整个窗口组仍可一起移动。[拆分视图](../../LAYOUTS.md)

![同一标签栏下左右并排的编辑器和终端](../../images/real-split.png)

### Mission Control

按 `Ctrl+Alt+M` 在一个屏幕上查看所有空间、窗口组和窗口的实时预览。键入文字即可搜索，拖动窗口组即可将其移至其他空间。[使用方法](USER_GUIDE.md#mission-control)

| 一屏总览 | 跨空间移动 |
|---|---|
| ![Mission Control 顶部是各个空间，下方是一个窗口组和一个窗口。](../../images/real-mission.png) | ![正在把窗口拖到另一个空间，提示卡片显示目标位置。](../../images/real-mission-drag.png) |

### 每屏独立空间

Windows 会在所有屏幕上同时切换桌面。启用此选项后，**一个屏幕可以切换空间，另一个屏幕仍停留在原来的空间**。这项实验性功能默认关闭。[使用指南和限制](../../SCREEN-SPACES.md)

![主屏幕已切换到“Research”空间，另一个屏幕保持不变。](../../images/real-screens.png)

|  | Windows 桌面 | 每屏独立空间 |
|---|---|---|
| 创建方式 | 由 Windows 创建，TabSpace 可在桌面间移动窗口组 | 由 TabSpace 创建，与 Windows 桌面并存 |
| 切换范围 | 所有屏幕一起切换 | 每个屏幕独立切换，也可以联动 |
| 切换方式 | 四指轻扫、`Win+Ctrl+arrows`、任务视图 | Mission Control、命令面板、自选快捷键或手势 |
| 任务栏和 Windows 的 Alt+Tab | 列出当前桌面的窗口 | 列出所有窗口。选择窗口即可进入它所在的空间。 |

### 工作方案

将项目的窗口组、位置和布局保存为一个有名称的工作方案，以后随时还原。TabSpace 会先预览哪些窗口将移动。只有你要求时才会启动缺失的应用，不会关闭任何窗口，还可以撤销。[工作方案](../../WORKSPACES.md)

![在移动窗口前预览还原效果](../../images/real-workspace.png)

### 全键盘操作

按 `Ctrl+Alt+P` 可按名称查找命令、标签页、窗口组、空间和工作方案。按 `Ctrl+Alt+S` 可在窗口组和窗口间切换。所有快捷键均可更改，脚本可使用[命令行](../../CLI.md)。[命令](../../COMMANDS.md)

| 命令面板 | 快捷键 |
|---|---|
| ![在命令面板中按名称找到已保存的工作方案](../../images/real-palette.png) | ![可修改所有快捷键的设置页](../../images/shortcuts-light.png) |

### 按需启用

以下功能默认关闭，每项都有按钮可恢复原状。

- **按窗口组使用 `Alt+Tab`**，以及**每个窗口组共用一个任务栏按钮**。[指南](../../INTEGRATION.md)
- **屏幕触发角、屏幕边缘和鼠标手势**。[输入设置](../../INPUTS.md)、[触摸板](../../GESTURES.md)
- 针对新窗口的**规则**，例如“将终端加入 *Development* 窗口组”。[规则](../../WORKSPACES.md)
- **全屏专属空间**，也适用于虚拟机。**仅做过模拟测试，未使用真实虚拟机测试**。[详情](../../VIRTUAL-MACHINES.md)

## 四个基本概念

|  |  |
|---|---|
| **标签页** | 标签栏中的一个窗口 |
| **窗口组** | 共用一条标签栏、一起移动的一组窗口 |
| **空间** | 窗口组和窗口当前所在的位置，可以是 Windows 桌面或[某个屏幕的独立空间](../../SCREEN-SPACES.md) |
| **工作方案** | 按名称保存的配置文件，供日后还原。它只记录配置，不容纳窗口。 |

## 遇到问题时

显示一个标签页时，TabSpace 把同组的其他窗口移到**紧靠屏幕边界的外侧**。这些窗口没有被关闭、最小化或隐藏，因此需要知道怎样让它们回到屏幕上。

|  |  |
|---|---|
| 退出程序或按 `Ctrl+Alt+Shift+Q` | 所有窗口回到原位 |
| TabSpace 崩溃 | 另一个进程（守护进程）会在几秒内还原窗口 |
| 两个进程同时停止 | 窗口可能一直留在屏幕外，**直到**你双击 `restore-windows.cmd` 或重新启动 TabSpace |

这些情况仅在一台计算机上用专门的测试窗口验证过，无法保证其他情况下结果相同。请像往常一样保存工作。[逐步恢复窗口](RECOVERY.md)

## 资源占用和响应速度

2026 年 12 月 28 日，在同一台计算机上使用一个包含三个窗口的窗口组。两个程序轮流测试，各测两次。

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| 专用内存 | 6.7 / 6.8 MB | 39.1 / 39.4 MB |
| 从单击标签页到窗口激活的时间中位数 | 9.5 / 9.0 毫秒 | 25.7 / 26.0 毫秒 |
| 从单击标签页到画面显示的时间中位数 | 45.7 / 45.7 毫秒 | 177 / 175 毫秒 |
| 在拆分视图中拖动一个窗格的标题栏时，窗格间距的第 95 百分位数 | 22 / 22 像素 | **14 / 14 像素** |

请谨慎解读这些数据。表中使用的是较早的版本。0.6.1-alpha.5 [仅与前一版本做过比较](../../BENCHMARKS.md#security-and-performance-work-061-alpha5)，且使用了不同的屏幕（6.9 MB，画面显示耗时 62.1 毫秒）。[WindowTabs](https://github.com/leafOfTree/WindowTabs) 有一些 TabSpace 尚不具备的功能，其内存占用也包括 .NET 运行时。换一台计算机，结果会有所不同。[测试方法和完整结果](../../BENCHMARKS.md)

## 全部指南

| 使用 TabSpace |  |
|---|---|
| 入门 | [快速入门](QUICKSTART.md) · [安装、更新和卸载](INSTALL.md) · [用户指南](USER_GUIDE.md) · [恢复窗口](RECOVERY.md) · [已知问题](KNOWN-ISSUES.md) |
| 整理窗口 | [标签页](../../TABS.md) · [拆分视图](../../LAYOUTS.md) · [工作方案和规则](../../WORKSPACES.md) · [每屏独立空间](../../SCREEN-SPACES.md) · [虚拟机](../../VIRTUAL-MACHINES.md) |
| 操作 | [命令](../../COMMANDS.md) · [快捷键、触发角和屏幕边缘](../../INPUTS.md) · [触摸板](../../GESTURES.md) · [切换器、Alt+Tab 和任务栏](../../INTEGRATION.md) · [命令行](../../CLI.md) |

| 关于项目 |  |
|---|---|
| 进展 | [项目状态](../../STATUS.md) · [兼容性](../../COMPATIBILITY.md) · [性能测试](../../BENCHMARKS.md) · [是否已准备好发布 Alpha 版？](../../READINESS.md) |
| 内部设计 | [架构](../../../ARCHITECTURE.md) · [工作方案格式](../../PROFILES.md) |
| 版本进度 | [路线图](../../../ROADMAP.md) · [更新日志](../../../CHANGELOG.md) |

## 参与项目

[在 GitHub 上加星也能让更多人发现 TabSpace。](https://github.com/V1rg1lee/TabSpace)

[报告问题或提出建议](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [贡献、构建和测试](../../../CONTRIBUTING.md) · [报告安全问题](../../../SECURITY.md)

**参与翻译。** 界面以英文为准。每种语言只需一个文本文件，无需编译即可添加。[翻译指南](../../../TRANSLATING.md)

## 许可证

采用 [MIT](../../../LICENSE) 许可证。保留版权声明即可自由使用、修改和分享。本软件不提供任何担保。可执行文件中的第三方组件请参阅[相关声明](../../../THIRD-PARTY-NOTICES.txt)。
