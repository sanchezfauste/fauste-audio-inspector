# Fauste Audio Inspector, Italiano.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Danneggiato
headline-lossy = Origine con perdita quasi certa
headline-upsampled = Sovracampionamento quasi certo
headline-suspicious = Sospetto
headline-not-assessed = Non valutato
headline-no-indications = Nessun indizio

integrity-intact = Integro
integrity-damaged = Danneggiato
integrity-cannot-be-verified = Non verificabile

## What was found, in a sentence

summary-damaged = Il file è danneggiato: una parte dell’audio manca o non è quello che è stato codificato.
summary-lossy-almost-certain = Molto probabilmente questo audio è stato ricavato da un file con perdita ({ $codec }).
summary-lossy-suspicious = Qualcosa in questo audio è tipico dei file con perdita, ma ha anche spiegazioni innocenti.
summary-lossy-clean = Il controllo dell’origine con perdita non ha trovato niente di insolito.
summary-lossy-format = Questo file è in un formato con perdita, quindi non c’è un’origine con perdita da cercare.
summary-upsampled-almost-certain = Molto probabilmente questo audio è stato fatto a { $source } kHz e poi portato a { $rate } kHz.
summary-upsampled-suspicious = Questo audio potrebbe essere stato fatto a { $source } kHz e poi portato a { $rate } kHz.
summary-dsd-from-pcm = Questo audio potrebbe essere stato fatto a { $source } kHz e poi convertito in DSD.
summary-padded = Solo { $used } dei suoi { $stated } bit contengono informazione.
summary-no-indications = I controlli non hanno trovato niente di insolito. Questo non dimostra da dove viene l’audio.
summary-not-assessed-lossy = Non è stato possibile controllare l’origine con perdita: { $reason }
summary-not-assessed-upsampled = Non è stato possibile controllare il sovracampionamento: { $reason }

reason-unknown-format = non si sa se questo formato è senza perdita.
reason-too-short = la traccia è troppo corta.
reason-too-quiet = la traccia è in silenzio o quasi.
reason-no-high-sound = la traccia ha troppo poco suono nelle alte frequenze esaminate.
reason-repeating = il suono della traccia si ripete in modo così esatto che il caso sembrerebbe un indizio.
reason-too-damaged = c’è troppo poco audio integro di seguito.
reason-rate-not-covered = il controllo non copre questa frequenza di campionamento.
reason-rate-too-low = di solito non si porta niente di più basso a questa frequenza di campionamento.

## Evidence

evidence-cutoff = Il suono si interrompe di netto a { $khz } kHz.
evidence-framing = Ci sono tracce simili a quelle della codifica { $codec }, tutte con lo stesso allineamento.
evidence-framing-certain = Ci sono tracce di codifica { $codec }, tutte con lo stesso allineamento.
evidence-holes = Le alte frequenze, da { $khz } kHz in su, si spengono e si riaccendono a blocchi.
evidence-wall-empty = Il suono si ferma dove finisce quello di una registrazione a { $source } kHz, e sopra non c’è niente.
evidence-wall = Il suono si ferma dove finisce quello di una registrazione a { $source } kHz, anche se sopra resta qualcosa.
evidence-dsd-wall = Il suono si ferma dove finisce quello di una registrazione a { $source } kHz. Sopra c’è, al massimo, il rumore proprio del DSD.
evidence-padded = { $unused ->
    [one] Il bit più basso di ogni campione è zero.
   *[other] I { $unused } bit più bassi di ogni campione sono zero.
}
evidence-gap = Manca dell’audio tra { $from } e { $to }.
evidence-gap-short = Mancano { $ms } ms di audio a { $at }.
evidence-corrupt = Ci sono dati danneggiati a { $at }.
evidence-truncated = Il file finisce prima del tempo: ci sono { $decoded } di { $expected }.
evidence-truncated-short = Il file finisce prima del tempo: mancano gli ultimi { $ms } ms.
evidence-incomplete = Il file dovrebbe durare { $expected }, ma se ne sono potuti leggere solo { $decoded }.
evidence-incomplete-short = Non è stato possibile leggere gli ultimi { $ms } ms del file.
evidence-non-finite = { $count ->
    [one] Un campione non è un numero valido, a { $at }.
   *[other] { $count } campioni non sono numeri validi, il primo a { $at }.
}
evidence-checksum = L’audio non è quello che è stato codificato: la somma di controllo non corrisponde.
evidence-more-faults = { $count ->
    [one] C’è un altro errore.
   *[other] Ci sono altri { $count } errori.
}

share-throughout = Trovato in { $parts } delle { $of } parti analizzate ({ $percent } %), lungo tutta la traccia.
share-between = Trovato in { $parts } delle { $of } parti analizzate ({ $percent } %), tra { $from } e { $to }.

## What else could explain it

alternative-cutoff = La registrazione è stata filtrata durante il mastering, oppure viene da una fonte vecchia o radiofonica.
alternative-framing = La stessa etichetta l’ha pubblicata da un master con perdita, o ha usato un campione con perdita nel missaggio.
alternative-holes = È stato usato un noise gate o una forte riduzione del rumore, oppure la musica è sintetica e molto rada.
alternative-wall = È stato registrato, o ne è stato fatto il mastering, alla frequenza più bassa, oppure non ha suono a frequenze così alte.
alternative-dsd-wall = La stessa etichetta ha fatto così molti SACD, dal suo master digitale. Non è un difetto: il disco contiene quello che aveva il master.
alternative-padded-16 = Un master a 16 bit è stato consegnato in un file più grande. Il suono è lo stesso.
alternative-padded = È stato registrato o elaborato con { $used } bit e salvato in { $stated }. Il suono è lo stesso.
alternative-damaged = Il download o la copia si è interrotto, oppure il disco ha errori.

## What you can do

advice-compare = Confrontalo con un’altra edizione, o con un’estrazione dal disco.
advice-ask = Se l’hai comprato, chiedi al negozio da dove viene il suo master.
advice-original-rate = Se è così, non serve sostituirlo: contiene quello che conterrebbe un file alla frequenza più bassa, occupando più spazio.
advice-again = Scarica o copia di nuovo il file, e conserva questo finché non hai controllato quello nuovo.
advice-nothing = Non c’è niente da fare.
advice-other-check = La sua origine si può ancora controllare in altri modi, per esempio confrontandolo con un’altra edizione.

## What the result cannot rule out

limit-high-bitrate-lossy = I file con perdita di alta qualità possono lasciare troppo poche tracce di codifica per essere notati.
limit-resampled-lossy = Un cambio di frequenza di campionamento cancella la maggior parte delle tracce di codifica di un file con perdita.
limit-not-covered-codecs = Non c’è un controllo specifico per alcuni codec, come Opus.
limit-framing-not-covered = Sopra i 48 kHz non si cercano tracce di codec, solo un taglio.
limit-hidden-padding = Un cambio di volume o del rumore aggiunto possono nascondere che un file aveva meno bit.
limit-gentle-upsampling = Il sovracampionamento con un filtro dolce, o di una fonte senza alte frequenze, non viene notato.
limit-dsd-noise = Ogni DSD ha rumore sopra ciò che si sente: da circa 25 kHz nel DSD64, e più in alto negli altri. Non è un difetto, ma può nascondere che cos’altro c’è.
limit-dsd-source = Un DSD fatto da una registrazione digitale ad alta frequenza di campionamento, o con un filtro dolce, non viene notato.
limit-coverage = È stato possibile esaminare { $parts } delle { $of } parti della traccia.
limit-intact = Integro significa solo che il file contiene quello che vi è stato codificato, da qualunque parte venisse.
limit-cannot-be-verified = Il file non porta una somma di controllo del suo audio, quindi non si può escludere un piccolo cambiamento. La maggior parte dei formati non ne ha.

## How reliable the result is

calibration-lossy = { $count ->
    [0] Nelle prove con { $tracks } tracce autentiche di { $albums } album, nessuna ha dato questo risultato.
   *[other] Nelle prove con { $tracks } tracce autentiche di { $albums } album, questo risultato è uscito { $count } volte.
}
calibration-one-artist = Erano tutte di un solo artista. Altra musica non è stata provata, e potrebbe comportarsi diversamente.
calibration-filtered = Ma applicando un filtro ripido a 20 kHz a quelle stesse tracce, tutte l’hanno dato.
calibration-other-format = Non sono state provate registrazioni autentiche come questa: erano tutte a 44,1 kHz e 16 bit.
calibration-upsampled = Il controllo del sovracampionamento non è stato provato con registrazioni autentiche ad alta risoluzione.

## Files that could not be analysed

error-io = Non è stato possibile leggere il file: { $error }
error-unsupported = Il formato non è supportato.
error-stereo-flac-32 = Il FLAC stereo a 32 bit non è ancora supportato.
error-hybrid-wavpack = Il WavPack con perdita, o con un file di correzione, non è supportato.
error-multichannel-wavpack = Il WavPack con più di due canali non è supportato.
error-dsd-wavpack = Il DSD dentro WavPack non è supportato.
error-float-monkeys-audio = Monkey's Audio con campioni in virgola mobile non è supportato.
error-compressed-dsd = Il DSD compresso con DST non è supportato.
error-multichannel-opus = L’Opus con più di due canali non è supportato.
error-no-audio = Il file non contiene audio.
error-malformed = Il file è malformato: { $error }
error-crashed = Non è stato possibile analizzare il file per un errore dell’applicazione.
error-changed = Il file è cambiato da quando è stato analizzato. Analizzalo di nuovo.
error-no-window =
    Non è stato possibile aprire la finestra: { $error }
    Serve un driver grafico con OpenGL 2 o successivo, che manca in alcune macchine virtuali e desktop remoti. Il comando fauste-inspect funziona anche senza.

## Headings of the explanation

heading-why = Perché?
heading-alternatives = Che cos’altro potrebbe spiegarlo?
heading-advice = Che cosa posso fare?
heading-limits = Che cosa non può escludere
heading-calibration = Quanto è affidabile?

## Worth a listen: what may be damage in the sound itself

heading-listen = Da ascoltare
heading-album = Il suo album
summary-worth-a-listen = Non è stato trovato niente di insolito sull’origine dell’audio, ma c’è qualcosa che merita un ascolto.
listen-dropouts = { $count ->
    [one] Il suono cade per un istante nel silenzio totale a { $times }. Può essere un salto di una cattiva copia, o parte della musica.
   *[other] Il suono cade per un istante nel silenzio totale { $count } volte: { $times }. Possono essere salti di una cattiva copia, o parte della musica.
}
listen-dropouts-habit = Il suono cade per un istante nel silenzio totale { $count } volte. Così tante di solito fanno parte della musica.
listen-stuck = { $count ->
    [one] L’onda resta ferma per un istante a { $times }. Può essere un errore di copia, o parte della musica.
   *[other] L’onda resta ferma per un istante { $count } volte: { $times }. Possono essere errori di copia, o parte della musica.
}
listen-stuck-habit = L’onda resta ferma per un istante { $count } volte. Così tante di solito fanno parte della musica.
listen-clicks = { $count ->
    [one] Potrebbe esserci un clic a { $times }: un solo campione è fuori posto.
   *[other] Potrebbero esserci { $count } clic: { $times }. In ognuno, un solo campione è fuori posto.
}
listen-clicks-habit = Ci sono { $count } campioni singoli fuori posto. Così tanti di solito fanno parte della musica, o vengono da un vinile.

## How a track was mastered

heading-mastering = Com’è il mastering?
mastering-silent = La traccia è in silenzio, quindi non c’è niente da misurare.
mastering-too-short = La traccia è troppo corta, o ha troppo poco suono, per misurarne la gamma dinamica.
mastering-pushed = I suoi picchi spiccano poco sul resto del suono: è forte, con una gamma dinamica bassa. È comune nella musica spinta per suonare forte.
mastering-narrow = I suoi picchi spiccano poco sul resto del suono: ha una gamma dinamica bassa. Sono così anche i suoni tenuti, come quelli di un organo.
mastering-moderate = I suoi picchi spiccano un po’ sul resto del suono: ha una gamma dinamica media.
mastering-wide = I suoi picchi spiccano molto sul resto del suono: ha una gamma dinamica alta. È comune quando il volume non è stato spinto.
mastering-clipped = { $count ->
    [one] La cima dell’onda è troncata in un punto, a { $at }. Può sentirsi come asprezza, o essere voluto.
   *[other] Le cime dell’onda sono troncate in { $count } punti, il primo a { $at }. Può sentirsi come asprezza, o essere voluto.
}
mastering-over-limit = Tra i suoi campioni l’onda supera il limite di { $db } dB, a { $at }. Alcuni apparecchi lì distorcono.
mastering-samples-over-limit = L’onda supera il limite di { $db } dB, a { $at }. Alcuni apparecchi lì distorcono.
mastering-mono = I due canali sono identici: è mono, salvato come stereo.
mastering-silent-left = Il canale sinistro è in silenzio dall’inizio alla fine.
mastering-silent-right = Il canale destro è in silenzio dall’inizio alla fine.
mastering-quieter-left = Il canale sinistro è in media { $db } dB più debole del destro.
mastering-quieter-right = Il canale destro è in media { $db } dB più debole del sinistro.
mastering-opposite = I canali si annullano in parte: può suonare vuoto in stereo, e perdere molto in mono.
mastering-offset = L’onda è decentrata del { $percent } % della scala. Non si sente, ma lascia meno spazio ai picchi.
album-mastering = La gamma dinamica dell’insieme è DR { $dr }. Le sue tracce vanno da { $low } a { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Corrisponde a quanto registrato
album-matches-note = L’audio non è cambiato da quell’estrazione. Questo non dice se l’estrazione era buona, né come è stato fatto il disco.
album-matches-line = { $count ->
    [one] { $paper }: l’audio della sua unica traccia è esattamente quello che registra.
   *[other] { $paper }: l’audio delle sue { $count } tracce è esattamente quello che registra.
}
album-matches-in-part = Corrisponde in parte
album-matches-part-line = { $paper }: l’audio di { $count } delle sue { $total } tracce è esattamente quello che registra.
album-others = Registra anche che altre { $count } estrazioni erano uguali.
album-files-match-line = { $count ->
    [one] { $paper }: l’unico file che nomina è esattamente quello che registra.
   *[other] { $paper }: i { $count } file che nomina sono esattamente quelli che registra.
}
album-differs = Diverso da quanto registrato
album-differs-note = Lo spiegano anche un file danneggiato, un cambio di volume, un silenzio tagliato, un’altra stampa del disco o un registro portato da un’altra copia.
album-differs-line = { $paper }: l’audio non è quello che registra in: { $tracks }.
album-differs-rest = { $count ->
    [one] In un’altra traccia lo è.
   *[other] In altre { $count } lo è.
}
album-other-audio-line = { $paper } parla di un altro audio: nessuna traccia qui è quello che registra.
album-not-found-line = { $paper }: nessuna delle tracce che si sono potute confrontare è una di quelle che registra. Non ce ne sono tante quante dice, o alcune non si sono potute leggere, quindi non dimostra niente.
album-disc-differs-line = { $paper }: ha una sola somma per tutto il disco, e non è quella di questi file insieme. Bastano delle pause salvate in un altro modo, quindi non dimostra niente.
album-files-differ = File cambiati da allora
album-files-differ-note = Basta modificare i tag di un file per cambiarlo. Questo non significa che sia cambiato il suo suono.
album-files-differ-line = { $paper }: questi file non sono esattamente quelli che registra: { $tracks }.
album-nothing = Niente da confrontare
album-nothing-line = { $paper }: qui non c’è niente da confrontare. I registri di estrazione parlano solo di audio in qualità CD.
album-nothing-files-line = { $paper }: nessuno dei file qui si è potuto confrontare.
album-paper-too-large = { $paper } non è stato letto: è troppo grande.
album-paper-unreadable = Non è stato possibile leggere { $paper }.
album-missing = { $count ->
    [one] { $paper } parla anche di una traccia che non è qui: { $tracks }.
   *[other] { $paper } parla anche di { $count } tracce che non sono qui: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } nomina anche un file che non è qui.
   *[other] { $paper } nomina anche { $count } file che non sono qui.
}
album-ends-unknown = AccurateRip lascia fuori i primi e gli ultimi istanti di un disco (un quindicesimo di secondo), e { $paper } non li conferma in: { $tracks }.
album-extra = { $paper } non dice niente di: { $tracks }.
album-not-compared = Non si sono potute confrontare con { $paper }: { $tracks }.
album-cut = Da ascoltare
album-cut-at-end = Il suono si ferma di colpo alla fine di: { $tracks }. Potrebbero essere incomplete, o fatte per finire così.
album-not-alike = Non tutte uguali
album-odd-format = Non nel formato delle altre: { $tracks }.
album-odd-rate = Non alla frequenza di campionamento delle altre: { $tracks }.
album-odd-bits = Non con i bit delle altre: { $tracks }.
album-odd-lossy = Il controllo dell’origine con perdita non ha dato il risultato delle altre in: { $tracks }.

## Command line

cli-about = Esamina file audio e spiega che cosa mostra il loro suono. I file vengono solo letti, e niente esce da questo computer.
cli-paths = File, o cartelle con tutto il loro contenuto
cli-why = Spiega ogni risultato per intero
cli-lang = Lingua dei risultati: { $languages }
cli-jobs = File analizzati contemporaneamente
cli-help = Mostra questo aiuto
cli-version = Mostra la versione
cli-exit-codes = Codice di uscita: 0 se non è stato trovato niente o un file non si è potuto valutare, 1 se un file è sospetto o danneggiato, o se il suo audio non è quello che riporta un registro di estrazione, 2 se un file non si è potuto analizzare.
cli-no-audio = Qui non ci sono file audio.
cli-unknown-language = Non c’è la lingua { $tag }. Sono queste: { $languages }
cli-folder = Cartella { $name }
cli-not-analysed = Non analizzato

## The window

app-add-files = Aggiungi file
app-add-folder = Aggiungi cartella
app-cancel = Annulla
app-clear = Svuota l’elenco
app-again = Analizza di nuovo
app-remove = Togli dall’elenco
app-remove-help = Il file non viene toccato.
app-progress = { $done } di { $all }
app-listing = Lettura delle cartelle…
app-empty-title = Trascina qui un album o dei file
app-empty-text = Vengono esaminati su questo computer, e mai modificati.
app-drop = Rilascia per aggiungere
app-choose = Scegli una traccia per vederne il risultato.
app-show = Mostra
app-show-help = Mostralo sullo spettrogramma
app-waiting = In attesa
app-waiting-text = Questo file aspetta di essere analizzato, o lo si sta analizzando ora.
app-cancelled = Annullato
app-cancelled-text = La sua analisi è stata annullata. Aggiungilo di nuovo per analizzarlo.
app-audio-files = File audio
app-integrity = Integrità: { $result }
app-integrity-kept = Integrità: { $result }, all’ultima lettura

app-channels = Canali
app-channel-mean = Tutti i canali
app-channel = Canale { $n }
app-zoom-in = Ingrandisci il tempo
app-zoom-out = Riduci il tempo
app-zoom-in-hz = Ingrandisci la frequenza
app-zoom-out-hz = Riduci la frequenza
app-zoom-reset = Mostra tutto
app-spectrogram = Spettrogramma
app-spectrogram-help = Il tempo da sinistra a destra, la frequenza dal basso in alto; più è chiaro, più è forte. La rotella ingrandisce il tempo, Ctrl e la rotella ingrandiscono la frequenza, e trascinare sposta. Con la tastiera: + e − per il tempo, Pag su e Pag giù per la frequenza, le frecce per spostarsi e 0 per vedere tutto.
app-spectrogram-working = Calcolo dello spettrogramma…
app-spectrogram-closer-failed = Lo spettrogramma non si può mostrare più da vicino: { $error }
app-spectrogram-crashed = c’è stato un errore nell’applicazione.
app-spectrogram-failed = Lo spettrogramma non si può mostrare: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Loudness
app-loudness-picture = Loudness lungo la traccia, tra { $low } e { $high } LUFS
app-spectrum = Spettro medio
app-spectrum-picture = Spettro medio, con più suono intorno a { $hz }
app-picture-nothing = Non c’è niente da disegnare: la traccia è in silenzio o troppo corta, o il suo formato non si può misurare.
app-whole-track = Tutta la traccia

app-close = Chiudi
app-settings = Impostazioni
app-language = Lingua
app-language-system = Quella del sistema
app-threads = File analizzati contemporaneamente
app-threads-automatic = Automatico
app-threads-help = Meno file contemporaneamente lasciano il computer più libero per altre cose. Il cambiamento vale per i file che aggiungi dopo.
app-range-low = Spettrogramma, livello più scuro
app-range-high = Spettrogramma, livello più chiaro
app-find = Cerca per nome
app-show-what = Che cosa mostrare
app-show-all = Tutto ({ $n })
app-show-attention = Da controllare ({ $n })
app-show-listen = Da ascoltare ({ $n })
app-show-not-assessed = Non valutato ({ $n })
app-nothing-found = Nessuna traccia corrisponde.
app-keep-list = Conserva l’elenco per la prossima volta
app-keep-list-help = L’elenco viene conservato su questo computer, con i percorsi di quello che hai aggiunto. Le sue cartelle vengono rilette ogni volta.
app-stored = Risultati conservati
app-stored-help = I risultati vengono conservati su questo computer, così un file che non è cambiato non viene analizzato di nuovo. Non contengono nomi.
app-stored-none = Non ce ne sono
app-stored-forget = Dimenticali ({ $mb } MB)
app-settings-unsaved = Le impostazioni non si possono salvare, e dureranno finché non chiudi l’applicazione: { $error }
app-settings-unreadable = Non è stato possibile leggere le impostazioni salvate, quindi si usano quelle abituali.
app-about = Informazioni
app-version = Versione { $version }
app-licence = Licenza:
app-disclaimer-evidence = Un risultato è un indizio, non una prova. L’applicazione descrive l’aspetto di un segnale; non può sapere chi ha fatto un file, né perché. Non basarti solo su un risultato per accusare una persona o un venditore, chiedere un rimborso o buttare un file.
app-disclaimer = Sviluppato con un aiuto importante di strumenti di IA. Può contenere errori ed è senza alcuna garanzia: lo usi a tuo rischio.
app-notices = Include questi componenti e librerie Rust open source, ognuno con la propria licenza:
app-notices-open = Licenze delle librerie

heading-figures = Tutte le cifre

figure-length = Durata
figure-checksum = Somma di controllo
figure-cutoff = Frequenza di taglio
figure-framing = Allineamento del codec
figure-holes = Buchi nelle alte frequenze
figure-wall = Sovracampionamento
figure-bits = Bit effettivi
figure-framing-parts = Parti esaminate per l’allineamento del codec
figure-cutoff-parts = Parti esaminate per il taglio
figure-dr = Gamma dinamica (DR)
figure-loudness = Loudness
figure-loudest = I 3 secondi più forti
figure-loudness-range = Intervallo di loudness (LRA)
figure-true-peak = True peak
figure-sample-peak = Picco dei campioni
figure-plr = Dal loudness al picco (PLR)
figure-clipping = Picchi tagliati
figure-correlation = Somiglianza dei canali (da −1 a 1)
figure-balance = Canale sinistro rispetto al destro
figure-offset = Onda decentrata
figure-quietest = Momento più debole
figure-thresholds = Versione della calibrazione
figure-none = non trovato
figure-not-examined = non esaminato

value-checksum-match = corrisponde
value-checksum-mismatch = non corrisponde
value-checksum-missing = non si è potuta confrontare
value-cutoff = { $khz } kHz, scende di { $db } dB
value-framing = { $codec }, punteggio { $score }
value-from = da { $khz } kHz
value-at = { $value }, a { $at }
value-clipping = { $count ->
    [one] 1 punto, di { $longest } campioni
   *[other] { $count } punti, fino a { $longest } campioni
}
value-of = { $parts } di { $of }

format-bits = { $count } bit
format-pcm = PCM
format-float = virgola mobile

## Terms explained. The words are separated by bars.

term-lossy = con perdita
term-lossy-help = I formati con perdita, come MP3 e AAC, buttano via una parte del suono per occupare meno. Non torna quando il file viene convertito in un formato senza perdita.
term-dsd = DSD
term-dsd-help = Il modo in cui i dischi SACD conservano il suono: campioni di un solo bit, milioni di volte al secondo. Viene esaminato dopo averlo convertito in campioni normali.
term-upsampling = sovracampionamento|portato a
term-upsampling-help = Portare l’audio a una frequenza di campionamento più alta di quella con cui è stato fatto. Il file cresce, e non si guadagna alcun dettaglio.
term-traces = tracce di codifica|tracce simili|tracce di codec
term-traces-help = I codec arrotondano il suono in un modo tutto loro. Quell’arrotondamento si può ancora misurare dopo aver convertito il file in un altro formato.
term-alignment = stesso allineamento
term-alignment-help = I codec tagliano il suono in blocchi uguali. Le loro tracce si vedono solo se il file viene letto da dove cominciano quei blocchi, quindi trovarle sempre nello stesso punto difficilmente è un caso.
term-cutoff = si interrompe di netto|taglio
term-cutoff-help = La frequenza sopra la quale non c’è suono. I formati con perdita spesso tagliano i suoni più acuti, i più difficili da sentire. Anche alcune registrazioni vengono filtrate così.
term-khz = kHz
term-khz-help = Migliaia di vibrazioni al secondo. Più sono, più il suono è acuto. I giovani sentono fino a circa 20 kHz, e gli adulti meno.
term-checksum = somma di controllo
term-checksum-help = Un numero calcolato dall’audio quando il file è stato fatto. Se l’audio cambia, non corrisponde più.
term-bits = bit
term-bits-help = Con quanta finezza viene salvato ogni campione. Un CD ne usa 16. Averne di più abbassa solo un rumore già debolissimo.
term-master = master|mastering
term-master-help = La versione finale di una registrazione, da cui si fanno le copie.
term-dynamics = gamma dinamica
term-dynamics-help = Quanto i picchi superano i passaggi più forti. Se è bassa il suono è denso e uniforme; se è alta lascia più spazio alla batteria e agli attacchi. Nessuna delle due è migliore in sé.
term-dr = DR
term-dr-help = La gamma dinamica in decibel, come viene pubblicata per molti album. Si può confrontare tra edizioni dello stesso album. Un vinile o una copia filtrata possono dare una cifra più alta dallo stesso master.
term-lufs = LUFS
term-lufs-help = L’unità del loudness, l’intensità come viene percepita. Più vicino a zero è più forte. I servizi di streaming di solito riproducono intorno a −14.
term-lra = LRA
term-lra-help = Intervallo di loudness: quanto cambia il loudness lungo la traccia, tra i passaggi deboli e quelli forti.
term-dbtp = dBTP
term-dbtp-help = Il punto più alto dell’onda una volta trasformata in suono, anche tra i campioni. Sopra 0, alcuni apparecchi distorcono.
term-mono = mono
term-mono-help = Lo stesso suono nei due altoparlanti. Molte vecchie registrazioni sono così.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Indizi, non prove

# Saving a result.
app-save = Salva
app-save-track = Rapporto di questa traccia
app-save-album = Rapporto del suo album
app-save-picture = Immagine
app-saving = Salvataggio…
app-saved = Salvato in { $place }
app-not-saved = Non è stato possibile salvare: { $error }

## Confrontare a orecchio

app-listen = Confronta a orecchio
app-listen-help = Ascolta un passaggio di questa traccia accanto a un’altra versione. Tra le due cambia solo il suono.
app-listen-start = Passaggio da
app-listen-with = Confronta con
app-listen-mp3 = Il suo MP3 a { $kbps } kbps
app-listen-prepare = Prepara
app-listen-preparing = Preparazione…
app-listen-free = Ascoltale tutte le volte che vuoi: A è questa traccia e B è { $other }.
app-listen-mp3-name = il suo MP3 a { $kbps } kbps
app-listen-stop = Ferma
app-listen-volume = Volume
app-listen-converted = Entrambe si ascoltano a { $khz } kHz. Ciò che ha un’altra frequenza viene convertito.
app-listen-levelled = Quella con più volume viene abbassata al livello dell’altra.
app-listen-start-test = Inizia il test alla cieca
app-listen-change = Scegli altro
app-listen-test-help = In ogni turno, X è A o B a caso. Di’ quale delle due. Alla fine saprai com’è andata.
app-listen-round = Turno { $n } di { $rounds }
app-listen-x-is-a = X è A
app-listen-x-is-b = X è B
app-listen-leave = Lascia il test
app-listen-score = { $right ->
    [one] Hai indovinato una volta su { $rounds }.
   *[other] Hai indovinato { $right } volte su { $rounds }.
}
app-listen-chance = Chi risponde a caso fa altrettanto bene o meglio nel { $percent } % dei casi.
app-listen-told = Le distingui in questo passaggio, con questo impianto.
app-listen-maybe = Probabilmente le distingui. Un altro test lo renderebbe più sicuro.
app-listen-not = Questo non mostra che le distingui. Non dimostra nemmeno che non ci sia nulla da sentire.
app-listen-again = Un altro test
app-listen-lost = Il dispositivo audio non risponde più.
listen-error-channels = Si possono confrontare solo tracce con uno o due canali.
listen-error-short = Il passaggio dura meno di un secondo.
listen-error-silence = Il passaggio è in silenzio. Scegline un altro.
listen-error-rate = Solo le tracce a 32, 44,1 o 48 kHz si possono confrontare con il loro MP3. Confrontala con un’altra traccia.
listen-error-strange = Uno dei file dichiara una frequenza di campionamento, o contiene un livello, che nessun suono ha.
listen-error-crashed = Non è stato possibile preparare i due suoni per un errore dell’applicazione.
listen-error-different = Non sembrano la stessa registrazione, o iniziano a più di due secondi di distanza.
listen-error-encoder = Non è stato possibile creare l’MP3: { $error }
listen-error-no-device = Non c’è nessun dispositivo audio.
listen-error-device = Il dispositivo audio non funziona: { $error }
