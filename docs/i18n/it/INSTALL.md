<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Installazione, aggiornamento e rimozione

Entrambe le versioni contengono gli stessi due programmi e funzionano su Windows 11 a 64 bit senza privilegi di amministratore.

|  | Programma di installazione | Versione portatile |
|---|---|---|
| File | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| A chi serve | Alla maggior parte degli utenti | A chi vuole usare una chiavetta USB, fare una prova o usare un computer su cui non si può installare nulla |
| Destinazione | `%LocalAppData%\Programs\TabSpace` o una cartella a scelta | La cartella in cui estrai l'archivio |
| Collegamenti e avvio con Windows | Li scegli durante l'installazione | L'avvio con Windows si imposta in **Impostazioni** > **Generale** di TabSpace |
| Impostazioni | Nella cartella `state` accanto al programma | Come nella versione installata |
| Aggiornamento | Esegui il programma di installazione della nuova versione | Sostituisci i file conservando `state` |
| Rimozione | **Impostazioni > App > App installate** | Elimina la cartella |

Nessuna delle due versioni ha una firma digitale. Windows potrebbe avvisarti che l'autore è sconosciuto. [Come procedere](QUICKSTART.md#2-avvia). Non disattivare mai le protezioni di Windows per questo motivo.

## Programma di installazione

Prima scegli la lingua del programma di installazione. Sceglierai quella di TabSpace in una pagina successiva.

Indica una cartella e scegli la configurazione iniziale.

- **Standard (consigliata)**. Schede, vista divisa, Mission Control e scelte rapide. `Alt+Tab` e la barra delle applicazioni funzionano come in Windows.
- **Avanzata**. Oltre alle funzioni standard, `Alt+Tab` mostra i gruppi e sulla barra delle applicazioni compare un pulsante per gruppo.

![Pagina del programma di installazione per la scelta della configurazione iniziale](../../images/installer.png)

Nella pagina successiva puoi impostare singolarmente i collegamenti, l'avvio con Windows, `Alt+Tab`, la barra delle applicazioni e la funzione sperimentale [Spazi degli schermi](../../SCREEN-SPACES.md), disattivata in entrambe le configurazioni. Potrai modificare tutto dalle **Impostazioni** di TabSpace. Qui non compare l'opzione [Spazio per le app a schermo intero](../../SCREEN-SPACES.md) perché richiede un elenco di app da scegliere in TabSpace.

L'installazione non aggiunge servizi o driver, non installa nulla per gli altri utenti del computer e non richiede un riavvio.

## Aggiornamento

Esegui il programma di installazione della nuova versione. Mantiene cartella, impostazioni, gruppi, aree di lavoro, lingua e opzioni senza chiederti di confermarli. Ogni volta ti chiede solo la lingua del programma di installazione.

Se TabSpace è in esecuzione, prima riporta tutte le finestre al loro posto e si chiude, come quando premi `Ctrl+Alt+Shift+Q`. Il programma di installazione verifica che l'operazione sia riuscita. In caso contrario **non cambia nulla** e non forza mai la chiusura di TabSpace. Al prossimo avvio i gruppi verranno ricreati.

## Rimozione

Vai in **Impostazioni > App > App installate > TabSpace > Disinstalla**. TabSpace riporta tutte le finestre al loro posto e si chiude. Se c'è il rischio che una finestra sia ancora fuori dallo schermo, la disinstallazione si interrompe e conserva i file necessari per recuperarla. Vedi [Recupero](RECOVERY.md).

Le impostazioni, i gruppi e le aree di lavoro restano sul computer a meno che tu non scelga di eliminarli. Se reinstalli TabSpace nella stessa cartella, li ritroverai. I file che TabSpace non ha creato non vengono mai eliminati.

## Entrambe le versioni sullo stesso computer

Può essere in esecuzione una sola copia di TabSpace alla volta, indipendentemente dalla versione. Se avvii la seconda, la prima apre l'elenco delle finestre da raggruppare.

Il programma di installazione lascia la copia portatile al suo posto con le sue impostazioni e non consente di sovrascriverla. Per trasferire le impostazioni, esci da TabSpace e copia la **cartella `state`** della versione portatile nella cartella di quella installata. Attiva **Avvia con Windows** nella copia che intendi usare. Windows usa un'unica voce di avvio per entrambe.

## Installazione automatica

| Opzione del programma di installazione | Effetto |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Installa senza mostrare finestre. Il codice 0 indica che l'operazione è riuscita. Un altro codice indica che non è stato modificato nulla |
| `/DIR="C:\My folder"` | Cartella di destinazione |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Attiva solo le opzioni indicate alla prima installazione |
| `/LANG=en` | Lingua |
| `/LOG="file"` | Registra le operazioni eseguite. Il registro contiene percorsi del computer |

Anche il programma di disinstallazione `unins000.exe` nella cartella di TabSpace accetta la prima e l'ultima opzione, oltre a `/REMOVESETTINGS=yes`.
