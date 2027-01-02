<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/zh-TW-dark.svg">
  <img src="../../images/readme/zh-TW-light.svg" width="100%" alt="TabSpace — 讓 Windows 應用程式共用分頁列">
</picture></p>

<p align="center"><strong>將不同的應用程式整合到同一個分頁列，分割檢視畫面，一次移動整組視窗。</strong><br>
免費且開放原始碼 · Windows 11 x64 · 不需要系統管理員權限或帳號，也不收集遙測資料。</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/zh-TW-exe.svg" alt="下載安裝程式 (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/zh-TW-zip.svg" alt="下載免安裝版 (.zip)"></a>
</p>

<p align="center"><strong>狀態：Alpha 測試版 · 檔案未經數位簽署</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">版本資訊 (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#系統需求"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="以 Rust 撰寫"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
喜歡 TabSpace 嗎？歡迎在 GitHub 上給專案一顆星，支持後續開發。</p>

---

<p align="center"><a href="#功能介紹">功能</a> · <a href="#取得-tabspace">取得 TabSpace</a> · <a href="QUICKSTART.md">快速入門</a> · <a href="USER_GUIDE.md">使用手冊</a> · <a href="KNOWN-ISSUES.md">已知問題</a> · <a href="#延伸閱讀">所有指南</a></p>

<details>
<summary>🌐 選擇閱讀語言（共 21 種）</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · 繁體中文 · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="觀看完整示範 — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>觀看完整示範</strong></a> · <em>有聲動畫介紹。</em></p>

開了十個視窗，想用的那個卻總是被擋住。TabSpace 能把相關的視窗放到同一個分頁列，**即使來自不同的應用程式也可以**。編輯器、終端機和說明文件可以一起移動、調整大小、切換空間。您可以依名稱找到任一視窗，也可以在同一個畫面上一覽全貌。

- **視窗照常運作。** TabSpace 不會將程式碼注入視窗或附加至其他程式，也不會以系統管理員身分執行。結束 TabSpace 後，視窗就會回到原位。
- **輕巧省資源。** 以 Rust 撰寫，程式大小僅 2 MB。使用一個群組時，約占用 7 MB 私用記憶體，閒置時測不到運算負載。[實測數據](#資源用量與效能實測)
- **保障隱私。** 不需要系統管理員權限或帳戶，沒有網路連線程式碼，也不收集遙測資料。另有免安裝版。

> **Alpha 測試版。** 目前只在一部電腦上測試過。請先記住如何結束程式。按 **`Ctrl+Alt+Shift+Q`** 即可將所有視窗移回原位並結束。
> 接著請閱讀[已知問題](KNOWN-ISSUES.md)。

## 取得 TabSpace

需要 64 位元的 Windows 11。無須系統管理員權限或其他元件。

前往[版本發布頁面](https://github.com/V1rg1lee/TabSpace/releases)，下載下列其中一個檔案。兩者包含相同的程式。

- **安裝版** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe` 僅為目前的使用者安裝，可建立捷徑、自訂選項、更新時保留設定，也能完整解除安裝。
- **免安裝版** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip` 解壓縮到您自己的資料夾後，執行 `tabspace.exe` 即可。

兩個版本都尚未簽署，Windows 可能會顯示發行者不明的警告。[快速入門](QUICKSTART.md)會逐步說明操作方式，包括如何驗證檔案。[選擇版本、更新與移除](INSTALL.md)

**從原始程式碼建置。** 請先備妥 Git、Rust 1.88 或更新版本，以及 Visual Studio 的 C++ 工具，再執行下列命令。

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

時鐘旁會出現 TabSpace 圖示。

## 功能介紹

### 跨應用程式分頁

按 `Ctrl+Alt+G` 將視窗集中到同一個分頁列。將視窗拖放到分頁列即可加入群組，將分頁拖離分頁列即可分離。您可以釘選分頁、為分頁命名、設定色彩和排序，將指標停在分頁上查看預覽，或選取多個分頁一起移動。以系統管理員身分執行的應用程式無法加入群組。[分頁](../../TABS.md)

![將終端機拖放到已有編輯器和歷程記錄的群組分頁列上，提示卡會顯示即將加入的位置](../../images/real-tabs.png)

### 分割檢視

同時顯示群組中的兩到八個分頁，可左右並排、上下排列，或在窗格中再分窗格，拖曳分隔線即可調整大小。整個群組仍可一起移動。[分割檢視](../../LAYOUTS.md)

![編輯器和終端機在同一個分頁列下左右並排](../../images/real-split.png)

### Mission Control

按 `Ctrl+Alt+M` 即可在同一個畫面上即時預覽所有空間、群組和視窗。輸入文字即可搜尋，也能將群組拖到其他空間。[功能說明](USER_GUIDE.md#mission-control)

| 一覽所有項目 | 移至其他空間 |
|---|---|
| ![Mission Control 畫面上方是空間，下方是群組和視窗](../../images/real-mission.png) | ![正在將視窗移至其他空間，提示卡會顯示目的地](../../images/real-mission-drag.png) |

### 各螢幕使用獨立空間

Windows 會同時切換所有螢幕的桌面。開啟這個選項後，**可以只切換一個螢幕的空間，另一個螢幕維持原狀**。這是實驗性功能，預設為關閉。[使用方式與限制](../../SCREEN-SPACES.md)

![兩個螢幕中，主螢幕已切換至「Research」空間，另一個螢幕維持原狀](../../images/real-screens.png)

|  | Windows 桌面 | 各螢幕的空間 |
|---|---|---|
| 建立方式 | 由 Windows 建立，TabSpace 可在桌面間移動群組 | 由 TabSpace 建立，與 Windows 桌面並存 |
| 切換方式 | 所有螢幕一起切換 | 各螢幕獨立切換，也可設定為連動 |
| 操作方式 | 四指手勢、`Win+Ctrl+arrows`、工作檢視 | Mission Control、命令選擇區、自訂快速鍵或手勢 |
| 工作列與 Windows 的 Alt+Tab | 列出目前桌面的視窗 | 列出所有視窗，選取視窗就會切換至其所在的空間 |

### 工作設定檔

為專案的群組、位置和版面配置取個名稱並儲存，日後就能還原。TabSpace 會先讓您預覽哪些視窗會移動。只有在您要求時，才會啟動尚未開啟的應用程式。還原時不會關閉任何視窗，也可以復原。[工作設定檔](../../WORKSPACES.md)

![移動任何視窗之前，先預覽還原結果](../../images/real-workspace.png)

### 全程使用鍵盤操作

按 `Ctrl+Alt+P` 即可依名稱尋找命令、分頁、群組、空間和工作設定檔。按 `Ctrl+Alt+S` 可在群組和視窗間切換。所有快速鍵都能變更，也提供[命令列](../../CLI.md)供指令碼使用。[命令](../../COMMANDS.md)

| 命令選擇區 | 快速鍵 |
|---|---|
| ![在命令選擇區依名稱找到已儲存的工作設定檔](../../images/real-palette.png) | ![可變更所有快速鍵的設定頁面](../../images/shortcuts-light.png) |

### 視需要啟用

下列功能預設為關閉，啟用後也能隨時按一下按鈕還原。

- **以 `Alt+Tab` 切換群組**，並在**工作列上為每個群組顯示一個按鈕**。[使用指南](../../INTEGRATION.md)
- **螢幕角落、邊緣與滑鼠手勢**。[輸入方式](../../INPUTS.md)、[觸控板](../../GESTURES.md)
- 新視窗的**自動規則**，例如「將終端機加入 *Development* 群組」。[規則](../../WORKSPACES.md)
- **全螢幕專屬空間**，也為虛擬機器設計。**尚未以真正的虛擬機器測試**，僅做過模擬測試。[詳細說明](../../VIRTUAL-MACHINES.md)

## 四個常用名詞

|  |  |
|---|---|
| **分頁** | 分頁列中的一個視窗 |
| **群組** | 共用同一個分頁列、可一起移動的視窗 |
| **空間** | 群組和視窗所在的位置，可以是 Windows 桌面或[單一螢幕的空間](../../SCREEN-SPACES.md) |
| **工作設定檔** | 您命名並儲存的檔案，記錄視窗配置以供日後還原，本身不容納視窗 |

## 發生問題時

為了顯示其中一個分頁，TabSpace 會把群組中的其他視窗移到**螢幕邊界外側**。這些視窗都沒有關閉、最小化或隱藏。請記住如何讓它們回到畫面上。

|  |  |
|---|---|
| 結束程式或按 `Ctrl+Alt+Shift+Q` | 所有視窗都會回到原位 |
| TabSpace 當機 | 另一個處理程序（守護程式）會在幾秒內將視窗移回原位 |
| 兩個處理程序同時停止 | 視窗可能會一直留在螢幕外，**直到**您按兩下 `restore-windows.cmd` 或重新啟動 TabSpace |

以上情況已在一部電腦上使用專為測試建立的視窗驗證過。沒有任何程式能保證更多，請照常儲存工作進度。[逐步復原指南](RECOVERY.md)

## 資源用量與效能實測

2026 年 12 月 28 日，在同一部電腦上使用一個包含三個視窗的群組，兩款程式輪流各測兩次。

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| 私用記憶體 | 6.7 / 6.8 MB | 39.1 / 39.4 MB |
| 從按一下分頁到視窗成為作用中視窗的時間中位數 | 9.5 / 9.0 ms | 25.7 / 26.0 ms |
| 從按一下分頁到畫面更新的時間中位數 | 45.7 / 45.7 ms | 177 / 175 ms |
| 分割檢視中拖曳窗格標題列時，窗格間距的第 95 百分位數 | 22 / 22 px | **14 / 14 px** |

解讀時請留意，以上是舊版的測量結果。0.6.1-alpha.5 [只與前一版比較過](../../BENCHMARKS.md#security-and-performance-work-061-alpha5)，且使用不同的螢幕，占用 6.9 MB 記憶體，畫面更新時間為 62.1 ms。[WindowTabs](https://github.com/leafOfTree/WindowTabs) 有些功能是 TabSpace 沒有的，而且記憶體用量包含 .NET 執行階段。換一部電腦，結果也會不同。[測試方法與完整結果](../../BENCHMARKS.md)

## 延伸閱讀

| 使用指南 |  |
|---|---|
| 入門 | [快速入門](QUICKSTART.md) · [安裝、更新與移除](INSTALL.md) · [使用手冊](USER_GUIDE.md) · [復原](RECOVERY.md) · [已知問題](KNOWN-ISSUES.md) |
| 整理視窗 | [分頁](../../TABS.md) · [分割檢視](../../LAYOUTS.md) · [工作設定檔與規則](../../WORKSPACES.md) · [各螢幕的空間](../../SCREEN-SPACES.md) · [虛擬機器](../../VIRTUAL-MACHINES.md) |
| 操作方式 | [命令](../../COMMANDS.md) · [快速鍵、角落與邊緣](../../INPUTS.md) · [觸控板](../../GESTURES.md) · [切換器、Alt+Tab 與工作列](../../INTEGRATION.md) · [命令列](../../CLI.md) |

| 關於專案 |  |
|---|---|
| 現況 | [目前狀態](../../STATUS.md) · [相容性](../../COMPATIBILITY.md) · [測量結果](../../BENCHMARKS.md) · [準備好推出 Alpha 版了嗎？](../../READINESS.md) |
| 內部設計 | [架構](../../../ARCHITECTURE.md) · [工作設定檔格式](../../PROFILES.md) |
| 開發歷程 | [開發藍圖](../../../ROADMAP.md) · [變更記錄](../../../CHANGELOG.md) |

## 參與專案

[在 GitHub 上給星也能讓更多人認識 TabSpace。](https://github.com/V1rg1lee/TabSpace)

[回報問題或提出建議](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [參與開發、建置與測試](../../../CONTRIBUTING.md) · [回報安全性問題](../../../SECURITY.md)

**協助翻譯。** 介面以英文為準，每種語言只需一個文字檔，不必重新編譯就能新增。[翻譯方法](../../../TRANSLATING.md)

## 授權

[MIT](../../../LICENSE) 授權允許您自由使用、修改及分享，請保留著作權聲明。本程式不提供任何擔保。執行檔內含的第三方元件請參閱[相關聲明](../../../THIRD-PARTY-NOTICES.txt)。
