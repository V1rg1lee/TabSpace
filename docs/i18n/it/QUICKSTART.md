<!-- Translation of docs/QUICKSTART.md, version 34787ed9a89c. The English page prevails. -->
# Guida introduttiva

Dieci minuti dal download al primo gruppo. Non serve saper programmare.

## Requisiti

- **Windows 11 a 64 bit** con processore Intel o AMD. Nessuna prova su Windows 10 o ARM.
- Nient'altro. Non servono privilegi di amministratore, pacchetti Visual C++ o un account.

TabSpace è una **versione alfa provata su un solo computer**. Prima di provarla, salva il tuo lavoro e leggi i [problemi noti](KNOWN-ISSUES.md).

## 1. Scarica

1. Apri la [pagina delle versioni](https://github.com/V1rg1lee/TabSpace/releases). È l'unico sito su cui il progetto pubblica i file. Scarica `SHA256SUMS.txt` e uno di questi due file, che contengono gli stessi programmi:
   - `TabSpace-<version>-win-x64-setup.exe` è il **programma di installazione**, adatto alla maggior parte degli utenti.
   - `TabSpace-<version>-win-x64-portable.zip` è la **versione portatile**, che non installa nulla. [Quale scegliere?](INSTALL.md)
2. **Verifica il file.** Nella cartella in cui l'hai scaricato, fai clic con il pulsante destro in un punto vuoto, scegli **Apri nel Terminale** ed esegui:

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   Il risultato deve coincidere con il valore in `SHA256SUMS.txt`, a prescindere dalle maiuscole. In caso contrario, elimina il file scaricato.
3. Solo per la versione portatile, fai clic con il pulsante destro sull'archivio, scegli **Estrai tutto…** e indica una tua cartella, ad esempio `Documents\TabSpace`. Evita `Program Files` perché TabSpace salva le impostazioni accanto al programma.

## 2. Avvia

- **Programma di installazione**. Fai doppio clic e segui le istruzioni. Se hai dubbi, lascia la configurazione **Standard (consigliata)**. Potrai cambiare tutto in seguito.
- **Versione portatile**. Fai doppio clic su `tabspace.exe` nella cartella estratta.

Accanto all'orologio compare un'icona. A volte devi fare clic sulla freccia `^` per vederla. Trascinala accanto all'orologio per tenerla in vista.

**Windows potrebbe avvisarti che l'autore è sconosciuto**, perché il programma non ha una firma digitale. Se la verifica ha avuto esito positivo, scegli **Ulteriori informazioni** e poi **Esegui comunque**. Se il computer blocca il programma senza offrirti questa scelta, per via di Controllo intelligente delle app o di un criterio aziendale, non puoi usare TabSpace su quel computer. Non disattivare le protezioni di Windows.

## 3. Impara come uscire

| Obiettivo | Procedura |
|---|---|
| Riportare tutte le finestre al loro posto e uscire | Premi **`Ctrl+Alt+Shift+Q`** oppure scegli **Ripristina tutto ed esci** dal menu dell'icona |
| Fare lo stesso quando nulla risponde | Dal menu Start scegli **Ripristina le mie finestre (TabSpace)** oppure esegui `restore-windows.cmd` accanto a `tabspace.exe` |

In entrambi i casi le app restano aperte. Per i dettagli vedi [Recupero](RECOVERY.md).

## 4. Crea un gruppo

1. Apri due o tre finestre, ad esempio un browser, una cartella e un documento di testo.
2. Premi **`Ctrl+Alt+G`**. Seleziona le finestre con le frecce e Space, poi premi Enter.
3. Sopra le finestre compare una barra con una scheda per ciascuna. Fai clic su una scheda oppure usa `Ctrl+Alt+→` e `Ctrl+Alt+←`.

Trascina il gruppo dalla barra. Tutte le finestre si spostano insieme. Prova anche queste azioni.

| Obiettivo | Procedura |
|---|---|
| Aggiungere una finestra | Trascinala dalla barra del titolo sulla barra delle schede |
| Separare una finestra | Trascina la scheda fuori dalla barra |
| Vedere due finestre insieme | Trascina una scheda sulla sua finestra, vicino a un bordo. Quando la zona diventa blu, rilascia il pulsante del mouse per attivare la [vista divisa](../../LAYOUTS.md) |
| Vedere altre opzioni | Fai clic con il pulsante destro su una scheda |

![Un terminale trascinato sulla barra di un gruppo. Un riquadro indica dove verrà inserito](../../images/real-tabs.png)

## 5. Vedi tutto

Premi **`Ctrl+Alt+M`** per aprire Mission Control. In alto vedi gli spazi e sotto i rispettivi gruppi e finestre. Fai clic su un elemento per raggiungerlo o trascinalo in un altro spazio. Digita per cercare e premi `Escape` per chiudere.

| Tasti |  |
|---|---|
| `Ctrl+Alt+P` | Tavolozza dei comandi. Digita cosa vuoi fare |
| `Ctrl+Alt+S` | Selettore. Gruppi e finestre a partire dagli ultimi usati |

Puoi modificare ogni combinazione dal menu dell'icona scegliendo **Impostazioni** > **Scelte rapide da tastiera**. Per cambiare lingua scegli **Impostazioni** > **Generale** > **Lingua**.

## Funzioni inizialmente disattivate

Nel menu dell'icona > **Impostazioni** puoi attivare il passaggio tra gruppi con `Alt+Tab`, un pulsante per gruppo sulla barra delle applicazioni, angoli, bordi e gesti, regole automatiche, spazi indipendenti per ogni schermo, uno spazio per le app a schermo intero e l'avvio con Windows. [Funzioni e limiti di ogni opzione](KNOWN-ISSUES.md#funzioni-inizialmente-disattivate)

## Rimozione

- **Versione installata**. In Windows vai in **Impostazioni > App > App installate > TabSpace > Disinstalla**. Ti verrà chiesto se eliminare anche le impostazioni.
- **Versione portatile**. Se hai attivato **Impostazioni** > **Generale** > **Avvia con Windows**, disattivalo. Esci con `Ctrl+Alt+Shift+Q` ed elimina la cartella. Le impostazioni e le aree di lavoro si trovano nella sottocartella `state`. Conservane una copia se pensi di riutilizzarle.

[Altre informazioni](INSTALL.md#rimozione)

## Se qualcosa va storto

Se non vedi più le finestre, leggi [Recupero](RECOVERY.md), poi [segnala il problema](https://github.com/V1rg1lee/TabSpace/issues/new/choose). Indica l'ultima azione eseguita, la versione (nel nome del file) e cosa hai visto. Non inviare schermate personali o titoli di documenti.

Passo successivo: [Manuale utente](USER_GUIDE.md)
