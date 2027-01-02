<!-- Translation of docs/KNOWN-ISSUES.md, version fe40c7fc5755. The English page prevails. -->
# Problemi noti della versione 0.6.1-alpha.5

Questa versione alfa è usata da poche persone ed è stata provata su **un solo computer** (Windows 11 build 26300, due schermi a 120 e 96 dpi). Ricorda [come uscire](RECOVERY.md) e salva il lavoro come di consueto.

## Cosa può andare storto

|  |  |
|---|---|
| Programma senza firma digitale | Né il programma di installazione né TabSpace hanno un certificato. Al primo avvio SmartScreen può mostrare un avviso e Controllo intelligente delle app può bloccare l'esecuzione |
| Programma di installazione | Test automatici sui computer di GitHub (Windows Server 2025, uno schermo) e prova manuale di una persona su Windows 11 |
| Windows 10, ARM e altre build di Windows 11 | Nessuna prova |
| Più schermi | Solo 120 e 96 dpi. Le novità di 0.6.1-alpha.4 e alpha.5 sono state provate su un solo schermo |
| Riavvio effettivo di Windows con ripristino dei gruppi | Ha funzionato una volta: dopo il riavvio le app sono state aperte e il loro gruppo è tornato. Prova non ripetuta. L’avvio di TabSpace con Windows non è stato provato |
| Riduzione a icona di un gruppo | Funziona nell'uso quotidiano su un computer. L'ultima correzione è probabile, non certa |
| Aggiornamento di Windows | Lo spostamento dei gruppi tra spazi dipende da componenti non documentati di Windows. Se cambiano, lo spostamento smette di funzionare. Le schede continuano a funzionare |
| Arresto simultaneo di TabSpace e del processo di sorveglianza | Le finestre possono restare fuori dallo schermo finché non esegui `restore-windows.cmd` o riavvii il programma |
| Subito dopo l'apertura del menu Start | Se fai clic su una scheda entro un decimo di secondo, il clic può arrivare al menu |
| Una sola ombra (attiva all’inizio), schede con la propria dimensione | Provato con finestre di test, su un solo schermo. Le schede non mostrate attendono fuori dagli schermi: se la barra delle applicazioni o l’applicazione stessa ne chiude una lì, la volta successiva l’applicazione può aprirsi fuori vista. Chiudila invece dalla barra delle schede |
| Arresto anomalo di TabSpace con gli spazi per schermo attivi | Il test è riuscito solo 2 volte su 5, causa sconosciuta, e da allora non è stato ripetuto: richiede due schermi. Se una finestra resta fuori vista, segui la [guida al ripristino](RECOVERY.md) |
| Apertura di un'app nel gruppo tramite `+` | Una volta durante i test la finestra si è aperta fuori dal gruppo. Causa sconosciuta |
| Barra in ritardo di 0,2 s | È successo una sola volta. Causa sconosciuta |
| Ridimensionamento rapido della vista divisa con quattro riquadri o più | Vicino ai separatori si intravede lo sfondo per un istante (nel 13 % dei fotogrammi con quattro riquadri, nel 32 % con otto). Nelle app più lente ad aggiornarsi compaiono zone vuote |
| File rilasciati sulla scheda di una cartella | Provato solo con Esplora file di un computer. Se non viene trovata nessuna cartella, non succede nulla e i file restano dove sono |
| Riquadri dentro riquadri, pile, condizioni delle regole, gesti di più movimenti | Provato solo con finestre di prova, su un solo schermo |
| Giochi a schermo intero | TabSpace li ignora. Nessuna prova con giochi dotati di protezione anti-cheat |
| Browser a schermo intero con uno spazio proprio | Nessuna prova con Chrome, Edge o Firefox. È stato provato un video in VS Code |
| Assistente vocale e altre utilità di lettura dello schermo | La barra viene letta come un testo unico. In Mission Control viene letto solo l'elemento selezionato |

## Funzioni inizialmente disattivate

Queste funzioni cambiano il comportamento di Windows o sono state provate meno. Restano disattivate finché non le attivi e [puoi sempre disattivarle di nuovo](RECOVERY.md#come-restituire-il-controllo-a-windows).

- Gli **spazi degli schermi** e gli **spazi delle app a schermo intero** sono sperimentali. Windows non li offre e TabSpace li simula spostando le finestre fuori dagli schermi. La barra delle applicazioni e Alt+Tab di Windows continuano a mostrare tutte le finestre. La disconnessione di uno schermo è stata solo simulata, senza scollegare fisicamente lo schermo.
- Le **macchine virtuali** sono riconosciute dal nome del programma. **Non sono state provate macchine virtuali reali con VirtualBox, VMware o Hyper-V né sessioni remote reali.**
- **Alt+Tab** gestito da TabSpace e **un pulsante per gruppo** sulla barra delle applicazioni.
- Angoli, bordi, gesti, regole automatiche e avvio con Windows.
- **Ogni scheda mantiene la propria dimensione**.

## Attivo all’inizio, anche se poco provato

- **Layout al passaggio del puntatore su Ingrandisci**: quelli di Windows 11 sono sperimentali. Quelli di TabSpace si scelgono in **Impostazioni** > **Aspetto**.
- **Mantieni una sola ombra intorno al gruppo**, **Rilascia i file sulla scheda di una cartella**: **Impostazioni** > **Gruppi**.

## Limiti voluti

- **App eseguite come amministratore**: Windows non consente a TabSpace di spostarne le finestre, quindi vengono ignorate.
- Snap Assist di Windows propone anche le altre schede del gruppo.
- Un'area di lavoro non può distinguere due finestre dello stesso browser. Lo segnala prima di agire.

## Lingue

L'interfaccia è disponibile in inglese e in venti traduzioni. Le traduzioni sono state controllate automaticamente e visualizzate su un computer, ma **non sono ancora state rilette da persone madrelingua**. [Le correzioni sono benvenute](../../../TRANSLATING.md). I nomi dei tasti restano in inglese. In arabo l'interfaccia è disposta da destra a sinistra; è stata provata solo con finestre di prova, senza una tastiera araba.

## Altre informazioni

[Compatibilità per app](../../COMPATIBILITY.md) · [Stato e priorità](../../STATUS.md) · [Misurazioni](../../BENCHMARKS.md)
