<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/ja-dark.svg">
  <img src="../../images/readme/ja-light.svg" width="100%" alt="TabSpace — Windows アプリをタブでひとまとめに。">
</picture></p>

<p align="center"><strong>異なるアプリを同じタブバーにまとめ、画面を分割したり、複数のウィンドウを一緒に移動したりできます。</strong><br>
無料・オープンソース · Windows 11 x64 · 管理者権限もアカウントも不要。テレメトリは収集しません。</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/ja-exe.svg" alt="インストーラーをダウンロード (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/ja-zip.svg" alt="ポータブル版をダウンロード (.zip)"></a>
</p>

<p align="center"><strong>アルファ版 · ファイルは未署名です</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">リリースノート (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#必要な環境"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Rust 製"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
TabSpace が気に入ったら、GitHub でスターを付けて開発を応援してください。</p>

---

<p align="center"><a href="#主な機能">主な機能</a> · <a href="#入手方法">入手方法</a> · <a href="QUICKSTART.md">クイックスタート</a> · <a href="USER_GUIDE.md">ユーザーガイド</a> · <a href="KNOWN-ISSUES.md">既知の問題</a> · <a href="#ガイド一覧">ガイド一覧</a></p>

<details>
<summary>🌐 21 言語から選ぶ</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · 日本語 · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="デモ動画をすべて見る — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>デモ動画をすべて見る</strong></a> · <em>音付きの紹介アニメーションです。</em></p>

ウィンドウを 10 個も開いていると、使いたいものがなかなか手前に出てきません。TabSpace なら、**別々のアプリでも**関連するウィンドウを 1 本のタブバーにまとめられます。エディター、ターミナル、資料を一緒に移動したり、サイズを変えたり、別のスペースに移したりできます。名前で探すことも、すべてを 1 画面に表示することもできます。

- **ウィンドウはそのまま。** ウィンドウにコードを挿入したり、別のプログラムに組み込んだり、管理者として実行したりしません。TabSpace を終了すると元の位置に戻ります。
- **軽量。** Rust 製のプログラムは 2 MB。グループが 1 つあるときのプライベートメモリは約 7 MB で、待機中の処理負荷は測定できないほどです。[測定結果](#軽さと応答速度の測定結果)。
- **PC 内で完結。** 管理者権限もアカウントも不要です。ネットワーク通信のコードはなく、テレメトリも収集しません。ポータブル版ならインストールも不要です。

> **アルファ版です。** テストした PC は 1 台だけです。まず **`Ctrl+Alt+Shift+Q`** を覚えてください。すべてのウィンドウを復元して終了できます。次に[既知の問題](KNOWN-ISSUES.md)をご覧ください。

## 入手方法

64 ビット版 Windows 11 が必要です。管理者権限や追加のコンポーネントは不要です。

[リリースページ](https://github.com/V1rg1lee/TabSpace/releases)で次のいずれかをダウンロードします。どちらにも同じプログラムが入っています。

- **インストーラー** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe`。現在のユーザー用にインストールします。ショートカットやオプションを選べ、設定を引き継いで更新できます。アンインストールもできます。
- **ポータブル版** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`。自分のフォルダーに展開して `tabspace.exe` を起動します。

どちらも未署名のため、発行元が不明という警告が出ることがあります。ファイルの確認を含む手順は[クイックスタート](QUICKSTART.md)をご覧ください。[選び方、更新、アンインストール](INSTALL.md)

**ソースからビルドする場合**は Git、Rust 1.88 以降、Visual Studio の C++ ツールを用意します。

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

時計の横にアイコンが表示されます。

## 主な機能

### アプリをまたいで使えるタブ

`Ctrl+Alt+G` で複数のウィンドウを 1 本のタブバーにまとめます。バーにウィンドウをドロップすると追加でき、タブをバーの外へドラッグすると切り離せます。ピン留め、名前や色の設定、並べ替えのほか、ポインターを合わせてプレビューしたり、複数のタブを選んでまとめて移動したりできます。管理者として実行中のアプリは対象外です。[タブ](../../TABS.md)

![エディターと履歴があるグループのタブバーにターミナルをドロップ。カードに追加位置が表示されます。](../../images/real-tabs.png)

### 分割表示

同じグループのタブを 2～8 個、左右や上下に並べたり、ペインの中にペインを入れたりして同時に表示できます。仕切りをドラッグしてサイズを調整でき、グループは引き続きまとめて移動できます。[分割表示](../../LAYOUTS.md)

![同じタブバーの下に左右に並ぶエディターとターミナル](../../images/real-split.png)

### Mission Control

`Ctrl+Alt+M` で、すべてのスペース、グループ、ウィンドウをライブプレビュー付きで 1 画面に表示します。文字を入力して検索したり、グループを別のスペースにドラッグしたりできます。[使い方](USER_GUIDE.md#mission-control)

| すべてを 1 画面で確認 | 別のスペースに移動 |
|---|---|
| ![Mission Control の上部にスペース、下部にグループとウィンドウが表示されています。](../../images/real-mission.png) | ![ウィンドウを別のスペースにドラッグ中。カードに移動先が表示されています。](../../images/real-mission-drag.png) |

### 画面ごとのスペース

Windows ではすべての画面で同時にデスクトップが切り替わります。このオプションを使うと、**片方の画面だけスペースを切り替え、もう片方はそのままにできます**。試験的な機能で、初期設定ではオフです。[使い方と制限](../../SCREEN-SPACES.md)

![2 画面のうちメイン画面だけがスペース「Research」に切り替わったところ](../../images/real-screens.png)

|  | Windows のデスクトップ | 画面ごとのスペース |
|---|---|---|
| 作成元 | Windows が作成し、TabSpace がデスクトップ間でグループを移動 | TabSpace が Windows のデスクトップとは別に作成 |
| 切り替え | すべての画面で同時に切り替え | 画面ごとに切り替え。連動させることも可能 |
| 操作方法 | 4 本指、`Win+Ctrl+arrows`、タスク ビュー | Mission Control、コマンドパレット、指定したショートカットやジェスチャ |
| タスクバーと Windows の Alt+Tab | 現在のデスクトップのウィンドウを表示 | すべてのウィンドウを表示。選ぶとそのスペースに移動 |

### 作業プロファイル

プロジェクトのグループ、位置、レイアウトに名前を付けて保存し、後日復元できます。移動するウィンドウは事前に確認できます。不足しているアプリは指定した場合だけ起動します。ウィンドウは閉じません。復元は取り消せます。[作業プロファイル](../../WORKSPACES.md)

![ウィンドウを移動する前に復元内容をプレビュー](../../images/real-workspace.png)

### キーボードだけで操作

`Ctrl+Alt+P` でコマンド、タブ、グループ、スペース、作業プロファイルを名前で検索します。`Ctrl+Alt+S` でグループやウィンドウを切り替えます。どのショートカットも変更でき、スクリプトからは[コマンドライン](../../CLI.md)を使えます。[コマンド](../../COMMANDS.md)

| コマンドパレット | ショートカット |
|---|---|
| ![保存済みの作業プロファイルを名前で検索したコマンドパレット](../../images/real-palette.png) | ![すべてのショートカットを変更できる画面](../../images/shortcuts-light.png) |

### 必要に応じて使える機能

初期設定ではすべてオフです。どの機能もボタンで元に戻せます。

- **グループ単位の `Alt+Tab`** と**グループごとに 1 つのタスクバーボタン**。[ガイド](../../INTEGRATION.md)
- **ホットコーナー、画面の端、マウスジェスチャ**。[入力設定](../../INPUTS.md)、[タッチパッド](../../GESTURES.md)
- 「ターミナルを *Development* グループに追加する」など、新しいウィンドウに適用する**ルール**。[ルール](../../WORKSPACES.md)
- **全画面表示専用のスペース**。仮想マシンでの利用も想定しています。**実際の仮想マシンでは未検証**で、シミュレーションのみ行いました。[詳細](../../VIRTUAL-MACHINES.md)

## 4 つの用語

|  |  |
|---|---|
| **タブ** | タブバーに表示される 1 つのウィンドウ |
| **グループ** | 1 本のタブバーにまとまり、一緒に移動するウィンドウの集まり |
| **スペース** | グループやウィンドウがある場所。Windows のデスクトップ、または[画面ごとのスペース](../../SCREEN-SPACES.md) |
| **作業プロファイル** | 後から復元できるように名前を付けて保存した設定ファイル。ウィンドウの配置を記録します。 |

## 困ったときは

タブを 1 つ表示しているとき、TabSpace はグループ内の他のウィンドウを**画面のすぐ外側**に移します。閉じたり、最小化したり、非表示にしたりはしません。次の方法で画面に戻せます。

|  |  |
|---|---|
| 終了するか `Ctrl+Alt+Shift+Q` を押す | すべてのウィンドウが戻ります |
| TabSpace がクラッシュした場合 | 独立した監視プロセスが数秒以内にウィンドウを元に戻します |
| 両方が同時に停止した場合 | `restore-windows.cmd` をダブルクリックするか TabSpace を起動し直す**まで**、ウィンドウが画面外に残ることがあります |

以上の動作は、1 台の PC でテスト用のウィンドウを使って確認しました。他の環境での動作は保証できません。普段どおり作業内容を保存してください。[復旧手順](RECOVERY.md)

## 軽さと応答速度の測定結果

2026 年 12 月 28 日、1 台の PC でウィンドウ 3 つを 1 グループにまとめ、各プログラムを交互に 2 回ずつ測定しました。

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| プライベートメモリ | 6.7 / 6.8 MB | 39.1 / 39.4 MB |
| タブをクリックしてからウィンドウがアクティブになるまでの中央値 | 9.5 / 9.0 ミリ秒 | 25.7 / 26.0 ミリ秒 |
| タブをクリックしてから画面に反映されるまでの中央値 | 45.7 / 45.7 ミリ秒 | 177 / 175 ミリ秒 |
| 分割表示でペインのタイトルバーをドラッグしたときのペイン間のずれ（95 パーセンタイル） | 22 / 22 px | **14 / 14 px** |

表の数値は旧バージョンのものです。0.6.1-alpha.5 は別の画面環境で[直前のバージョンとのみ比較](../../BENCHMARKS.md#security-and-performance-work-061-alpha5)し、メモリは 6.9 MB、画面への反映は 62.1 ミリ秒でした。[WindowTabs](https://github.com/leafOfTree/WindowTabs) には TabSpace にない機能があり、メモリ使用量には .NET ランタイムも含まれます。PC によって結果は異なります。[測定方法とすべての結果](../../BENCHMARKS.md)

## ガイド一覧

| 使い方 |  |
|---|---|
| はじめに | [クイックスタート](QUICKSTART.md) · [インストール、更新、アンインストール](INSTALL.md) · [ユーザーガイド](USER_GUIDE.md) · [復旧手順](RECOVERY.md) · [既知の問題](KNOWN-ISSUES.md) |
| 整理 | [タブ](../../TABS.md) · [分割表示](../../LAYOUTS.md) · [作業プロファイルとルール](../../WORKSPACES.md) · [画面ごとのスペース](../../SCREEN-SPACES.md) · [仮想マシン](../../VIRTUAL-MACHINES.md) |
| 操作 | [コマンド](../../COMMANDS.md) · [ショートカット、ホットコーナー、画面の端](../../INPUTS.md) · [タッチパッド](../../GESTURES.md) · [切り替えパネル、Alt+Tab、タスクバー](../../INTEGRATION.md) · [コマンドライン](../../CLI.md) |

| プロジェクトについて |  |
|---|---|
| 現状 | [進捗状況](../../STATUS.md) · [互換性](../../COMPATIBILITY.md) · [測定結果](../../BENCHMARKS.md) · [アルファ版の準備状況](../../READINESS.md) |
| 内部の仕組み | [アーキテクチャ](../../../ARCHITECTURE.md) · [作業プロファイルの形式](../../PROFILES.md) |
| これまでと今後 | [ロードマップ](../../../ROADMAP.md) · [変更履歴](../../../CHANGELOG.md) |

## プロジェクトに参加する

[GitHub のスターは、より多くの人に TabSpace を知ってもらうきっかけにもなります。](https://github.com/V1rg1lee/TabSpace)

[問題の報告や提案](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [開発への参加、ビルド、テスト](../../../CONTRIBUTING.md) · [セキュリティ上の問題を報告](../../../SECURITY.md)

**翻訳への参加**。英語のインターフェイスを基準に、言語ごとにテキストファイルを 1 つ追加します。コンパイルは不要です。[翻訳方法](../../../TRANSLATING.md)

## ライセンス

[MIT](../../../LICENSE) ライセンスです。著作権表示を残せば自由に使用、変更、再配布できます。無保証です。実行ファイルに含まれる第三者のコンポーネントについては[権利表記](../../../THIRD-PARTY-NOTICES.txt)をご覧ください。
