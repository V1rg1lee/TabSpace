<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# Manuale utente

Cosa puoi fare con il mouse, la tastiera e le impostazioni. Per iniziare leggi la [Guida introduttiva](QUICKSTART.md). Se qualcosa va storto vedi [Recupero](RECOVERY.md).

**È la prima volta?** TabSpace propone un tour al primo avvio. Per rifarlo: icona vicino all’orologio > **Impostazioni** > **Generale** > **Fai il tour**.

## Schede e gruppi

| Azione | Effetto |
|---|---|
| **`Ctrl+Alt+P`** | [Tavolozza dei comandi](#comandi-e-scelte-rapide). Digita cosa vuoi fare o dove vuoi andare |
| `Ctrl+Alt+G` | Scegli le finestre da raggruppare con le frecce, Space, Enter ed Escape  |
| `Ctrl+A` | Seleziona tutte le finestre raggruppabili nell’elenco, anche quelle visibili solo scorrendo. Fai clic o premi Space per deselezionarne una. |
| Fai doppio clic su un punto vuoto della barra delle schede | Ingrandisce il gruppo o ne ripristina le dimensioni precedenti |
| Lascia il puntatore sul pulsante di ingrandimento della barra | Scelta di un posto per tutto il gruppo tra i layout di Windows 11 o quelli di TabSpace. Tenendo prima premuto `Shift` compaiono gli altri |
| Fai clic su una scheda o premi `Ctrl+Alt+→` / `Ctrl+Alt+←` | Cambi scheda |
| Trascina una scheda o premi `Ctrl+Alt+Shift+→` / `←` | La sposti lungo la barra |
| Rilascia una scheda su **un'altra barra** | La sposti in quel gruppo |
| Rilascia una scheda sulla **barra del titolo di una finestra singola** | Crei un gruppo con quella finestra |
| Tieni una scheda sopra la sua finestra, vicino a un bordo | Attivi la [vista divisa](../../LAYOUTS.md) per vedere più schede insieme |
| Rilascia una scheda **in qualsiasi altro punto** | Torna a essere una finestra separata con le dimensioni originali |
| Trascina la barra del titolo della finestra o la parte vuota della barra delle schede | Sposti l'intero gruppo |
| Rilascia un gruppo su un'altra barra | Unisci i due gruppi |
| Rilascia una finestra su una barra o su `+` | La aggiungi al gruppo nel punto indicato |
| Premi `Escape` o fai clic con il pulsante destro durante il trascinamento | Annulli l'operazione senza modifiche |
| Fai doppio clic sul nome del gruppo | Puoi rinominarlo. Per assegnare il primo nome, fai clic con il pulsante destro su una scheda |
| Ferma il puntatore su una scheda non attiva | Vedi l'anteprima della finestra |
| Fai clic sulla freccia in fondo a una barra piena o premi `Ctrl+Alt+↓` | Vedi l'elenco di tutte le schede. La rotellina fa scorrere la barra |
| Fai clic su `×` o con il pulsante centrale | Chiedi all'app di chiudere la finestra |
| Trascina la parte vuota della barra verso il bordo superiore, sinistro o destro dello schermo | Ingrandisci il gruppo o lo agganci alla metà corrispondente dello schermo |
| Fai clic tenendo premuto `Ctrl` o `Shift` | Selezioni più schede per spostarle, fissarle o chiuderle insieme |
| Fai doppio clic su una scheda | Puoi darle un nome |
| Fai clic con il pulsante destro su `+` | Apri un'app nel gruppo |
| Fai clic su `…` | Le azioni principali del gruppo: stacca una finestra, assegna un nome, ordina, ingrandisci, sciogli |
| Clic destro sulle schede selezionate > *Pila di schede* | Le riunisce sotto un solo nome: una [pila](../../TABS.md#stacks-tabs-folded-into-one). Fai clic sul nome per comprimerla o espanderla |
| Fermati su una scheda mentre trascini un file | Compare la finestra in cui puoi rilasciare il file. Sulla scheda di una finestra di Esplora file, il file può essere [rilasciato subito](../../TABS.md#carry-a-file-to-a-tab) |
| Fai clic con il pulsante destro su una scheda | Accedi alle altre opzioni per fissare, colorare, ordinare o chiudere più schede, scegliere lato e dimensioni della barra, mantenere il gruppo in primo piano, cambiare spazio… |
| **`Ctrl+Alt+M`** o menu dell'icona | [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | [Selettore](../../INTEGRATION.md). Gruppi e finestre a partire dagli ultimi usati |
| `Ctrl+Alt+↑` o menu dell'icona | Elenco degli spazi |
| Fai clic con il pulsante destro sull'icona | [Aree di lavoro e regole](../../WORKSPACES.md), impostazioni, ripristino dell'ultimo gruppo sciolto |
| **`Ctrl+Alt+Shift+Q`** | **Ripristina tutto ed esci** |

**[Guida completa alle schede](../../TABS.md)** · [Vista divisa](../../LAYOUTS.md)

| Anteprima al passaggio del puntatore | Spostamento di una scheda su un'altra barra |
|---|---|
| ![Anteprima di una scheda in secondo piano](../../images/preview-dark.png) | ![Scheda trascinata da un gruppo a un altro con un riquadro che indica la destinazione](../../images/move-dark.png) |

Durante il trascinamento un piccolo riquadro segue il puntatore e indica cosa succederà quando rilascerai il pulsante del mouse. Fino a quel momento non cambia nulla.

Quando sposti o ridimensioni un gruppo vedi solo la finestra attiva. Le altre aspettano fuori dagli schermi. Con una sola ombra attorno al gruppo, come all'inizio, restano sempre lì.

## Terminologia

|  |  |
|---|---|
| **Scheda** | Una finestra rappresentata nella barra delle schede |
| **Gruppo** | Finestre che condividono una barra e si spostano insieme |
| **Pila** | Alcune schede di un gruppo riunite sotto un solo nome |
| **Spazio** | Il luogo in cui si trovano gruppi e finestre. Può essere un desktop virtuale di Windows o, se attivi [l'apposita opzione](../../SCREEN-SPACES.md), uno degli spazi che TabSpace crea per ogni schermo |
| **Area di lavoro** | Un file che contiene la disposizione salvata con un nome per [ripristinarla in seguito](../../WORKSPACES.md). Le finestre restano nei rispettivi spazi |

## Mission Control

`Ctrl+Alt+M` mostra tutto su un solo schermo. In alto vedi gli spazi e sotto i gruppi dello spazio selezionato, le loro schede e le finestre senza gruppo. Le anteprime si aggiornano in tempo reale.

![Mission Control con gli spazi in alto e, sotto, un gruppo con due schede visibili e una finestra singola](../../images/real-mission.png)

| Azione | Effetto |
|---|---|
| Inizia a digitare | Cerchi in tutti gli spazi per app, titolo, gruppo o spazio. Premi `Enter` per andare al primo risultato |
| Frecce, `Tab`, `Enter` | Scegli uno spazio, un riquadro o una scheda e passa all'elemento scelto |
| Fai clic su uno spazio | Ne vedi il contenuto senza cambiare spazio. Un secondo clic ti porta lì |
| Fai clic su un riquadro o una scheda | Passi a quella finestra nel suo spazio |
| Trascina un gruppo su uno spazio o su `+` | Lo sposti in quello spazio o in uno nuovo |
| Trascina una scheda o una finestra su un gruppo, una finestra, uno spazio o un punto vuoto | Nell'ordine, la aggiungi al gruppo, crei un gruppo, la sposti o la separi dal gruppo |
| Fermati su uno spazio durante il trascinamento | Compaiono i suoi riquadri. Puoi rilasciare l'elemento in uno di essi |
| Trascina una scheda nel suo riquadro o premi `Ctrl+←` / `Ctrl+→` | Cambi l'ordine delle schede |
| Trascina un gruppo su un altro gruppo o su una finestra | Li unisci |
| `Ctrl+S`, `Ctrl+O` | Salvi lo spazio selezionato come [area di lavoro](../../WORKSPACES.md) oppure apri l'elenco delle aree di lavoro |
| Clic con `Ctrl` o `Shift`, oppure `Space` | Selezioni più finestre per trascinarle insieme |
| Clic con il pulsante destro su una scheda, `Shift+F2` | Apri il menu della scheda oppure le dai un nome |
| `F2`, due pressioni di `Delete` | Rinomini uno spazio o un gruppo oppure rimuovi uno spazio solo se è vuoto e non è visualizzato |
| `Escape` | A ogni pressione annulli il trascinamento, poi cancelli la ricerca e infine chiudi senza modifiche |

| Spostamento di una finestra in un altro spazio | Unione di due gruppi |
|---|---|
| ![Una finestra trascinata verso un altro spazio con un riquadro che indica la destinazione](../../images/real-mission-drag.png) | ![Un gruppo trascinato su un altro](../../images/mission-control-join-light.png) |

Mission Control si apre sullo schermo del puntatore. Una volta chiuso, non resta in esecuzione. Se un'app blocca l'acquisizione dello schermo, al posto dell'anteprima compare la sua icona. Puoi aprirla come le altre. Per aprire Mission Control con tre dita vedi [Gesti](../../GESTURES.md).

## Comandi e scelte rapide

- La tavolozza dei comandi trova comandi, schede aperte, gruppi, spazi e aree di lavoro salvate. [Tutti i comandi](../../COMMANDS.md).
- Scegli **Impostazioni** > **Scelte rapide da tastiera** nel menu dell'icona per modificare una combinazione o assegnarla a un'area di lavoro, a uno spazio o a un gruppo. I conflitti vengono segnalati prima del salvataggio.
- In **Impostazioni** > **Angoli, bordi e gesti** scegli quali comandi eseguire con il mouse e quali app ignorare. All'inizio tutti i comandi del mouse sono disattivati. [Guida](../../INPUTS.md).
- Quando TabSpace è in esecuzione puoi usare `.\tabspace-cli.exe tabs next` da un terminale o da uno script. [Riga di comando](../../CLI.md).

## Spazi

Il gesto con quattro dita, `Win+Ctrl+arrows` e Visualizzazione attività funzionano come al solito. I gruppi e le barre seguono i desktop. Nell'elenco puoi passare a uno spazio con le frecce ed Enter, una cifra o un clic. Premi `F2` per rinominarlo. L'ultima riga crea un nuovo spazio.

Il gruppo che sposti conserva le finestre, il nome, la posizione e la scheda attiva. Tu resti nello spazio corrente, a meno che non modifichi `follow-moved-group`. Una finestra spostata altrove da Visualizzazione attività esce dal gruppo. Anche una finestra visibile su tutti i desktop lascia il gruppo perché non può seguirlo.

TabSpace crea, rinomina o cambia desktop solo su tua richiesta. Puoi rimuovere un desktop soltanto da Mission Control e solo se è vuoto. Queste funzioni usano interfacce non documentate di Windows. Se un aggiornamento le rende inutilizzabili, non potrai più spostare i gruppi o creare desktop, ma le schede continueranno a funzionare.

Per assegnare a ogni schermo spazi indipendenti, opzione disattivata per impostazione predefinita, vedi [Spazi degli schermi](../../SCREEN-SPACES.md).

## Impostazioni

Fai clic con il pulsante destro sull'icona o modifica il file `state\settings.txt`, che TabSpace legge all'avvio.

| Chiave | Valori | Predefinito |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px), `icons` | `normal` |
| `bar-side` | `top`, `bottom`, `left`, `right` | `top` |
| `bar-hide` | `never`, `always` (passa con il puntatore sulla linea sottile per vedere la barra) | `never` |
| `bar-width` | Larghezza delle barre a sinistra o a destra, da 120 a 400 | `200` |
| `close-button` | `active`, `hover`, `never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *Pulsante di chiusura* (**Impostazioni** > **Gruppi**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *Layout al passaggio del puntatore su Ingrandisci* | `windows` |
| `folder-drops` | `yes`, `no`: [Rilascia i file sulla scheda di una cartella](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`: ogni scheda mantiene la propria dimensione e il gruppo prende quella della scheda mostrata; `no` | `no` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes` (dopo l'ultima scheda torna alla prima), `no` | `yes` |
| `follow-moved-group` | `yes` (passa allo spazio in cui sposti un gruppo), `no` | `no` |
| `restore-spaces` | `yes` (all'avvio riporta nel proprio spazio un gruppo che si trova in un altro), `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window` (schermo su cui si apre Mission Control) | `pointer` |
| `animations` | `yes`, `no`. Le animazioni sono disattivate anche quando Windows non le mostra | `yes` |
| `language` | `en`, `system` o il codice di un file nella cartella `locales` | `en` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | Una combinazione come `Ctrl+Alt+Right` o `Win+F6`, oppure `none` | Vedi [sopra](#schede-e-gruppi) |
| `palette` | Come sopra | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | Come sopra | `none` |
| `tab-keys` | Ad esempio `Ctrl+Win` insieme a una cifra da 1 a 9 per andare alla scheda corrispondente, oppure `none` | `none` |
| `color` | `program.exe blue`, una riga per programma | Nessuno |
| `exclude` | Nome di un programma per riga. Le sue finestre non vengono mai raggruppate | Nessuno |
| `bar-theme`, `saved-theme`, `snap-layout` | **Impostazioni** > **Temi della barra delle schede**; **Impostazioni** > **Aspetto** > **Disposizioni personalizzate** | Nessuno |
| `switcher`, `alt-tab`, `taskbar-groups`… | Vedi [Integrazione](../../INTEGRATION.md#in-the-settings-file) | Solo il selettore è attivo |
| `screen-spaces`… | Vedi [Spazi degli schermi](../../SCREEN-SPACES.md#in-the-settings-file) | Disattivato |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet`… | Vedi [Comandi di input](../../INPUTS.md#in-the-settings-file) | Disattivati |

Windows genera le anteprime direttamente dalle finestre in tempo reale. TabSpace non riceve mai l'immagine, quindi non registra né salva nulla. Le finestre che impediscono l'acquisizione dello schermo non mostrano anteprime.

Con `regroup = applications` il gruppo viene ricreato con un'altra finestra dello stesso programma se quella originale non c'è più, ad esempio dopo il riavvio del PC. Con `same-windows` sono ammesse solo le finestre ancora aperte.

**Passaggio dalla versione 0.1.0**. Le impostazioni e i gruppi in `etat\` vengono letti una volta e copiati in `state\` con nomi inglesi. La vecchia cartella viene conservata per consentire di continuare a usare la versione 0.1.0. Vedi [Architettura](../../../ARCHITECTURE.md#data-of-version-010).

## Cambiare scheda con tre dita

TabSpace non modifica le impostazioni di Windows. Vai in **Impostazioni > Bluetooth e dispositivi > Touchpad > Gesti avanzati** e registra `Ctrl+Alt+→` per lo scorrimento verso sinistra e `Ctrl+Alt+←` per lo scorrimento verso destra. Lascia invariati i gesti con quattro dita. Windows li usa per cambiare desktop. Per le istruzioni dettagliate e i limiti vedi [Gesti](../../GESTURES.md).
