# Risoluzione dei problemi

## Windows o macOS si rifiutano di aprirlo {#windows-or-macos-refuse-to-open-it}

I programmi non sono firmati. In [Primi passi](getting-started.md#windows) c'è
che cosa scegliere.

## La finestra non si apre {#the-window-does-not-open}

Serve un driver grafico con OpenGL 2 o più recente. Alcune macchine virtuali e
alcuni desktop remoti non ne hanno: lì, usa [il comando](command-line.md).

## Trascinare i file non fa nulla {#dropping-files-does-nothing}

Succede sui desktop Linux con Wayland e senza XWayland. Usa **Aggiungi file** e
**Aggiungi cartella**.

## Un file non viene valutato {#a-file-is-not-assessed}

La ragione è nella sua spiegazione. Di solito è in silenzio, è troppo corto o è
in un formato con perdita, dove non c'è un'origine con perdita da cercare. Se
non si è potuto aprire, guarda quali [formati](getting-started.md#formats) non
sono supportati.

## Una registrazione autentica è sospetta {#a-genuine-recording-is-suspicious}

Può succedere: alcune sono filtrate in modo ripido apposta. Leggi **Che
cos’altro potrebbe spiegarlo?** e confrontala con un'altra edizione. È anche la
segnalazione più utile che ci sia:
[dicci](https://github.com/sanchezfauste/fauste-audio-inspector/issues) che cosa
ha mostrato il programma e come sai da dove viene il file. Non allegare audio
protetto da diritto d'autore.

## Un file è cambiato, ma il suo risultato no {#a-file-has-changed-but-its-result-has-not}

Un risultato viene conservato finché la dimensione e la data del file sono le
stesse. Scegli **Analizza di nuovo**.

## Confrontando a orecchio non si sente nulla {#comparing-by-ear-has-no-sound}

Il suono esce dal dispositivo che usa il tuo sistema. Scegline un altro nelle
impostazioni audio del sistema e prepara di nuovo il passaggio.

## Alcuni nomi appaiono come quadratini {#some-names-are-shown-as-boxes}

Nessun carattere del tuo sistema ha quelle lettere. Installane uno che le abbia
e riapri il programma. Non riguarda nient'altro.

## Segnalare un problema {#reporting-a-problem}

I log sono nella cartella `logs`: vedi [Dati e
privacy](data-and-privacy.md#where). Possono contenere percorsi dei tuoi file,
quindi guardali prima di condividerli.
