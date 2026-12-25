# Fauste Audio Inspector, Català.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Danyat
headline-lossy = Origen amb pèrdua gairebé segur
headline-upsampled = Sobremostreig gairebé segur
headline-suspicious = Sospitós
headline-not-assessed = No avaluat
headline-no-indications = Sense indicis

integrity-intact = Íntegre
integrity-damaged = Danyat
integrity-cannot-be-verified = No es pot verificar

## What was found, in a sentence

summary-damaged = El fitxer està danyat: falta part de l'àudio o no és el que es va codificar.
summary-lossy-almost-certain = És molt probable que aquest àudio es fes a partir d'un fitxer amb pèrdua ({ $codec }).
summary-lossy-suspicious = Alguna cosa en aquest àudio és típica dels fitxers amb pèrdua, però també té explicacions innocents.
summary-lossy-clean = La comprovació de l'origen amb pèrdua no ha trobat res estrany.
summary-lossy-format = Aquest fitxer és en un format amb pèrdua, així que no cal buscar-li un origen amb pèrdua.
summary-upsampled-almost-certain = És molt probable que aquest àudio es fes a { $source } kHz i després s'apugés a { $rate } kHz.
summary-upsampled-suspicious = Pot ser que aquest àudio es fes a { $source } kHz i després s'apugés a { $rate } kHz.
summary-dsd-from-pcm = Pot ser que aquest àudio es fes a { $source } kHz i després es convertís a DSD.
summary-padded = Només { $used } dels seus { $stated } bits porten informació.
summary-no-indications = Les comprovacions no han trobat res estrany. Això no demostra d'on ve l'àudio.
summary-not-assessed-lossy = No s'ha pogut comprovar si té un origen amb pèrdua: { $reason }
summary-not-assessed-upsampled = No s'ha pogut comprovar el sobremostreig: { $reason }

reason-unknown-format = no se sap si aquest format és sense pèrdua.
reason-too-short = la pista és massa curta.
reason-too-quiet = la pista està en silenci o gairebé.
reason-no-high-sound = té massa poc so en les freqüències altes que s'examinen.
reason-repeating = el seu so es repeteix amb tanta exactitud que l'atzar semblaria un indici.
reason-too-damaged = hi ha massa poc àudio seguit sense danys.
reason-rate-not-covered = la comprovació no cobreix aquesta freqüència de mostreig.
reason-rate-too-low = no és habitual apujar res de més baix a aquesta freqüència de mostreig.

## Evidence

evidence-cutoff = El so s'acaba en sec a { $khz } kHz.
evidence-framing = Hi ha rastres com els de la codificació { $codec }, tots amb la mateixa alineació.
evidence-framing-certain = Hi ha rastres de codificació { $codec }, tots amb la mateixa alineació.
evidence-holes = Les freqüències altes, a partir de { $khz } kHz, s'apaguen i s'encenen per blocs.
evidence-wall-empty = El so s'atura on acaba el d'una gravació a { $source } kHz, i per sobre no hi ha res.
evidence-wall = El so s'atura on acaba el d'una gravació a { $source } kHz, tot i que per sobre queda alguna cosa.
evidence-dsd-wall = El so s'atura on acaba el d'una gravació a { $source } kHz. Per sobre hi ha, com a molt, el soroll propi del DSD.
evidence-padded = { $unused ->
    [one] El bit més baix de cada mostra és zero.
   *[other] Els { $unused } bits més baixos de cada mostra són zero.
}
evidence-gap = Falta àudio entre { $from } i { $to }.
evidence-gap-short = Falten { $ms } ms d'àudio a { $at }.
evidence-corrupt = Hi ha dades danyades a { $at }.
evidence-truncated = El fitxer s'acaba abans d'hora: hi ha { $decoded } de { $expected }.
evidence-truncated-short = El fitxer s'acaba abans d'hora: falten els últims { $ms } ms.
evidence-incomplete = El fitxer hauria de durar { $expected }, però només se n'han pogut llegir { $decoded }.
evidence-incomplete-short = No s'han pogut llegir els últims { $ms } ms del fitxer.
evidence-non-finite = { $count ->
    [one] Una mostra no és un nombre vàlid, a { $at }.
   *[other] { $count } mostres no són nombres vàlids, la primera a { $at }.
}
evidence-checksum = L'àudio no és el que es va codificar: la suma de verificació no coincideix.
evidence-more-faults = { $count ->
    [one] Hi ha un error més.
   *[other] Hi ha { $count } errors més.
}

share-throughout = Trobat en { $parts } de les { $of } parts analitzades ({ $percent } %), al llarg de tota la pista.
share-between = Trobat en { $parts } de les { $of } parts analitzades ({ $percent } %), entre { $from } i { $to }.

## What else could explain it

alternative-cutoff = La gravació es va filtrar en masteritzar-la, o ve d'una font antiga o de ràdio.
alternative-framing = La mateixa discogràfica la va publicar a partir d'un màster amb pèrdua, o va fer servir una mostra amb pèrdua a la mescla.
alternative-holes = Es va fer servir una porta de soroll o una reducció de soroll forta, o la música és sintètica i molt espaiada.
alternative-wall = Es va gravar o masteritzar a la freqüència més baixa, o no té so en freqüències tan altes.
alternative-dsd-wall = La mateixa discogràfica va fer així molts SACD, a partir del seu màster digital. No és un defecte: el disc conté el que tenia el màster.
alternative-padded-16 = Es va lliurar un màster de 16 bits en un fitxer més gran. El so és el mateix.
alternative-padded = Es va gravar o processar amb { $used } bits i es va desar en { $stated }. El so és el mateix.
alternative-damaged = La descàrrega o la còpia es va interrompre, o el disc té errors.

## What you can do

advice-compare = Compara'l amb una altra edició o amb una extracció del disc.
advice-ask = Si el vas comprar, pregunta a la botiga d'on ve el seu màster.
advice-original-rate = Si és així, no cal substituir-lo: conté el mateix que un fitxer a la freqüència més baixa, ocupant més espai.
advice-again = Torna a descarregar o a copiar el fitxer, i conserva aquest fins que hagis comprovat el nou.
advice-nothing = No cal fer res.
advice-other-check = El seu origen encara es pot comprovar d'altres maneres, com ara comparant-lo amb una altra edició.

## What the result cannot rule out

limit-high-bitrate-lossy = Els fitxers amb pèrdua d'alta qualitat poden deixar massa pocs rastres per notar-los.
limit-resampled-lossy = Un canvi de freqüència de mostreig esborra la majoria dels rastres d'un fitxer amb pèrdua.
limit-not-covered-codecs = No hi ha cap comprovació específica per a alguns còdecs, com ara Opus.
limit-framing-not-covered = Per sobre de 48 kHz no es busquen rastres de còdecs, només un tall.
limit-hidden-padding = Un canvi de volum o un soroll afegit poden amagar que un fitxer tenia menys bits.
limit-gentle-upsampling = No es nota el sobremostreig amb un filtre suau, ni el d'una font sense freqüències altes.
limit-dsd-noise = Tot DSD té soroll per sobre del que se sent: des d'uns 25 kHz en DSD64, i més amunt en els altres. No és un defecte, però pot amagar què més hi ha.
limit-dsd-source = No es nota el DSD fet a partir d'una gravació digital de freqüència de mostreig alta, o amb un filtre suau.
limit-coverage = S'han pogut examinar { $parts } de les { $of } parts de la pista.
limit-intact = Íntegre només vol dir que el fitxer conté el que s'hi va codificar, vingués d'on vingués.
limit-cannot-be-verified = El fitxer no porta cap suma de verificació del seu àudio, així que no es pot descartar un petit canvi. La majoria dels formats no en tenen.

## How reliable the result is

calibration-lossy = { $count ->
    [0] En proves amb { $tracks } pistes genuïnes de { $albums } àlbums, cap va donar aquest resultat.
   *[other] En proves amb { $tracks } pistes genuïnes de { $albums } àlbums, { $count } van donar aquest resultat.
}
calibration-one-artist = Totes eren d'un sol artista. No s'ha provat altra música, i podria comportar-se d'una altra manera.
calibration-filtered = Però en aplicar un filtre abrupte a 20 kHz a aquestes mateixes pistes, totes el van donar.
calibration-other-format = No s'han provat gravacions genuïnes com aquesta: totes eren a 44,1 kHz i 16 bits.
calibration-upsampled = La comprovació del sobremostreig no s'ha provat amb gravacions genuïnes d'alta resolució.

## Files that could not be analysed

error-io = No s'ha pogut llegir el fitxer: { $error }
error-unsupported = El format no és compatible.
error-stereo-flac-32 = El FLAC estèreo de 32 bits encara no és compatible.
error-hybrid-wavpack = El WavPack amb pèrdua, o amb fitxer de correcció, no és compatible.
error-multichannel-wavpack = El WavPack de més de dos canals no és compatible.
error-dsd-wavpack = El DSD dins de WavPack no és compatible.
error-float-monkeys-audio = Monkey's Audio amb mostres en coma flotant no és compatible.
error-compressed-dsd = El DSD comprimit amb DST no és compatible.
error-multichannel-opus = L'Opus de més de dos canals no és compatible.
error-no-audio = El fitxer no té àudio.
error-malformed = El fitxer està mal format: { $error }
error-crashed = No s'ha pogut analitzar el fitxer per un error de l'aplicació.
error-changed = El fitxer ha canviat des que es va analitzar. Analitza'l de nou.
error-no-window =
    No s'ha pogut obrir la finestra: { $error }
    Necessita un controlador gràfic amb OpenGL 2 o posterior, que falta en algunes màquines virtuals i escriptoris remots. L'ordre fauste-inspect funciona sense ell.

## Headings of the explanation

heading-why = Per què?
heading-alternatives = Què més ho podria explicar?
heading-advice = Què puc fer?
heading-limits = Què no pot descartar això
heading-calibration = Fins a quin punt és fiable?

## Worth a listen: what may be damage in the sound itself

heading-listen = Val la pena escoltar-ho
heading-album = El seu àlbum
summary-worth-a-listen = No s'ha trobat res estrany sobre l'origen de l'àudio, però hi ha alguna cosa que val la pena escoltar.
listen-dropouts = { $count ->
    [one] El so cau al silenci total un instant a { $times }. Pot ser un salt d'una mala còpia o part de la música.
   *[other] El so cau al silenci total un instant { $count } vegades: { $times }. Poden ser salts d'una mala còpia o part de la música.
}
listen-dropouts-habit = El so cau al silenci total un instant { $count } vegades. Tantes solen ser part de la música.
listen-stuck = { $count ->
    [one] L'ona es queda quieta un instant a { $times }. Pot ser un error d'una còpia o part de la música.
   *[other] L'ona es queda quieta un instant { $count } vegades: { $times }. Poden ser errors d'una còpia o part de la música.
}
listen-stuck-habit = L'ona es queda quieta un instant { $count } vegades. Tantes solen ser part de la música.
listen-clicks = { $count ->
    [one] Pot haver-hi un clic a { $times }: una sola mostra és fora de lloc.
   *[other] Pot haver-hi { $count } clics: { $times }. En cadascun, una sola mostra és fora de lloc.
}
listen-clicks-habit = Hi ha { $count } mostres soltes fora de lloc. Tantes solen ser part de la música, o venir d'un disc de vinil.

## How a track was mastered

heading-mastering = Com està masteritzat?
mastering-silent = La pista està en silenci, així que no hi ha res per mesurar.
mastering-too-short = La pista és massa curta, o té massa poc so, per mesurar-ne el rang dinàmic.
mastering-pushed = Els seus pics sobresurten poc de la resta del so: és fort, amb un rang dinàmic baix. És habitual en la música forçada perquè soni forta.
mastering-narrow = Els seus pics sobresurten poc de la resta del so: té un rang dinàmic baix. També són així els sons sostinguts, com els d'un orgue.
mastering-moderate = Els seus pics sobresurten una mica de la resta del so: té un rang dinàmic mitjà.
mastering-wide = Els seus pics sobresurten molt de la resta del so: té un rang dinàmic alt. És habitual quan no s'ha forçat el volum.
mastering-clipped = { $count ->
    [one] El cim de l'ona està retallat en un lloc, a { $at }. Es pot sentir com una aspror, o ser fet expressament.
   *[other] Els cims de l'ona estan retallats en { $count } llocs, el primer a { $at }. Es pot sentir com una aspror, o ser fet expressament.
}
mastering-over-limit = Entre les mostres, l'ona passa del límit en { $db } dB, a { $at }. Alguns equips distorsionen allà.
mastering-samples-over-limit = L'ona passa del límit en { $db } dB, a { $at }. Alguns equips distorsionen allà.
mastering-mono = Els dos canals són idèntics: és mono, desat com a estèreo.
mastering-silent-left = El canal esquerre està en silenci tota l'estona.
mastering-silent-right = El canal dret està en silenci tota l'estona.
mastering-quieter-left = El canal esquerre sona { $db } dB més fluix que el dret de mitjana.
mastering-quieter-right = El canal dret sona { $db } dB més fluix que l'esquerre de mitjana.
mastering-opposite = Els canals s'anul·len en part: pot sonar buit en estèreo i perdre molt en mono.
mastering-offset = L'ona està descentrada un { $percent } % de l'escala. No se sent, però deixa menys marge per als pics.
album-mastering = El rang dinàmic del conjunt és DR { $dr }. Les seves pistes van de { $low } a { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Coincideix amb el que es va registrar
album-matches-note = L'àudio no ha canviat des d'aquella extracció. Això no diu si l'extracció era bona ni com es va fer el disc.
album-matches-line = { $count ->
    [one] { $paper }: l'àudio de la seva única pista és exactament el que registra.
   *[other] { $paper }: l'àudio de les seves { $count } pistes és exactament el que registra.
}
album-matches-in-part = Coincideix en part
album-matches-part-line = { $paper }: l'àudio de { $count } de les seves { $total } pistes és exactament el que registra.
album-others = També registra que altres { $count } extraccions eren iguals.
album-files-match-line = { $count ->
    [one] { $paper }: l'únic fitxer que anomena és exactament el que registra.
   *[other] { $paper }: els { $count } fitxers que anomena són exactament els que registra.
}
album-differs = No coincideix amb el que es va registrar
album-differs-note = També ho expliquen un fitxer danyat, un canvi de volum, un silenci retallat, una altra edició del disc o un registre portat d'una altra còpia.
album-differs-line = { $paper }: l'àudio no és el que registra a: { $tracks }.
album-differs-rest = { $count ->
    [one] En una altra pista sí.
   *[other] En { $count } més sí.
}
album-other-audio-line = { $paper } parla d'un altre àudio: cap pista d'aquí és el que registra.
album-not-found-line = { $paper }: cap de les pistes que s'han pogut comparar és una de les que registra. No n'hi ha tantes com diu, o algunes no s'han pogut llegir, així que no demostra res.
album-disc-differs-line = { $paper }: només té una suma per a tot el disc, i no és la d'aquests fitxers junts. N'hi ha prou amb unes pauses desades d'una altra manera, així que no demostra res.
album-files-differ = Fitxers canviats des de llavors
album-files-differ-note = N'hi ha prou amb editar les etiquetes d'un fitxer per canviar-lo. Això no vol dir que n'hagi canviat el so.
album-files-differ-line = { $paper }: aquests fitxers no són exactament els que registra: { $tracks }.
album-nothing = Res per comparar
album-nothing-line = { $paper }: aquí no hi ha res que s'hi pugui comparar. Els registres d'extracció només parlen d'àudio amb qualitat de CD.
album-nothing-files-line = { $paper }: no s'hi ha pogut comparar cap dels fitxers d'aquí.
album-paper-too-large = No s'ha llegit { $paper }: és massa gran.
album-paper-unreadable = No s'ha pogut llegir { $paper }.
album-missing = { $count ->
    [one] { $paper } també parla d'una pista que no és aquí: { $tracks }.
   *[other] { $paper } també parla de { $count } pistes que no són aquí: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } també anomena un fitxer que no és aquí.
   *[other] { $paper } també anomena { $count } fitxers que no són aquí.
}
album-ends-unknown = AccurateRip deixa fora els primers i els últims moments d'un disc (una quinzena part de segon), i { $paper } no els confirma a: { $tracks }.
album-extra = { $paper } no diu res de: { $tracks }.
album-not-compared = No s'han pogut comparar amb { $paper }: { $tracks }.
album-cut = Val la pena escoltar-ho
album-cut-at-end = El so s'atura de cop al final de: { $tracks }. Poden estar incompletes, o acabar així expressament.
album-not-alike = No són totes iguals
album-odd-format = No tenen el format de la resta: { $tracks }.
album-odd-rate = No tenen la freqüència de mostreig de la resta: { $tracks }.
album-odd-bits = No tenen els bits de la resta: { $tracks }.
album-odd-lossy = La comprovació de l'origen amb pèrdua no ha donat el resultat de la resta a: { $tracks }.

## Command line

cli-about = Examina fitxers d'àudio i explica què mostra el seu so. Els fitxers només es llegeixen, i res no surt d'aquest ordinador.
cli-paths = Fitxers, o carpetes amb tot el que contenen
cli-why = Explica cada resultat sencer
cli-lang = Idioma dels resultats: { $languages }
cli-jobs = Fitxers que s'analitzen alhora
cli-help = Mostra aquesta ajuda
cli-version = Mostra la versió
cli-exit-codes = Codi de sortida: 0 si no s'ha trobat res o un fitxer no s'ha pogut avaluar, 1 si un fitxer és sospitós o està danyat, o el seu àudio no és el que consta en un registre d'extracció, 2 si algun no s'ha pogut analitzar.
cli-no-audio = Aquí no hi ha fitxers d'àudio.
cli-unknown-language = No hi ha l'idioma { $tag }. Són aquests: { $languages }
cli-folder = Carpeta { $name }
cli-not-analysed = No analitzat

## The window

app-add-files = Afegeix fitxers
app-add-folder = Afegeix una carpeta
app-cancel = Cancel·la
app-clear = Buida la llista
app-again = Torna a analitzar
app-remove = Treu de la llista
app-remove-help = El fitxer no es toca.
app-progress = { $done } de { $all }
app-listing = S'estan llegint les carpetes…
app-empty-title = Deixa anar aquí un àlbum o uns fitxers
app-empty-text = S'examinen en aquest ordinador i mai no es modifiquen.
app-drop = Deixa anar per afegir
app-choose = Tria una pista per veure'n el resultat.
app-show = Mostra
app-show-help = Mostra-ho a l'espectrograma
app-waiting = En espera
app-waiting-text = Aquest fitxer espera que l'analitzin, o s'està analitzant ara.
app-cancelled = Cancel·lat
app-cancelled-text = L'anàlisi es va cancel·lar. Afegeix-lo un altre cop per analitzar-lo.
app-audio-files = Fitxers d'àudio
app-integrity = Integritat: { $result }
app-integrity-kept = Integritat: { $result }, l'última vegada que es va llegir

app-channels = Canals
app-channel-mean = Tots els canals
app-channel = Canal { $n }
app-zoom-in = Amplia el temps
app-zoom-out = Redueix el temps
app-zoom-in-hz = Amplia la freqüència
app-zoom-out-hz = Redueix la freqüència
app-zoom-reset = Mostra-ho tot
app-spectrogram = Espectrograma
app-spectrogram-help = El temps d'esquerra a dreta, la freqüència de baix a dalt; com més clar, més fort. La roda amplia el temps, Ctrl i la roda amplien la freqüència, i arrossegar mou. Amb el teclat: + i − per al temps, Re Pàg i Av Pàg per a la freqüència, les fletxes per moure i 0 per veure-ho tot.
app-spectrogram-working = S'està calculant l'espectrograma…
app-spectrogram-closer-failed = L'espectrograma no es pot mostrar més de prop: { $error }
app-spectrogram-crashed = hi ha hagut un error a l'aplicació.
app-spectrogram-failed = L'espectrograma no es pot mostrar: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Sonoritat
app-loudness-picture = Sonoritat al llarg de la pista, entre { $low } i { $high } LUFS
app-spectrum = Espectre mitjà
app-spectrum-picture = Espectre mitjà, amb més so al voltant de { $hz }
app-picture-nothing = No hi ha res per dibuixar: la pista està en silenci o és massa curta, o el seu format no es pot mesurar.
app-whole-track = Tota la pista

app-close = Tanca
app-settings = Configuració
app-language = Idioma
app-language-system = El del sistema
app-threads = Fitxers que s'analitzen alhora
app-threads-automatic = Automàtic
app-threads-help = Menys fitxers alhora deixen l'ordinador més lliure per a altres coses. El canvi val per als fitxers que afegeixis després.
app-range-low = Espectrograma, nivell més fosc
app-range-high = Espectrograma, nivell més clar
app-find = Cerca pel nom
app-show-what = Què es mostra
app-show-all = Tot ({ $n })
app-show-attention = Cal mirar-ho ({ $n })
app-show-listen = Val la pena escoltar-ho ({ $n })
app-show-not-assessed = No avaluat ({ $n })
app-nothing-found = No hi coincideix cap pista.
app-keep-list = Conserva la llista per a la propera vegada
app-keep-list-help = La llista es desa en aquest ordinador, amb les rutes del que has afegit. Les seves carpetes es tornen a llegir cada vegada.
app-stored = Resultats desats
app-stored-help = Els resultats es desen en aquest ordinador perquè un fitxer que no ha canviat no es torni a analitzar. No contenen noms.
app-stored-none = No n'hi ha
app-stored-forget = Oblida'ls ({ $mb } MB)
app-settings-unsaved = La configuració no es pot desar, i durarà fins que tanquis l'aplicació: { $error }
app-settings-unreadable = No s'ha pogut llegir la configuració desada, així que es fa servir l'habitual.
app-about = Quant a
app-version = Versió { $version }
app-licence = Llicència:
app-disclaimer-evidence = Un resultat és un indici, no una prova. L'aplicació descriu com és un senyal; no pot saber qui va fer un fitxer ni per què. No et basis només en un resultat per acusar una persona o un venedor, demanar un reemborsament o llençar un fitxer.
app-disclaimer = Desenvolupat amb una ajuda important d'eines d'IA. Pot contenir errors i no té cap garantia: el fas servir sota la teva responsabilitat.
app-notices = Inclou aquests components i biblioteques de Rust de codi obert, cadascun amb la seva llicència:
app-notices-open = Llicències de les biblioteques

heading-figures = Totes les xifres

figure-length = Durada
figure-checksum = Suma de verificació
figure-cutoff = Freqüència de tall
figure-framing = Alineació del còdec
figure-holes = Forats a les freqüències altes
figure-wall = Sobremostreig
figure-bits = Bits efectius
figure-framing-parts = Parts examinades per a l'alineació del còdec
figure-cutoff-parts = Parts examinades per al tall
figure-dr = Rang dinàmic (DR)
figure-loudness = Sonoritat
figure-loudest = Els 3 segons més forts
figure-loudness-range = Rang de sonoritat (LRA)
figure-true-peak = Pic real
figure-sample-peak = Pic de les mostres
figure-plr = De la sonoritat al pic (PLR)
figure-clipping = Pics retallats
figure-correlation = Semblança dels canals (de −1 a 1)
figure-balance = Canal esquerre respecte del dret
figure-offset = Ona descentrada
figure-quietest = Moment més fluix
figure-thresholds = Versió del calibratge
figure-none = no trobat
figure-not-examined = no examinat

value-checksum-match = coincideix
value-checksum-mismatch = no coincideix
value-checksum-missing = no s'ha pogut comparar
value-cutoff = { $khz } kHz, cau { $db } dB
value-framing = { $codec }, puntuació { $score }
value-from = des de { $khz } kHz
value-at = { $value }, a { $at }
value-clipping = { $count ->
    [one] 1 lloc, de { $longest } mostres
   *[other] { $count } llocs, de fins a { $longest } mostres
}
value-of = { $parts } de { $of }

format-bits = { $count } bits
format-pcm = PCM
format-float = coma flotant

## Terms explained. The words are separated by bars.

term-lossy = amb pèrdua
term-lossy-help = Els formats amb pèrdua, com l'MP3 i l'AAC, llencen part del so per ocupar menys. No torna quan el fitxer es converteix a un format sense pèrdua.
term-dsd = DSD
term-dsd-help = La manera com els discos SACD guarden el so: mostres d'un sol bit, milions de vegades per segon. S'examina després de convertir-lo a mostres normals.
term-upsampling = sobremostreig|s'apugés
term-upsampling-help = Canviar l'àudio a una freqüència de mostreig més alta que la que tenia. El fitxer creix i no es guanya cap detall.
term-traces = rastres
term-traces-help = Els còdecs arrodoneixen el so d'una manera pròpia. Aquest arrodoniment encara es pot mesurar després de convertir el fitxer a un altre format.
term-alignment = mateixa alineació
term-alignment-help = Els còdecs tallen el so en blocs iguals. Els seus rastres només es veuen quan el fitxer es llegeix des d'on comencen aquests blocs, així que trobar-los sempre al mateix lloc difícilment és casualitat.
term-cutoff = s'acaba en sec|tall
term-cutoff-help = La freqüència per sobre de la qual no hi ha so. Els formats amb pèrdua solen tallar els sons més aguts, que són els més difícils de sentir. Algunes gravacions també es filtren així.
term-khz = kHz
term-khz-help = Milers de vibracions per segon. Com més, més agut és el so. La gent jove sent fins a uns 20 kHz, i els adults menys.
term-checksum = suma de verificació
term-checksum-help = Un número calculat a partir de l'àudio quan es va fer el fitxer. Si l'àudio canvia, ja no coincideix.
term-bits = bits
term-bits-help = Amb quina finor es desa cada mostra. Un CD en fa servir 16. Tenir-ne més només abaixa un soroll que ja és molt feble.
term-master = màster|masteritzar
term-master-help = La versió final d'una gravació, a partir de la qual es fan les còpies.
term-dynamics = rang dinàmic
term-dynamics-help = Quant sobresurten els pics dels passatges més forts. Un de baix sona dens i uniforme; un d'alt deixa més espai a la percussió i als atacs. Cap no és millor per si sol.
term-dr = DR
term-dr-help = Rang dinàmic en decibels, com es publica de molts àlbums. Es pot comparar entre edicions del mateix àlbum. Un vinil o una còpia filtrada poden donar una xifra més alta amb el mateix màster.
term-lufs = LUFS
term-lufs-help = La unitat de la sonoritat tal com es percep. Més a prop de zero és més fort. Els serveis de música en línia solen reproduir al voltant de −14.
term-lra = LRA
term-lra-help = Rang de sonoritat: quant canvia la sonoritat al llarg de la pista, entre els passatges fluixos i els forts.
term-dbtp = dBTP
term-dbtp-help = El punt més alt de l'ona un cop convertida en so, també entre mostres. Per sobre de 0, alguns equips distorsionen.
term-mono = mono
term-mono-help = El mateix so als dos altaveus. Moltes gravacions antigues són així.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Indicis, no proves

# Saving a result.
app-save = Desa
app-save-track = Informe d'aquesta pista
app-save-album = Informe del seu àlbum
app-save-picture = Imatge
app-saving = S'està desant…
app-saved = Desat a { $place }
app-not-saved = No s'ha pogut desar: { $error }

## Comparar d'oïda

app-listen = Compara d'oïda
app-listen-help = Escolta un passatge d'aquesta pista al costat d'una altra versió. Entre les dues només canvia el so.
app-listen-start = Passatge des de
app-listen-with = Compara amb
app-listen-mp3 = El seu MP3 a { $kbps } kbps
app-listen-prepare = Prepara
app-listen-preparing = S'està preparant…
app-listen-free = Escolta-les tantes vegades com vulguis: A és aquesta pista i B és { $other }.
app-listen-mp3-name = el seu MP3 a { $kbps } kbps
app-listen-stop = Atura
app-listen-volume = Volum
app-listen-converted = Totes dues se senten a { $khz } kHz. El que té una altra freqüència es converteix.
app-listen-levelled = La que té més volum s'abaixa fins a igualar l'altra.
app-listen-start-test = Comença la prova a cegues
app-listen-change = Tria una altra cosa
app-listen-test-help = A cada ronda, X és A o B a l'atzar. Digues quina de les dues. Al final sabràs com ha anat.
app-listen-round = Ronda { $n } de { $rounds }
app-listen-x-is-a = X és A
app-listen-x-is-b = X és B
app-listen-leave = Deixa la prova
app-listen-score = N'has encertat { $right } de { $rounds }.
app-listen-chance = Qui respon a l'atzar ho fa igual de bé o millor el { $percent } % de les vegades.
app-listen-told = Les distingeixes en aquest passatge i amb aquest equip.
app-listen-maybe = Probablement les distingeixes. Una altra prova ho faria més segur.
app-listen-not = Això no mostra que les distingeixis. Tampoc no demostra que no hi hagi res a sentir.
app-listen-again = Una altra prova
app-listen-lost = El dispositiu de so ha deixat de respondre.
listen-error-channels = Només es poden comparar pistes d'un o dos canals.
listen-error-short = El passatge dura menys d'un segon.
listen-error-silence = El passatge està en silenci. Tria'n un altre.
listen-error-rate = Només les pistes a 32, 44,1 o 48 kHz es poden comparar amb el seu MP3. Compara-la amb una altra pista.
listen-error-strange = Un dels fitxers declara una freqüència de mostreig, o conté un nivell, que cap so no té.
listen-error-crashed = No s'han pogut preparar els dos sons per un error de l'aplicació.
listen-error-different = No semblen el mateix enregistrament, o comencen amb més de dos segons de diferència.
listen-error-encoder = No s'ha pogut fer l'MP3: { $error }
listen-error-no-device = No hi ha cap dispositiu de so.
listen-error-device = El dispositiu de so no funciona: { $error }
