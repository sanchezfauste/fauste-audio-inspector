# Che cosa significa ogni risultato

| Risultato | Che cosa significa |
|---|---|
| **Nessun indizio** | Le verifiche non hanno trovato nulla di insolito. Non è un certificato: vedi [sotto](#what-it-cannot-tell). |
| **Sospetto** | Qualcosa di insolito, che ha anche spiegazioni innocenti. |
| **Origine con perdita quasi certa** | Molto probabilmente l'audio è passato per un MP3, un AAC o un Ogg Vorbis. Due tipi di indizi concordano. |
| **Danneggiato** | Manca una parte dell'audio, o non è quella che è stata codificata. |
| **Non valutato** | Non si è potuto verificare. Viene data la ragione. |

Non dice mai quanto è probabile che un file non sia autentico. Dipende da quanto
sono comuni file del genere nella tua collezione, e nessun programma può
saperlo. Mostra ciò che ha misurato, e come lo stesso risultato si è comportato
con registrazioni di origine nota.

## Integrità {#integrity}

L'**integrità** dice se il file è intero: **Integro**, **Danneggiato** o **Non
verificabile**. Solo FLAC, WavPack e Monkey's Audio contengono ciò che serve per
dirli integri. Essere integro non dice nulla sull'origine dell'audio.

![Una traccia danneggiata: che cosa manca, e dove](../../images/guide/damaged.png)

## Che cosa esamina {#what-it-looks-at}

- **Taglio.** I formati con perdita di solito buttano via i suoni più acuti. Se
  finiscono di colpo, sempre alla stessa frequenza, viene annotato. Alcune
  registrazioni sono filtrate così apposta, quindi da solo è soltanto sospetto.
- **Allineamento del codec.** I formati con perdita tagliano il suono in blocchi
  brevi e arrotondano ognuno. Questo lascia tracce, anche in un FLAC ricavato da
  essi.
- **Alte frequenze che si spengono e si accendono**, blocco per blocco.
- **Sovracampionamento.** Un file a 96 kHz il cui suono finisce dove finisce
  quello di un CD può essere stato aumentato. Per ora non è mai più che
  sospetto.
- **DSD ricavato da un CD.** Un file DSD (da un SACD) il cui suono finisce dove
  finisce quello di un CD è stato probabilmente ricavato da audio come quello di
  un CD. Molte case discografiche l'hanno fatto, quindi è soltanto sospetto.
  Ogni DSD ha un rumore proprio sopra ciò che si sente.
- **Bit effettivi.** Un file a 24 bit i cui ultimi 8 bit sono sempre zero ne
  contiene 16.

## Che cosa non può dire {#what-it-cannot-tell}

![Una traccia senza indizi](../../images/guide/no-indications.png)

**Nessun indizio** significa che non è stato trovato nulla, non che non ci fosse
nulla da trovare.

- **I file con perdita di alta qualità, o la cui frequenza di campionamento è
  stata cambiata dopo**, possono passare inosservati. Anche quelli Opus, salvo
  che per il taglio.
- **Il sovracampionamento da 44,1 a 48 kHz, o fatto con un filtro dolce.** Nei
  test non ne è stato rilevato nessuno.
- **Chi è stato.** Una casa discografica può pubblicare un'edizione autentica
  ricavata da un master con perdita. Per questo non dice mai che un file è
  falso.

È stato provato con registrazioni di un solo artista: vedi la
[calibrazione](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## Che cosa fare con un file sospetto {#what-to-do-with-a-suspicious-file}

- Confrontalo con un'altra edizione, o con una copia del disco.
- Se l'hai comprato, chiedi al negozio da dove viene il suo master.
- Se sono sospetti solo la frequenza di campionamento o i bit, il file non è
  peggiore di uno con la frequenza più bassa o con meno bit: occupa solo più
  spazio.
- Se è danneggiato, scaricalo o copialo di nuovo, e tieni il vecchio finché non
  hai verificato il nuovo.

Un risultato è un indizio, non una prova. Non basarti solo su di esso per
accusare una persona o un venditore, né per eliminare un file.
