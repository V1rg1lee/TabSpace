<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# 使用手冊

這裡介紹滑鼠、鍵盤和各項設定的用法。初次使用，請先看[快速入門](QUICKSTART.md)。遇到問題，請參閱[復原](RECOVERY.md)。

**第一次使用？** TabSpace 會在首次啟動時提供導覽。若要重新查看：時鐘旁的圖示 > **設定** > **一般** > **開始導覽**。

## 分頁與群組

| 操作 | 效果 |
|---|---|
| **`Ctrl+Alt+P`** | 開啟[命令選擇區](#命令與快速鍵)，輸入要執行的動作或要前往的位置 |
| `Ctrl+Alt+G` | 選擇要組成群組的視窗（方向鍵、Space、Enter、Escape）  |
| `Ctrl+A` | 在選擇器中選取清單內所有可加入群組的視窗，包括必須捲動才能看到的視窗。按一下或按 Space 鍵可取消選取個別視窗。 |
| 按兩下分頁列的空白處 | 將群組最大化或還原至先前的大小 |
| 將指標停在分頁列的最大化按鈕上 | 從 Windows 11 或 TabSpace 的版面配置中，為整個群組選擇位置。事先按住 `Shift` 可顯示另一組配置 |
| 按一下分頁，或按 `Ctrl+Alt+→` / `Ctrl+Alt+←` | 切換分頁 |
| 拖曳分頁，或按 `Ctrl+Alt+Shift+→` / `←` | 在分頁列中移動分頁 |
| 將分頁拖放到**另一個分頁列** | 移至該群組 |
| 將分頁拖放到**獨立視窗的標題列** | 與該視窗組成新群組 |
| 將分頁拖到自己的視窗內，停在靠近邊緣的位置 | 使用[分割檢視](../../LAYOUTS.md)同時顯示多個分頁 |
| 將分頁拖放到**其他任何位置** | 恢復為原來大小的獨立視窗 |
| 拖曳視窗標題列或分頁列的空白處 | 移動整個群組 |
| 將群組拖放到另一個分頁列 | 合併兩個群組 |
| 將視窗拖放到分頁列或 `+` 上 | 在標記處加入群組 |
| 拖曳時按 `Escape` 或按一下滑鼠右鍵 | 取消拖曳，維持原狀 |
| 按兩下群組名稱 | 重新命名群組（第一次命名時，請以滑鼠右鍵按一下分頁） |
| 將指標停在非作用中的分頁上 | 預覽該分頁的視窗 |
| 分頁列已滿時按一下末端的箭號，或按 `Ctrl+Alt+↓` | 列出所有分頁。也可以使用滾輪捲動分頁列 |
| 按一下 `×` 或按一下滑鼠中鍵 | 要求應用程式關閉視窗 |
| 將分頁列的空白處拖到螢幕上緣、左緣或右緣 | 將群組最大化，或貼齊左半部或右半部 |
| 按住 `Ctrl` 或 `Shift` 再按一下分頁 | 選取多個分頁，一起移動、釘選或關閉 |
| 按兩下分頁 | 為分頁命名 |
| 以滑鼠右鍵按一下 `+` | 在群組中開啟應用程式 |
| 按一下 `…` | 群組的主要動作：分離視窗、命名、排序、最大化、解散 |
| 以滑鼠右鍵按一下選取的分頁 > *分頁堆疊* | 將它們歸在同一個名稱下，成為[堆疊](../../TABS.md#stacks-tabs-folded-into-one)。按一下名稱即可摺疊或展開 |
| 拖曳檔案時停在分頁上 | 顯示該分頁的視窗，方便將檔案放入視窗。若是檔案總管視窗的分頁，可以[直接放開檔案](../../TABS.md#carry-a-file-to-a-tab) |
| 以滑鼠右鍵按一下分頁 | 使用其他功能，例如釘選、設定色彩、排序、關閉多個視窗、變更分頁列位置與大小、置頂及移至其他空間 |
| 按 **`Ctrl+Alt+M`** 或使用圖示的功能表 | 開啟 [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | 開啟[切換器](../../INTEGRATION.md)，依最近使用的順序列出群組和視窗 |
| 按 `Ctrl+Alt+↑` 或使用圖示的功能表 | 顯示空間清單 |
| 以滑鼠右鍵按一下圖示 | 管理[工作設定檔與規則](../../WORKSPACES.md)、調整設定、還原上次解散的群組 |
| **`Ctrl+Alt+Shift+Q`** | **全部還原並結束** |

**[分頁完整指南](../../TABS.md)** · [分割檢視](../../LAYOUTS.md)

| 將指標停在分頁上查看預覽 | 將分頁拖放到另一個分頁列 |
|---|---|
| ![預覽位於後方的分頁](../../images/preview-dark.png) | ![將分頁從一個群組拖到另一個群組，提示卡會顯示放置位置](../../images/move-dark.png) |

拖曳時，指標旁會有一張提示卡，說明放開滑鼠後的動作。放開前不會變更任何項目。

移動群組或調整群組大小時，畫面上只會顯示作用中視窗。其他視窗會在螢幕外等待。群組只保留一個陰影時（初始設定），它們會一直在螢幕外等待。

## 常用名詞

|  |  |
|---|---|
| **分頁** | 分頁列中的一個視窗 |
| **群組** | 共用同一個分頁列、可一起移動的視窗 |
| **堆疊** | 群組中歸在同一個名稱下的數個分頁 |
| **空間** | 群組和視窗所在的位置，可以是 Windows 虛擬桌面，也可以是啟用[這項選項](../../SCREEN-SPACES.md)後，TabSpace 為各螢幕建立的獨立空間 |
| **工作設定檔** | 您命名並儲存的檔案，記錄視窗配置以供[日後還原](../../WORKSPACES.md)，本身不容納視窗 |

## Mission Control

按 `Ctrl+Alt+M` 即可在同一個畫面上一覽所有項目。上方是空間，下方是所選空間中的群組、群組內的分頁，以及未加入群組的視窗。所有預覽都會即時更新。

![Mission Control 畫面上方是空間，下方是一個顯示兩個分頁的群組和一個視窗](../../images/real-mission.png)

| 操作 | 效果 |
|---|---|
| 輸入文字 | 依應用程式、標題、群組或空間搜尋所有空間。按 `Enter` 前往第一筆結果 |
| 方向鍵、`Tab`、`Enter` | 選取空間、卡片或分頁，然後前往該處 |
| 按一下空間 | 先查看內容而不切換空間，再按一下即可切換過去 |
| 按一下卡片或分頁 | 切換至該視窗所在的空間並開啟該視窗 |
| 將群組拖到空間或 `+` 上 | 移至該空間或新空間 |
| 將分頁或視窗拖到群組、視窗、空間或空白處 | 依序為加入群組、建立群組、移動或移出群組 |
| 拖曳時停在空間上 | 顯示該空間的卡片，方便拖放到其中一張卡片上 |
| 在卡片內拖曳分頁，或按 `Ctrl+←` / `Ctrl+→` | 變更分頁順序 |
| 將群組拖到另一個群組或視窗上 | 將兩者合併 |
| `Ctrl+S`、`Ctrl+O` | 將選取的空間儲存為[工作設定檔](../../WORKSPACES.md)，或開啟工作設定檔清單 |
| 按住 `Ctrl` 或 `Shift` 再按一下，或按 `Space` | 選取多個視窗，再一起拖曳 |
| 以滑鼠右鍵按一下分頁、按 `Shift+F2` | 開啟分頁功能表、為分頁命名 |
| 按 `F2`、連按兩次 `Delete` | 重新命名空間或群組、移除空間（僅限目前未顯示且沒有內容的空間） |
| `Escape` | 依序取消拖曳、清除搜尋內容、關閉 Mission Control，不做任何變更 |

| 將視窗移至其他空間 | 合併兩個群組 |
|---|---|
| ![正在將視窗移至其他空間，提示卡會顯示目的地](../../images/real-mission-drag.png) | ![將群組拖到另一個群組上](../../images/mission-control-join-light.png) |

Mission Control 會在指標所在的螢幕上開啟，關閉後就會停止運作。若應用程式不允許擷取畫面，預覽會改為顯示圖示，仍可照常開啟。若要用三指手勢開啟 Mission Control，請參閱[手勢](../../GESTURES.md)。

## 命令與快速鍵

- 命令選擇區可尋找命令、已開啟的分頁、群組、空間和已儲存的工作設定檔。[所有命令](../../COMMANDS.md)
- 從圖示的功能表選擇**設定** > **鍵盤快速鍵**，即可變更任何快速鍵，或為工作設定檔、空間或群組指定快速鍵。若有衝突，儲存前會先提示。
- **設定** > **角落、邊緣與手勢**：選擇可用滑鼠執行的命令，以及要略過的應用程式。所有功能預設為關閉。[使用指南](../../INPUTS.md)
- TabSpace 執行期間，您可以在終端機或指令碼中執行 `.\tabspace-cli.exe tabs next`。[命令列](../../CLI.md)

## 空間

四指手勢、`Win+Ctrl+arrows` 和「工作檢視」都能照常使用，群組和分頁列會跟著切換。在空間清單中，用方向鍵選取後按 Enter、按數字鍵或按一下滑鼠，都可以切換至空間。按 `F2` 可重新命名，選擇最後一列即可新增空間。

群組移至其他空間時，會保留原本的視窗、名稱、位置和使用中的分頁，您仍會留在目前的空間（可透過 `follow-moved-group` 變更此行為）。如果從「工作檢視」將視窗移到別處，該視窗會離開群組。設為在所有桌面顯示的視窗無法跟著移動，也會離開群組。

只有在您要求時，TabSpace 才會建立桌面、重新命名桌面或切換到其他桌面。移除桌面則只能在 Mission Control 中進行，而且桌面必須是空的。這些功能仰賴 Windows 未公開的介面。若 Windows 更新導致介面失效，移動和建立功能會停止運作，分頁仍可使用。

若要讓各螢幕使用獨立空間，請參閱[各螢幕的空間](../../SCREEN-SPACES.md)。這項功能預設為關閉。

## 設定

以滑鼠右鍵按一下圖示，或編輯 `state\settings.txt`。程式會在啟動時讀取這個檔案。

| 設定鍵 | 可用值 | 預設值 |
|---|---|---|
| `theme` | `system`、`light`、`dark` | `system` |
| `bar` | `normal`（36 px）、`compact`（28 px）、`icons` | `normal` |
| `bar-side` | `top`、`bottom`、`left`、`right` | `top` |
| `bar-hide` | `never`、`always`（將指標移到細線上即可顯示分頁列） | `never` |
| `bar-width` | 左側或右側分頁列的寬度，範圍為 120 至 400 | `200` |
| `close-button` | `active`、`hover`、`never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *關閉按鈕* (**設定** > **群組**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *指向最大化按鈕時顯示的貼齊配置* | `windows` |
| `folder-drops` | `yes`, `no`: [將檔案放到資料夾的分頁上](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`：每個分頁保留自己的大小，群組採用所顯示分頁的大小；`no` | `no` |
| `regroup` | `applications`、`same-windows`、`no` | `applications` |
| `hotkeys` | `yes`、`no` | `yes` |
| `previews` | `yes`、`no` | `yes` |
| `wrap` | `yes`（從最後一個分頁回到第一個）、`no` | `yes` |
| `follow-moved-group` | `yes`（跟著群組切換至目的空間）、`no` | `no` |
| `restore-spaces` | `yes`（啟動時，若群組位於其他空間，將其移回原來的空間）、`no` | `no` |
| `mission-control-screen` | `pointer`、`active-window`，決定在哪個螢幕開啟 Mission Control | `pointer` |
| `animations` | `yes`、`no`。若 Windows 不顯示動畫，這裡也會關閉 | `yes` |
| `language` | `en`、`system` 或 `locales` 資料夾內的語言檔代碼 | `en` |
| `next-tab`、`previous-tab`、`move-tab-right`、`move-tab-left`、`list-tabs`、`new-group`、`spaces`、`mission-control`、`quit` | 快速鍵，例如 `Ctrl+Alt+Right` 或 `Win+F6`，也可以設為 `none` | 見[上表](#分頁與群組) |
| `palette` | 同上 | `Ctrl+Alt+P` |
| `recent-tab`、`tab-menu`、`rename-tab`、`pin-tab`、`show-bar` | 同上 | `none` |
| `tab-keys` | 例如 `Ctrl+Win`，搭配 1 至 9 的數字鍵可切換至對應的分頁，或設為 `none` | `none` |
| `color` | `program.exe blue`，每個程式一行 | 無 |
| `exclude` | 程式名稱，每個程式一行。這些程式永不加入群組 | 無 |
| `bar-theme`, `saved-theme`, `snap-layout` | **設定** > **分頁列佈景主題**；**設定** > **外觀** > **自訂版面配置** | 無 |
| `switcher`、`alt-tab`、`taskbar-groups`… | 請參閱[整合設定](../../INTEGRATION.md#in-the-settings-file) | 只有切換器開啟 |
| `screen-spaces`… | 請參閱[各螢幕的空間](../../SCREEN-SPACES.md#in-the-settings-file) | 關閉 |
| `bind`、`corners`、`edges`、`gesture-keys`、`quiet`… | 請參閱[輸入方式](../../INPUTS.md#in-the-settings-file) | 關閉 |

預覽由 Windows 直接根據視窗的即時內容繪製。TabSpace 不會收到影像，也不會錄製或寫入任何影像。若視窗禁止擷取畫面，就不會顯示預覽。

設為 `regroup = applications` 時，若原本的視窗已不存在（例如電腦重新啟動後），TabSpace 會使用同一程式的其他視窗重新組成群組。設為 `same-windows` 時，只會使用仍開啟的視窗。

**從 0.1.0 升級**：程式會讀取一次 `etat\` 中的設定和群組，改用英文名稱並複製到 `state\`。舊資料夾會保留，因此您仍可使用 0.1.0。請參閱[架構](../../../ARCHITECTURE.md#data-of-version-010)。

## 以三指手勢切換分頁

TabSpace 不會變更 Windows 設定，請自行前往「設定 > 藍牙與裝置 > 觸控板 > 進階手勢」，將向左撥動錄製為 `Ctrl+Alt+→`，向右撥動錄製為 `Ctrl+Alt+←`。請保留四指手勢的原始設定，Windows 會用它來切換桌面。詳細步驟與限制請參閱[手勢](../../GESTURES.md)。
