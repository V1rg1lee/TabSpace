<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# 用户指南

本指南介绍鼠标、键盘操作和各项设置。初次使用请参阅[快速入门](QUICKSTART.md)。遇到问题时请参阅[恢复窗口](RECOVERY.md)。

**第一次使用？** TabSpace 会在首次启动时提供导览。要重新查看：时钟旁的图标 > **设置** > **常规** > **开始导览**。

## 标签页和窗口组

| 操作 | 效果 |
|---|---|
| **`Ctrl+Alt+P`** | 打开[命令面板](#命令和快捷键)，输入想执行的操作或要前往的位置 |
| `Ctrl+Alt+G` | 选择要分组的窗口（方向键、Space、Enter、Escape）  |
| `Ctrl+A` | 在选择器中选中列表里所有可分组的窗口，包括需要滚动才能看到的窗口。单击或按 Space 可取消选择某个窗口。 |
| 双击标签栏的空白处 | 最大化窗口组或还原到之前的大小 |
| 将指针停在标签栏的最大化按钮上 | 从 Windows 11 或 TabSpace 的布局中为整个窗口组选择位置。事先按住 `Shift` 可显示另一组布局 |
| 单击标签页，`Ctrl+Alt+→` / `Ctrl+Alt+←` | 切换标签页 |
| 拖动标签页，`Ctrl+Alt+Shift+→` / `←` | 在标签栏中移动标签页 |
| 将标签页放到**另一条标签栏**上 | 移入对应的窗口组 |
| 将标签页放到**独立窗口的标题栏**上 | 与该窗口组成新组 |
| 将标签页拖到自己的窗口上，停在靠近一侧边缘的位置 | 进入[拆分视图](../../LAYOUTS.md)，同时显示多个标签页 |
| 将标签页放到**其他位置** | 恢复为原始大小的独立窗口 |
| 拖动窗口标题栏或标签栏空白处 | 移动整个窗口组 |
| 将窗口组放到另一条标签栏上 | 合并两个窗口组 |
| 将窗口放到标签栏上，或使用 `+` | 在标记处将窗口加入组内 |
| 拖动时按 `Escape` 或单击右键 | 取消操作，不做更改 |
| 双击窗口组名称 | 重命名窗口组（首次命名请右键单击标签页） |
| 在非活动标签页上悬停 | 预览对应的窗口 |
| 单击已排满的标签栏末尾的箭头，或按 `Ctrl+Alt+↓` | 列出所有标签页。转动滚轮可浏览标签栏 |
| 单击 `×` 或按鼠标中键 | 请求应用关闭窗口 |
| 将标签栏空白处拖到屏幕顶部、左侧或右侧边缘 | 最大化窗口组，或将其贴靠到对应的半屏区域 |
| `Ctrl`+单击、`Shift`+单击 | 选择多个标签页，一起移动、固定或关闭 |
| 双击标签页 | 为其命名 |
| 右键单击 `+` | 在窗口组中打开应用 |
| 单击 `…` | 窗口组的主要操作：分离窗口、命名、排序、最大化、解散 |
| 右键单击选中的标签页 > *标签页堆叠* | 将它们归到同一个名称下，形成[堆叠](../../TABS.md#stacks-tabs-folded-into-one)。单击名称可折叠或展开 |
| 拖动文件时在标签页上悬停 | 显示对应窗口，方便将文件放入其中。对于文件资源管理器窗口的标签页，可以[直接松开文件](../../TABS.md#carry-a-file-to-a-tab) |
| 右键单击标签页 | 使用其他功能，包括固定、设置颜色、排序、批量关闭、调整标签栏位置和大小、置顶、管理空间等 |
| **`Ctrl+Alt+M`** 或图标菜单 | 打开 [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | 打开[切换器](../../INTEGRATION.md)，最近使用的窗口组和窗口排在最前面 |
| `Ctrl+Alt+↑` 或图标菜单 | 列出所有空间 |
| 右键单击图标 | 管理[工作方案和规则](../../WORKSPACES.md)、更改设置、还原上次解散的窗口组 |
| **`Ctrl+Alt+Shift+Q`** | **全部还原并退出** |

**[标签页完整指南](../../TABS.md)** · [拆分视图](../../LAYOUTS.md)

| 悬停预览标签页 | 将标签页拖放到另一条标签栏 |
|---|---|
| ![预览后台标签页的窗口](../../images/preview-dark.png) | ![标签页从一个窗口组移到另一个窗口组，提示卡片显示放下后的位置。](../../images/move-dark.png) |

拖动时，一张小提示卡片会跟随指针，说明松开鼠标后的效果。松开前不会有任何更改。

移动窗口组或调整其大小时，屏幕上只显示活动窗口。其他窗口在屏幕外等待。窗口组只保留一个阴影时（初始设置），它们会一直在屏幕外等待。

## 基本概念

|  |  |
|---|---|
| **标签页** | 标签栏中的一个窗口 |
| **窗口组** | 共用一条标签栏、一起移动的一组窗口 |
| **堆叠** | 窗口组中归在同一名称下的若干标签页 |
| **空间** | 窗口组和窗口所在的位置，可以是 Windows 虚拟桌面，也可以是启用[此选项](../../SCREEN-SPACES.md)后由 TabSpace 为每个屏幕创建的独立空间之一 |
| **工作方案** | 按名称保存的配置文件，供[日后还原](../../WORKSPACES.md)。它只记录配置，不容纳窗口。 |

## Mission Control

按 `Ctrl+Alt+M` 可以在一个屏幕上查看所有内容。顶部是空间，下方是所选空间中的窗口组、组内标签页和未分组的窗口。预览画面实时更新。

![Mission Control 顶部是各个空间，下方是一个有两个可见标签页的窗口组和一个独立窗口。](../../images/real-mission.png)

| 操作 | 效果 |
|---|---|
| 键入文字 | 按应用、标题、窗口组或空间搜索所有空间。按 `Enter` 前往首个结果 |
| 方向键、`Tab`、`Enter` | 选择空间、卡片或标签页并前往 |
| 单击空间 | 先查看其中的内容，再次单击才进入 |
| 单击卡片或标签页 | 切换到该窗口所在的空间并激活窗口 |
| 将窗口组拖到空间或 `+` 上 | 移至该空间或新空间 |
| 将标签页或窗口拖到窗口组、窗口、空间或空白处 | 分别对应加入窗口组、新建窗口组、移动到其他空间或移出窗口组 |
| 拖动时在某个空间上悬停 | 显示该空间的卡片，方便将内容放到其中一张卡片上 |
| 在卡片内拖动标签页，`Ctrl+←` / `Ctrl+→` | 调整标签页顺序 |
| 将窗口组拖到其他窗口组或窗口上 | 合并为一组 |
| `Ctrl+S`、`Ctrl+O` | 将所选空间保存为[工作方案](../../WORKSPACES.md)，或打开工作方案列表 |
| `Ctrl`+单击、`Shift`+单击、`Space` | 选择多个窗口，然后一起拖动 |
| 右键单击标签页、`Shift+F2` | 打开标签页菜单，或为标签页命名 |
| `F2`、连按两次 `Delete` | 重命名空间或窗口组，或删除空间。只能删除未显示且内容为空的空间 |
| `Escape` | 依次取消拖动、清空搜索、关闭界面，不做任何更改 |

| 将窗口移至其他空间 | 合并两个窗口组 |
|---|---|
| ![正在把窗口拖到另一个空间，提示卡片显示目标位置。](../../images/real-mission-drag.png) | ![将一个窗口组拖到另一个窗口组上](../../images/mission-control-join-light.png) |

Mission Control 在指针所在的屏幕上打开，关闭后即停止运行。如果应用禁止截屏，预览会改为显示应用图标，打开方式不变。要用三指手势打开 Mission Control，请参阅[手势](../../GESTURES.md)。

## 命令和快捷键

- 命令面板可查找命令、已打开的标签页、窗口组、空间和已保存的工作方案。[所有命令](../../COMMANDS.md)。
- 图标菜单 > **设置** > **键盘快捷方式**：可修改任意快捷键，或为工作方案、空间和窗口组指定快捷键。保存前会提示冲突。
- **设置** > **触发角、屏幕边缘和手势**：选择鼠标可触发的命令并设置例外应用。默认全部关闭。[指南](../../INPUTS.md)。
- 在 TabSpace 运行时，可在终端或脚本中使用 `.\tabspace-cli.exe tabs next`。[命令行](../../CLI.md)。

## 空间

四指手势、`Win+Ctrl+arrows` 和任务视图照常工作，窗口组和标签栏会跟随切换。在空间列表中，用方向键选择后按 Enter、按数字键或直接单击即可进入空间。按 `F2` 可重命名，选择最后一行可创建空间。

移动窗口组时，组内窗口、组名、位置和当前标签页都会保留。你仍留在原来的空间，可通过 `follow-moved-group` 更改此行为。在任务视图中单独移走的窗口会退出窗口组。在所有桌面上显示的窗口无法随组移动，也会退出窗口组。

TabSpace 仅在你要求时才创建、重命名或切换桌面，并且只允许在 Mission Control 中删除空桌面。这些操作依赖 Windows 未公开的接口。如果系统更新导致接口失效，将无法把窗口组移到其他桌面，也无法新建桌面，标签页仍可使用。

要让各屏幕拥有独立空间，请参阅[每屏独立空间](../../SCREEN-SPACES.md)。此功能默认关闭。

## 设置

右键单击图标，或编辑启动时读取的 `state\settings.txt`。

| 设置项 | 可选值 | 默认值 |
|---|---|---|
| `theme` | `system`、`light`、`dark` | `system` |
| `bar` | `normal`（36 像素）、`compact`（28 像素）、`icons` | `normal` |
| `bar-side` | `top`、`bottom`、`left`、`right` | `top` |
| `bar-hide` | `never`、`always`（指针悬停在细线上时显示标签栏） | `never` |
| `bar-width` | 左侧或右侧标签栏的宽度，范围为 120 到 400 | `200` |
| `close-button` | `active`、`hover`、`never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *关闭按钮* (**设置** > **窗口组**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *悬停在最大化按钮上时显示的贴靠布局* | `windows` |
| `folder-drops` | `yes`, `no`: [将文件放到文件夹的标签页上](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`：每个标签页保留自己的大小，窗口组采用所显示标签页的大小；`no` | `no` |
| `regroup` | `applications`、`same-windows`、`no` | `applications` |
| `hotkeys` | `yes`、`no` | `yes` |
| `previews` | `yes`、`no` | `yes` |
| `wrap` | `yes`（最后一个标签页之后切换到第一个）、`no` | `yes` |
| `follow-moved-group` | `yes`（跟随窗口组进入目标空间）、`no` | `no` |
| `restore-spaces` | `yes`（启动时将在其他空间找到的窗口组移回原空间）、`no` | `no` |
| `mission-control-screen` | `pointer`、`active-window`（指定打开 Mission Control 的屏幕） | `pointer` |
| `animations` | `yes`、`no`。Windows 关闭动画时此项也会关闭 | `yes` |
| `language` | `en`、`system` 或 `locales` 文件夹中语言文件的代码 | `en` |
| `next-tab`、`previous-tab`、`move-tab-right`、`move-tab-left`、`list-tabs`、`new-group`、`spaces`、`mission-control`、`quit` | 快捷键，例如 `Ctrl+Alt+Right` 或 `Win+F6`，也可以设为 `none` | 见[上文](#标签页和窗口组) |
| `palette` | 同上 | `Ctrl+Alt+P` |
| `recent-tab`、`tab-menu`、`rename-tab`、`pin-tab`、`show-bar` | 同上 | `none` |
| `tab-keys` | 例如 `Ctrl+Win`，搭配 1 到 9 的数字键可进入对应的标签页。也可设为 `none` | `none` |
| `color` | `program.exe blue`，每个程序一行 | 无 |
| `exclude` | 程序名，每个程序一行，始终排除在分组之外 | 无 |
| `bar-theme`, `saved-theme`, `snap-layout` | **设置** > **标签栏主题**；**设置** > **外观** > **自定义布局** | 无 |
| `switcher`、`alt-tab`、`taskbar-groups`… | 见[与 Windows 集成](../../INTEGRATION.md#in-the-settings-file) | 除切换器外均关闭 |
| `screen-spaces`… | 见[每屏独立空间](../../SCREEN-SPACES.md#in-the-settings-file) | 关闭 |
| `bind`、`corners`、`edges`、`gesture-keys`、`quiet`… | 见[输入设置](../../INPUTS.md#in-the-settings-file) | 关闭 |

Windows 直接从实时窗口生成预览。TabSpace 不会收到图像，因此不会录制或写入任何画面。禁止截屏的窗口没有预览。

使用 `regroup = applications` 时，如果原窗口已不存在（例如重启计算机后），TabSpace 会用同一程序的另一个窗口重新组成窗口组。`same-windows` 只接受仍然打开的原窗口。

**从 0.1.0 升级**：TabSpace 会读取一次 `etat\` 中的设置和窗口组，以英文名称复制到 `state\`。旧文件夹会保留，因此仍可使用 0.1.0。详见[架构](../../../ARCHITECTURE.md#data-of-version-010)。

## 用三指手势切换标签页

TabSpace 不会修改 Windows 设置，请自行打开“设置 > 蓝牙和设备 > 触摸板 > 高级手势”，为向左轻扫录制 `Ctrl+Alt+→`，为向右轻扫录制 `Ctrl+Alt+←`。保留四指手势的原有设置，Windows 需要用它来切换桌面。详细步骤和限制见[手势](../../GESTURES.md)。
