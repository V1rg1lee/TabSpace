<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Recupero

Per mostrare una scheda, TabSpace sposta le altre finestre del gruppo appena fuori dagli schermi. Restano normali finestre delle rispettive app, che continuano a funzionare anche se TabSpace si ferma. Una finestra rimasta fuori dallo schermo, però, non si vede finché non viene riportata al suo posto. Quando esci da TabSpace, se ne occupa il programma stesso. In caso di arresto anomalo interviene un secondo processo, il processo di sorveglianza. Ecco cosa fare se non basta.

## Prova in questo ordine

|  | Procedura | Risultato |
|---|---|---|
| 1 | Premi **`Ctrl+Alt+Shift+Q`** | Tutte le finestre tornano al loro posto e TabSpace si chiude |
| 2 | Dal menu dell'icona accanto all'orologio scegli **Ripristina tutto ed esci** | Stesso risultato |
| 3 | Se hai installato TabSpace, scegli **Ripristina le mie finestre (TabSpace)** dal menu Start. In alternativa fai doppio clic su **`restore-windows.cmd`** nella cartella del programma oppure esegui `.\tabspace.exe restore` | Stesso comando dall'esterno. Se TabSpace non è più in esecuzione o non risponde entro tre secondi, le finestre vengono ripristinate in base al registro di recupero |
| 4 | Termina `tabspace.exe` in Gestione attività (`Ctrl+Shift+Esc`) | Il processo di sorveglianza ripristina le finestre in pochi secondi |
| 5 | Riavvia `tabspace.exe` e poi esci | All'avvio vengono recuperate le finestre rimaste fuori dallo schermo dopo un arresto anomalo |

Se le uniche finestre che non vedi sono quelle degli altri spazi di uno schermo, scegli **Mostra le finestre di tutti gli spazi** dal menu dell'icona. TabSpace resta in esecuzione.

## Se una finestra ancora non si vede

Puoi usare direttamente Windows, senza TabSpace.

1. Passa alla finestra con `Alt+Tab` o fai clic sul suo pulsante sulla barra delle applicazioni.
2. Usa `Win+Shift+←` o `Win+Shift+→` per spostare la finestra attiva su un altro schermo. `Win+↑` la ingrandisce.
3. Con `Win+Tab` puoi verificare se si trova su un altro desktop.

Se un'app si è chiusa da sola, non compare più sulla barra delle applicazioni. TabSpace chiude una finestra solo se lo chiedi.

## Dopo il riavvio del computer

Come di consueto, le finestre di prima non ci sono più. I gruppi vengono ricreati quando riapri le stesse app. Per evitarlo, imposta `regroup = no` nel file `state\settings.txt`.

## Se l'installazione o la disinstallazione si interrompe

Non viene modificato nulla finché TabSpace non si è chiuso e tutte le finestre non sono tornate al loro posto. Il messaggio indica quale condizione non è soddisfatta.

1. **TabSpace è ancora in esecuzione**. Segui i passaggi 1, 2 e 4 sopra, poi riprova.
2. **Alcune finestre potrebbero non essere tornate al loro posto**. Segui il passaggio 3 o 5 e riprova. Se il messaggio ricompare, controlla le finestre come descritto sopra. Se ci sono tutte, rinomina `state\journal.txt` e riprova.

Non eliminare la cartella di TabSpace mentre una finestra è fuori dallo schermo. Contiene i file necessari per recuperarla.

## Se le impostazioni impediscono l'avvio

1. Esci da TabSpace.
2. Rinomina la cartella `state` accanto a `tabspace.exe`. Al prossimo avvio ne verrà creata una nuova con le impostazioni predefinite.
3. Nella vecchia cartella restano gruppi, regole e aree di lavoro (`state\profiles`). Ricopia nella nuova ciò che ti serve.

Una riga danneggiata nelle impostazioni o in un file di lingua viene ignorata e non impedisce l'avvio.

## Come restituire il controllo a Windows

| Opzione inizialmente disattivata | Come disattivarla |
|---|---|
| Alt+Tab apre il selettore, gruppi sulla barra delle applicazioni | Icona > **Impostazioni** > **Selettore e Windows** > **Restituisci il controllo a Windows** |
| Ogni schermo ha i propri spazi | Icona > **Impostazioni** > **Spazi** |
| Angoli, bordi e gesti | Icona > **Impostazioni** > **Angoli, bordi e gesti** |
| Avvia con Windows | Icona > **Impostazioni** > **Generale** > **Avvia con Windows** |

## Segnala il problema

[Apri una segnalazione](https://github.com/V1rg1lee/TabSpace/issues/new/choose) indicando l'ultima azione eseguita e la versione. Il file `state\diagnostic.log` è utile perché contiene nomi dei programmi, posizioni e orari, senza i titoli delle finestre. **Leggilo prima di inviarlo** e non inviare il resto della cartella `state`.

## Prove eseguite

Su un solo computer, con finestre di prova, sono stati verificati l'arresto forzato durante un trascinamento, un cambio di desktop, l'uso dello schermo intero e il ripristino di un'area di lavoro. Sono stati provati anche l'arresto dei due processi uno dopo l'altro, la disconnessione simulata di uno schermo e l'uso di registri danneggiati. Se TabSpace **e** il processo di sorveglianza si arrestano nello stesso istante, le finestre non tornano al loro posto finché non esegui il passaggio 3 o 5.
