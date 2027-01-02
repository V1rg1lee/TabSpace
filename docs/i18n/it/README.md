<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/it-dark.svg">
  <img src="../../images/readme/it-light.svg" width="100%" alt="TabSpace — Schede per le tue app di Windows.">
</picture></p>

<p align="center"><strong>Riunisci app diverse in un’unica barra delle schede, dividi la vista e sposta le finestre insieme.</strong><br>
Gratuito e open source · Windows 11 x64 · Nessun privilegio di amministratore, nessun account e nessuna telemetria.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/it-exe.svg" alt="Scarica installer (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/it-zip.svg" alt="Versione portatile (.zip)"></a>
</p>

<p align="center"><strong>Versione alfa · File senza firma digitale</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Note di rilascio (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#requisiti"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Scritto in Rust"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
Ti piace TabSpace? Sostieni lo sviluppo con una stella su GitHub.</p>

---

<p align="center"><a href="#cosa-puoi-fare">Funzionalità</a> · <a href="#scarica-tabspace">Scarica</a> · <a href="QUICKSTART.md">Guida introduttiva</a> · <a href="USER_GUIDE.md">Manuale utente</a> · <a href="KNOWN-ISSUES.md">Problemi noti</a> · <a href="#altre-letture">Tutte le guide</a></p>

<details>
<summary>🌐 Leggi in 21 lingue</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · Italiano · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Guarda la demo completa — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Guarda la demo completa</strong></a> · <em>Presentazione animata, con audio.</em></p>

Dieci finestre aperte e in primo piano c'è sempre quella sbagliata. TabSpace riunisce in un'unica barra le finestre che usi insieme, **anche se appartengono ad app diverse**. Puoi spostare e ridimensionare l'editor, il terminale e la documentazione come un tutt'uno, anche quando cambi spazio. Trovi ogni finestra per nome o le vedi tutte su un solo schermo.

- **Le finestre restano normali finestre.** TabSpace non inietta codice, non si aggancia ad altri programmi e non viene eseguito come amministratore. Quando esci, le finestre tornano al loro posto.
- **È leggero.** Un solo programma in Rust da 2 MB. Con un gruppo usa circa 7 MB di memoria privata e a riposo non genera attività misurabile. [I dati](#consumo-di-risorse-in-cifre).
- **Tutto resta sul tuo computer.** Non servono privilegi di amministratore né un account. Nessun codice di rete, nessuna telemetria. La versione portatile non richiede installazione.

> **Versione alfa.** Provata su un solo computer. Prima di tutto impara come uscire. **`Ctrl+Alt+Shift+Q`** riporta tutte le finestre al loro posto e chiude TabSpace.
> Poi leggi i [problemi noti](KNOWN-ISSUES.md).

## Scarica TabSpace

Serve Windows 11 a 64 bit. Non occorrono privilegi di amministratore o componenti aggiuntivi.

Dalla [pagina delle versioni](https://github.com/V1rg1lee/TabSpace/releases) scarica uno dei due file. Contengono gli stessi programmi.

- **Programma di installazione** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe`. Installa TabSpace solo per te. Puoi scegliere i collegamenti e le opzioni, aggiornare il programma conservando le impostazioni e disinstallarlo completamente.
- **Versione portatile** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip`. Estrai l'archivio in una tua cartella e avvia `tabspace.exe`.

Nessuno dei due file ha ancora una firma digitale, quindi Windows potrebbe avvisarti che l'autore è sconosciuto. La [guida introduttiva](QUICKSTART.md) descrive tutti i passaggi, inclusa la verifica del file. [Scelta della versione, aggiornamento e rimozione](INSTALL.md)

**Dal codice sorgente.** Con Git, Rust 1.88 o successivo e gli strumenti C++ di Visual Studio, esegui questi comandi:

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Accanto all'orologio compare un'icona.

## Cosa puoi fare

### Schede di app diverse

`Ctrl+Alt+G` riunisce le finestre sotto una sola barra. Per aggiungere una finestra, trascinala sulla barra. Per separarla, trascina la scheda fuori dalla barra. Puoi fissare, rinominare, colorare e ordinare le schede. Ferma il puntatore su una scheda per vederne l'anteprima o selezionane più di una per spostarle insieme. Le app eseguite come amministratore sono escluse. [Schede](../../TABS.md)

![Un terminale trascinato sulla barra di un gruppo con un editor e una cronologia. Un riquadro indica la destinazione](../../images/real-tabs.png)

### Vista divisa

Visualizza da due a otto schede di un gruppo alla volta, affiancate, una sopra l'altra o in riquadri dentro riquadri. Trascina i separatori per ridimensionare i riquadri. Puoi ancora spostare tutto il gruppo insieme. [Vista divisa](../../LAYOUTS.md)

![Un editor e un terminale affiancati sotto la stessa barra](../../images/real-split.png)

### Mission Control

Con `Ctrl+Alt+M` vedi tutti gli spazi, i gruppi e le finestre su un solo schermo, con anteprime in tempo reale. Digita per cercare o trascina un gruppo in un altro spazio. [Funzioni di Mission Control](USER_GUIDE.md#mission-control)

| Tutto su uno schermo | Da uno spazio all'altro |
|---|---|
| ![Mission Control con gli spazi in alto e un gruppo e una finestra in basso](../../images/real-mission.png) | ![Una finestra trascinata verso un altro spazio con un riquadro che mostra la destinazione](../../images/real-mission-drag.png) |

### Spazi indipendenti per ogni schermo

Windows cambia desktop su tutti gli schermi contemporaneamente. Con questa opzione **puoi passare a un altro spazio su uno schermo senza cambiare quello sull'altro**. È una funzione sperimentale, inizialmente disattivata. [Guida e limiti](../../SCREEN-SPACES.md)

![Lo schermo principale è passato allo spazio “Research”, il secondo non è cambiato](../../images/real-screens.png)

|  | Desktop di Windows | Spazi degli schermi |
|---|---|---|
| Chi li crea | Windows. TabSpace sposta i gruppi da un desktop all'altro | TabSpace, in aggiunta ai desktop di Windows |
| Come cambiano | Su tutti gli schermi insieme | Su uno schermo alla volta o su tutti se li sincronizzi |
| Come passare da uno all'altro | Gesto con quattro dita, `Win+Ctrl+arrows`, Visualizzazione attività | Mission Control, tavolozza dei comandi, scelte rapide o gesti personalizzati |
| Barra delle applicazioni e Alt+Tab di Windows | Elencano le finestre del desktop corrente | Elencano tutte le finestre. Se ne scegli una, passi al suo spazio |

### Aree di lavoro

Salva con un nome i gruppi, le posizioni e le disposizioni di un progetto per ripristinarli un altro giorno. TabSpace ti mostra prima cosa si sposterà. Avvia le app mancanti solo se lo chiedi e non chiude nulla. Puoi annullare il ripristino. [Aree di lavoro](../../WORKSPACES.md)

![Anteprima del ripristino prima che le finestre si spostino](../../images/real-workspace.png)

### Tutto da tastiera

`Ctrl+Alt+P` trova per nome comandi, schede, gruppi, spazi e aree di lavoro. `Ctrl+Alt+S` consente di passare tra gruppi e finestre. Puoi modificare tutte le scelte rapide. Per gli script è disponibile la [riga di comando](../../CLI.md). [Comandi](../../COMMANDS.md)

| Tavolozza dei comandi | Scelte rapide |
|---|---|
| ![Un'area di lavoro salvata e trovata per nome nella tavolozza dei comandi](../../images/real-palette.png) | ![Pagina per modificare le scelte rapide da tastiera](../../images/shortcuts-light.png) |

### Funzioni facoltative

Sono disattivate finché non le attivi. Per ciascuna c'è un pulsante per tornare indietro.

- **`Alt+Tab` per passare da un gruppo all'altro** e **un pulsante per gruppo sulla barra delle applicazioni**. [Guida](../../INTEGRATION.md)
- **Angoli e bordi dello schermo, gesti del mouse**. [Comandi di input](../../INPUTS.md), [touchpad](../../GESTURES.md)
- **Regole** per le nuove finestre, ad esempio “Aggiungi i terminali al gruppo *Development*”. [Regole](../../WORKSPACES.md)
- **Uno spazio per le app a schermo intero**, pensato anche per le macchine virtuali. **Nessuna prova con una macchina virtuale reale**, solo una simulazione. [Dettagli](../../VIRTUAL-MACHINES.md)

## Quattro termini

|  |  |
|---|---|
| **Scheda** | Una finestra rappresentata nella barra delle schede |
| **Gruppo** | Finestre che condividono una barra e si spostano insieme |
| **Spazio** | Il luogo in cui si trovano gruppi e finestre. Può essere un desktop di Windows o uno [spazio di un singolo schermo](../../SCREEN-SPACES.md) |
| **Area di lavoro** | Un file che contiene la disposizione salvata con un nome per ripristinarla in seguito. Le finestre restano nei rispettivi spazi |

## Se qualcosa va storto

Per mostrare una scheda, TabSpace tiene le altre finestre del gruppo **appena fuori dagli schermi**. Non le chiude, non le riduce a icona e non le nasconde. Ecco perché è importante sapere come recuperarle.

|  |  |
|---|---|
| Esci o premi `Ctrl+Alt+Shift+Q` | Tutte le finestre tornano al loro posto |
| TabSpace si arresta in modo anomalo | Un secondo processo di sorveglianza ripristina le finestre in pochi secondi |
| Entrambi si arrestano nello stesso istante | Le finestre possono restare fuori dallo schermo **finché** non fai doppio clic su `restore-windows.cmd` o riavvii TabSpace |

Queste situazioni sono state verificate su un solo computer con finestre create per i test. Nessun programma può garantire di più. Salva il tuo lavoro come di consueto. [Recupero passo per passo](RECOVERY.md)

## Consumo di risorse in cifre

Un gruppo di tre finestre su un solo computer, il 28 dicembre 2026. Due prove per programma, a turno.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Memoria privata | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Dal clic sulla scheda all'attivazione della finestra, mediana | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Dal clic sulla scheda all'aggiornamento dello schermo, mediana | 45,7 / 45,7 ms | 177 / 175 ms |
| Distanza tra i riquadri nella vista divisa durante il trascinamento dalla barra del titolo di uno di essi, 95° percentile | 22 / 22 px | **14 / 14 px** |

Interpreta i dati con cautela. Si riferiscono a una versione precedente. La 0.6.1-alpha.5 è stata [confrontata solo con la versione precedente](../../BENCHMARKS.md#security-and-performance-work-061-alpha5), con altri schermi (6,9 MB, 62,1 ms per l'aggiornamento dello schermo). [WindowTabs](https://github.com/leafOfTree/WindowTabs) offre funzioni assenti in TabSpace e la memoria misurata comprende il runtime .NET. Su un altro computer i risultati saranno diversi. [Metodo e risultati completi](../../BENCHMARKS.md)

## Altre letture

| Uso del programma |  |
|---|---|
| Primi passi | [Guida introduttiva](QUICKSTART.md) · [Installazione, aggiornamento e rimozione](INSTALL.md) · [Manuale utente](USER_GUIDE.md) · [Recupero](RECOVERY.md) · [Problemi noti](KNOWN-ISSUES.md) |
| Organizzazione | [Schede](../../TABS.md) · [Vista divisa](../../LAYOUTS.md) · [Aree di lavoro e regole](../../WORKSPACES.md) · [Spazi degli schermi](../../SCREEN-SPACES.md) · [Macchine virtuali](../../VIRTUAL-MACHINES.md) |
| Comandi | [Comandi](../../COMMANDS.md) · [Scelte rapide, angoli e bordi](../../INPUTS.md) · [Touchpad](../../GESTURES.md) · [Selettore, Alt+Tab e barra delle applicazioni](../../INTEGRATION.md) · [Riga di comando](../../CLI.md) |

| Il progetto |  |
|---|---|
| Situazione | [Stato attuale](../../STATUS.md) · [Compatibilità](../../COMPATIBILITY.md) · [Misurazioni](../../BENCHMARKS.md) · [Pronti per la versione alfa?](../../READINESS.md) |
| Come funziona | [Architettura](../../../ARCHITECTURE.md) · [Formato delle aree di lavoro](../../PROFILES.md) |
| Evoluzione | [Piano di sviluppo](../../../ROADMAP.md) · [Cronologia delle modifiche](../../../CHANGELOG.md) |

## Partecipa

[Una stella su GitHub aiuta anche altre persone a scoprire TabSpace.](https://github.com/V1rg1lee/TabSpace)

[Segnala un problema o proponi un'idea](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Contribuisci, compila e prova](../../../CONTRIBUTING.md) · [Segnala un problema di sicurezza](../../../SECURITY.md)

**Contribuisci alla traduzione.** L'interfaccia è scritta in inglese. Per aggiungere una lingua basta un file di testo, senza ricompilare il programma. [Come tradurre](../../../TRANSLATING.md)

## Licenza

La licenza [MIT](../../../LICENSE) permette di usare, modificare e condividere liberamente il programma conservando l'avviso di copyright. Non viene fornita alcuna garanzia. Consulta gli [avvisi](../../../THIRD-PARTY-NOTICES.txt) sui componenti di terze parti inclusi negli eseguibili.
