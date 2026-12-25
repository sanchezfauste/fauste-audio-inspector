# Fauste Audio Inspector, Nederlands.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Beschadigd
headline-lossy = Herkomst met verlies vrijwel zeker
headline-upsampled = Upsampling vrijwel zeker
headline-suspicious = Verdacht
headline-not-assessed = Niet beoordeeld
headline-no-indications = Geen aanwijzingen

integrity-intact = Intact
integrity-damaged = Beschadigd
integrity-cannot-be-verified = Niet te controleren

## What was found, in a sentence

summary-damaged = Het bestand is beschadigd: een deel van de audio ontbreekt of is niet wat er gecodeerd werd.
summary-lossy-almost-certain = Deze audio is zeer waarschijnlijk gemaakt van een bestand met verlies ({ $codec }).
summary-lossy-suspicious = Iets in deze audio is typisch voor bestanden met verlies, maar heeft ook onschuldige verklaringen.
summary-lossy-clean = De controle op een herkomst met verlies vond niets ongewoons.
summary-lossy-format = Dit bestand heeft een formaat met verlies, dus er is geen herkomst met verlies te zoeken.
summary-upsampled-almost-certain = Deze audio is zeer waarschijnlijk op { $source } kHz gemaakt en later verhoogd naar { $rate } kHz.
summary-upsampled-suspicious = Deze audio is misschien op { $source } kHz gemaakt en later verhoogd naar { $rate } kHz.
summary-dsd-from-pcm = Deze audio is misschien op { $source } kHz gemaakt en later omgezet naar DSD.
summary-padded = Slechts { $used } van de { $stated } bits bevatten informatie.
summary-no-indications = De controles vonden niets ongewoons. Dat bewijst niet waar de audio vandaan komt.
summary-not-assessed-lossy = Een herkomst met verlies kon niet worden gecontroleerd: { $reason }
summary-not-assessed-upsampled = Upsampling kon niet worden gecontroleerd: { $reason }

reason-unknown-format = het is niet bekend of dit formaat verliesvrij is.
reason-too-short = het nummer is te kort.
reason-too-quiet = het nummer is stil of bijna stil.
reason-no-high-sound = het heeft te weinig geluid in de hoge frequenties die worden onderzocht.
reason-repeating = het geluid herhaalt zich zo precies dat toeval op een aanwijzing zou lijken.
reason-too-damaged = er is te weinig onbeschadigde audio achter elkaar.
reason-rate-not-covered = de controle dekt deze samplefrequentie niet.
reason-rate-too-low = meestal wordt niets lagers naar deze samplefrequentie verhoogd.

## Evidence

evidence-cutoff = Het geluid stopt abrupt bij { $khz } kHz.
evidence-framing = Er zijn sporen als die van { $codec }-codering, allemaal met dezelfde uitlijning.
evidence-framing-certain = Er zijn sporen van { $codec }-codering, allemaal met dezelfde uitlijning.
evidence-holes = Hoge frequenties, vanaf { $khz } kHz, gaan in blokken uit en aan.
evidence-wall-empty = Het geluid stopt waar dat van een opname op { $source } kHz eindigt, en daarboven is niets.
evidence-wall = Het geluid stopt waar dat van een opname op { $source } kHz eindigt, al blijft er daarboven iets over.
evidence-dsd-wall = Het geluid stopt waar dat van een opname op { $source } kHz eindigt. Daarboven is hooguit de ruis van DSD zelf.
evidence-padded = { $unused ->
    [one] De laagste bit van elk sample is nul.
   *[other] De laagste { $unused } bits van elk sample zijn nul.
}
evidence-gap = Er ontbreekt audio tussen { $from } en { $to }.
evidence-gap-short = Er ontbreekt { $ms } ms audio bij { $at }.
evidence-corrupt = Er zijn beschadigde gegevens bij { $at }.
evidence-truncated = Het bestand eindigt te vroeg: { $decoded } van { $expected } is aanwezig.
evidence-truncated-short = Het bestand eindigt te vroeg: de laatste { $ms } ms ontbreken.
evidence-incomplete = Het bestand zou { $expected } moeten duren, maar slechts { $decoded } kon worden gelezen.
evidence-incomplete-short = De laatste { $ms } ms van het bestand konden niet worden gelezen.
evidence-non-finite = { $count ->
    [one] Eén sample is geen geldig getal, bij { $at }.
   *[other] { $count } samples zijn geen geldige getallen, het eerste bij { $at }.
}
evidence-checksum = De audio is niet wat er gecodeerd werd: de controlesom klopt niet.
evidence-more-faults = { $count ->
    [one] Er is nog één fout.
   *[other] Er zijn nog { $count } fouten.
}

share-throughout = Gevonden in { $parts } van de { $of } geanalyseerde delen ({ $percent } %), door het hele nummer heen.
share-between = Gevonden in { $parts } van de { $of } geanalyseerde delen ({ $percent } %), tussen { $from } en { $to }.

## What else could explain it

alternative-cutoff = De opname is bij het masteren gefilterd, of komt van een oude bron of een uitzending.
alternative-framing = Het label zelf bracht het uit van een master met verlies, of gebruikte een fragment met verlies in de mix.
alternative-holes = Er is een noise gate of sterke ruisonderdrukking gebruikt, of de muziek is synthetisch en heel ijl.
alternative-wall = Het is op de lagere frequentie opgenomen of gemasterd, of heeft geen geluid op zulke hoge frequenties.
alternative-dsd-wall = Veel SACD's zijn zo door het label zelf gemaakt, van zijn digitale master. Het is geen gebrek: de schijf bevat wat de master had.
alternative-padded-16 = Een 16-bits master is in een groter bestand geleverd. Het geluid is hetzelfde.
alternative-padded = Het is opgenomen of bewerkt met { $used } bits en opgeslagen in { $stated }. Het geluid is hetzelfde.
alternative-damaged = Het downloaden of kopiëren werd onderbroken, of de schijf heeft fouten.

## What you can do

advice-compare = Vergelijk het met een andere uitgave, of met een rip van de schijf.
advice-ask = Heb je het gekocht, vraag de winkel dan waar hun master vandaan komt.
advice-original-rate = Zo ja, dan hoeft het niet vervangen te worden: het bevat wat een bestand op de lagere frequentie zou bevatten, in meer ruimte.
advice-again = Download of kopieer het bestand opnieuw, en bewaar dit tot het nieuwe gecontroleerd is.
advice-nothing = Er hoeft niets te gebeuren.
advice-other-check = De herkomst kan nog op andere manieren worden gecontroleerd, zoals door te vergelijken met een andere uitgave.

## What the result cannot rule out

limit-high-bitrate-lossy = Bestanden met verlies van hoge kwaliteit kunnen te weinig sporen nalaten om op te vallen.
limit-resampled-lossy = Een andere samplefrequentie wist de meeste sporen van een bestand met verlies.
limit-not-covered-codecs = Voor sommige codecs, zoals Opus, is er geen aparte controle.
limit-framing-not-covered = Boven 48 kHz wordt niet naar sporen van codecs gezocht, alleen naar een afsnijding.
limit-hidden-padding = Een ander volume of toegevoegde ruis kan verbergen dat een bestand minder bits had.
limit-gentle-upsampling = Upsampling met een zacht filter, of van een bron zonder hoge frequenties, valt niet op.
limit-dsd-noise = Elke DSD heeft ruis boven wat je kunt horen: vanaf ongeveer 25 kHz bij DSD64, en hoger bij de andere. Het is geen gebrek, maar het kan verbergen wat er verder is.
limit-dsd-source = DSD die is gemaakt van een digitale opname met een hoge samplefrequentie, of met een zacht filter, valt niet op.
limit-coverage = { $parts } van de { $of } delen van het nummer konden worden onderzocht.
limit-intact = Intact betekent alleen dat het bestand bevat wat erin gecodeerd werd, waar dat ook vandaan kwam.
limit-cannot-be-verified = Het bestand bevat geen controlesom van zijn audio, dus een kleine verandering is niet uit te sluiten. De meeste formaten hebben er geen.

## How reliable the result is

calibration-lossy = { $count ->
    [0] In tests met { $tracks } echte nummers van { $albums } albums gaf geen enkel nummer dit resultaat.
   *[other] In tests met { $tracks } echte nummers van { $albums } albums kwam dit resultaat { $count } keer voor.
}
calibration-one-artist = Ze waren allemaal van één artiest. Andere muziek is niet getest, en zou zich anders kunnen gedragen.
calibration-filtered = Maar toen op diezelfde nummers een steil filter op 20 kHz werd toegepast, gaven ze het allemaal.
calibration-other-format = Echte opnamen zoals deze zijn niet getest: ze waren allemaal op 44,1 kHz en 16 bits.
calibration-upsampled = De controle op upsampling is niet getest met echte opnamen in hoge resolutie.

## Files that could not be analysed

error-io = Het bestand kon niet worden gelezen: { $error }
error-unsupported = Het formaat wordt niet ondersteund.
error-stereo-flac-32 = Stereo-FLAC van 32 bits wordt nog niet ondersteund.
error-hybrid-wavpack = WavPack met verlies, of met een correctiebestand, wordt niet ondersteund.
error-multichannel-wavpack = WavPack met meer dan twee kanalen wordt niet ondersteund.
error-dsd-wavpack = DSD in WavPack wordt niet ondersteund.
error-float-monkeys-audio = Monkey's Audio met samples met drijvende komma wordt niet ondersteund.
error-compressed-dsd = Met DST gecomprimeerde DSD wordt niet ondersteund.
error-multichannel-opus = Opus met meer dan twee kanalen wordt niet ondersteund.
error-no-audio = Het bestand bevat geen audio.
error-malformed = Het bestand is verkeerd opgebouwd: { $error }
error-crashed = Het bestand kon door een fout in de toepassing niet worden geanalyseerd.
error-changed = Het bestand is veranderd sinds het is geanalyseerd. Analyseer het opnieuw.
error-no-window =
    Het venster kon niet worden geopend: { $error }
    Het heeft een grafisch stuurprogramma met OpenGL 2 of nieuwer nodig, dat op sommige virtuele machines en externe bureaubladen ontbreekt. De opdracht fauste-inspect werkt zonder.

## Headings of the explanation

heading-why = Waarom?
heading-alternatives = Wat kan het nog meer verklaren?
heading-advice = Wat kan ik doen?
heading-limits = Wat dit niet kan uitsluiten
heading-calibration = Hoe betrouwbaar is dit?

## Worth a listen: what may be damage in the sound itself

heading-listen = Het beluisteren waard
heading-album = Het album
summary-worth-a-listen = Over de herkomst van de audio is niets ongewoons gevonden, maar er is iets dat het beluisteren waard is.
listen-dropouts = { $count ->
    [one] Het geluid valt bij { $times } een ogenblik helemaal stil. Het kan een sprong van een slechte kopie zijn, of deel van de muziek.
   *[other] Het geluid valt { $count } keer een ogenblik helemaal stil: { $times }. Het kunnen sprongen van een slechte kopie zijn, of deel van de muziek.
}
listen-dropouts-habit = Het geluid valt { $count } keer een ogenblik helemaal stil. Zoveel keer is meestal deel van de muziek.
listen-stuck = { $count ->
    [one] De golf staat bij { $times } een ogenblik stil. Het kan een kopieerfout zijn, of deel van de muziek.
   *[other] De golf staat { $count } keer een ogenblik stil: { $times }. Het kunnen kopieerfouten zijn, of deel van de muziek.
}
listen-stuck-habit = De golf staat { $count } keer een ogenblik stil. Zoveel keer is meestal deel van de muziek.
listen-clicks = { $count ->
    [one] Er is misschien een tik bij { $times }: één enkel sample zit niet op zijn plaats.
   *[other] Er zijn misschien { $count } tikken: { $times }. Bij elke zit één enkel sample niet op zijn plaats.
}
listen-clicks-habit = Er zijn { $count } losse samples die niet op hun plaats zitten. Zoveel zijn meestal deel van de muziek, of komen van een vinylplaat.

## How a track was mastered

heading-mastering = Hoe is het gemasterd?
mastering-silent = Het nummer is stil, dus er is niets te meten.
mastering-too-short = Het nummer is te kort, of heeft te weinig geluid, om het dynamisch bereik te meten.
mastering-pushed = De pieken steken weinig boven de rest van het geluid uit: het is luid, met een laag dynamisch bereik. Dat is gebruikelijk bij muziek die is opgevoerd om luid te klinken.
mastering-narrow = De pieken steken weinig boven de rest van het geluid uit: het heeft een laag dynamisch bereik. Zo zijn ook aangehouden klanken, zoals die van een orgel.
mastering-moderate = De pieken steken enigszins boven de rest van het geluid uit: het heeft een gemiddeld dynamisch bereik.
mastering-wide = De pieken steken ver boven de rest van het geluid uit: het heeft een hoog dynamisch bereik. Dat is gebruikelijk als het volume niet is opgevoerd.
mastering-clipped = { $count ->
    [one] De top van de golf is op één plaats plat afgesneden, bij { $at }. Dat kan hard klinken, of opzet zijn.
   *[other] De toppen van de golf zijn op { $count } plaatsen plat afgesneden, de eerste bij { $at }. Dat kan hard klinken, of opzet zijn.
}
mastering-over-limit = Tussen de samples gaat de golf { $db } dB over de grens, bij { $at }. Sommige apparatuur vervormt daar.
mastering-samples-over-limit = De golf gaat { $db } dB over de grens, bij { $at }. Sommige apparatuur vervormt daar.
mastering-mono = Beide kanalen zijn gelijk: het is mono, opgeslagen als stereo.
mastering-silent-left = Het linkerkanaal is de hele tijd stil.
mastering-silent-right = Het rechterkanaal is de hele tijd stil.
mastering-quieter-left = Het linkerkanaal is gemiddeld { $db } dB zachter dan het rechterkanaal.
mastering-quieter-right = Het rechterkanaal is gemiddeld { $db } dB zachter dan het linkerkanaal.
mastering-opposite = De kanalen heffen elkaar deels op: het kan hol klinken in stereo, en veel verliezen in mono.
mastering-offset = De golf ligt { $percent } % van de schaal uit het midden. Je hoort het niet, maar het laat minder ruimte voor de pieken.
album-mastering = Het dynamisch bereik van het geheel is DR { $dr }. De nummers lopen van { $low } tot { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Komt overeen met wat is vastgelegd
album-matches-note = De audio is sinds die rip niet veranderd. Dat zegt niet hoe goed de rip was, of hoe de schijf is gemaakt.
album-matches-line = { $count ->
    [one] { $paper }: de audio van het enige nummer is precies wat erin staat.
   *[other] { $paper }: de audio van de { $count } nummers is precies wat erin staat.
}
album-matches-in-part = Komt deels overeen
album-matches-part-line = { $paper }: de audio van { $count } van de { $total } nummers is precies wat erin staat.
album-others = Er staat ook in dat { $count } andere rips hetzelfde waren.
album-files-match-line = { $count ->
    [one] { $paper }: het ene genoemde bestand is precies het vastgelegde.
   *[other] { $paper }: de { $count } genoemde bestanden zijn precies de vastgelegde.
}
album-differs = Wijkt af van wat is vastgelegd
album-differs-note = Een beschadigd bestand, een ander volume, een ingekorte stilte, een andere persing van de schijf of een logboek van een andere kopie verklaren het ook.
album-differs-line = { $paper }: de audio is niet wat erin staat bij: { $tracks }.
album-differs-rest = { $count ->
    [one] Bij één ander nummer wel.
   *[other] Bij { $count } andere wel.
}
album-other-audio-line = { $paper } gaat over andere audio: geen enkel nummer hier is wat erin staat.
album-not-found-line = { $paper }: geen van de nummers die konden worden vergeleken staat erin. Er zijn er niet zoveel als het noemt, of sommige konden niet worden gelezen, dus het bewijst niets.
album-disc-differs-line = { $paper }: er staat maar één som in voor de hele schijf, en dat is niet die van deze bestanden samen. Anders opgeslagen pauzes zijn daarvoor genoeg, dus het bewijst niets.
album-files-differ = Bestanden sindsdien veranderd
album-files-differ-note = De tags van een bestand bewerken is genoeg om het te veranderen. Dat betekent niet dat het geluid is veranderd.
album-files-differ-line = { $paper }: deze bestanden zijn niet precies de vastgelegde: { $tracks }.
album-nothing = Niets te vergelijken
album-nothing-line = { $paper }: niets hier kan ermee worden vergeleken. Riplogboeken gaan alleen over audio in cd-kwaliteit.
album-nothing-files-line = { $paper }: geen van de bestanden hier kon ermee worden vergeleken.
album-paper-too-large = { $paper } is niet gelezen: het is te groot.
album-paper-unreadable = { $paper } kon niet worden gelezen.
album-missing = { $count ->
    [one] { $paper } noemt ook een nummer dat hier niet is: { $tracks }.
   *[other] { $paper } noemt ook { $count } nummers die hier niet zijn: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } noemt ook een bestand dat hier niet is.
   *[other] { $paper } noemt ook { $count } bestanden die hier niet zijn.
}
album-ends-unknown = AccurateRip laat de eerste en laatste momenten van een schijf weg (een vijftiende seconde), en { $paper } bevestigt ze niet bij: { $tracks }.
album-extra = { $paper } zegt niets over: { $tracks }.
album-not-compared = Deze konden niet met { $paper } worden vergeleken: { $tracks }.
album-cut = Het beluisteren waard
album-cut-at-end = Het geluid stopt plotseling aan het eind van: { $tracks }. Ze zijn misschien onvolledig, of zo bedoeld.
album-not-alike = Niet allemaal gelijk
album-odd-format = Niet in het formaat van de rest: { $tracks }.
album-odd-rate = Niet op de samplefrequentie van de rest: { $tracks }.
album-odd-bits = Niet met de bits van de rest: { $tracks }.
album-odd-lossy = De controle op een herkomst met verlies gaf niet het resultaat van de rest bij: { $tracks }.

## Command line

cli-about = Onderzoekt audiobestanden en legt uit wat hun geluid laat zien. Bestanden worden alleen gelezen, en niets verlaat deze computer.
cli-paths = Bestanden, of mappen met alles wat erin zit
cli-why = Elk resultaat volledig uitleggen
cli-lang = Taal van de resultaten: { $languages }
cli-jobs = Aantal bestanden dat tegelijk wordt geanalyseerd
cli-help = Deze hulp tonen
cli-version = De versie tonen
cli-exit-codes = Afsluitcode: 0 als er niets is gevonden of een bestand niet kon worden beoordeeld, 1 als een bestand verdacht of beschadigd is, of de audio niet is wat een riplogboek vastlegt, 2 als een bestand niet kon worden geanalyseerd.
cli-no-audio = Er zijn hier geen audiobestanden.
cli-unknown-language = De taal { $tag } is er niet. Dit zijn ze: { $languages }
cli-folder = Map { $name }
cli-not-analysed = Niet geanalyseerd

## The window

app-add-files = Bestanden toevoegen
app-add-folder = Map toevoegen
app-cancel = Annuleren
app-clear = Lijst leegmaken
app-again = Opnieuw analyseren
app-remove = Uit de lijst halen
app-remove-help = Het bestand zelf blijft onaangeroerd.
app-progress = { $done } van { $all }
app-listing = Mappen lezen…
app-empty-title = Zet hier een album of bestanden neer
app-empty-text = Ze worden op deze computer onderzocht, en nooit veranderd.
app-drop = Loslaten om toe te voegen
app-choose = Kies een nummer om het resultaat te zien.
app-show = Tonen
app-show-help = Tonen in het spectrogram
app-waiting = Wacht
app-waiting-text = Dit bestand wacht op analyse, of wordt nu geanalyseerd.
app-cancelled = Geannuleerd
app-cancelled-text = De analyse is geannuleerd. Voeg het opnieuw toe om het te analyseren.
app-audio-files = Audiobestanden
app-integrity = Integriteit: { $result }
app-integrity-kept = Integriteit: { $result }, toen het voor het laatst werd gelezen

app-channels = Kanalen
app-channel-mean = Alle kanalen
app-channel = Kanaal { $n }
app-zoom-in = Inzoomen op tijd
app-zoom-out = Uitzoomen op tijd
app-zoom-in-hz = Inzoomen op frequentie
app-zoom-out-hz = Uitzoomen op frequentie
app-zoom-reset = Alles tonen
app-spectrogram = Spectrogram
app-spectrogram-help = Tijd van links naar rechts, frequentie van onder naar boven; hoe lichter, hoe luider. Het wiel zoomt op tijd, Ctrl en het wiel op frequentie, en slepen verschuift. Met het toetsenbord: + en − voor tijd, Page Up en Page Down voor frequentie, de pijlen om te verschuiven en 0 om alles te zien.
app-spectrogram-working = Het spectrogram wordt berekend…
app-spectrogram-closer-failed = Het spectrogram kan niet van dichterbij worden getoond: { $error }
app-spectrogram-crashed = er was een fout in de toepassing.
app-spectrogram-failed = Het spectrogram kan niet worden getoond: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Luidheid
app-loudness-picture = Luidheid in de loop van het nummer, tussen { $low } en { $high } LUFS
app-spectrum = Gemiddeld spectrum
app-spectrum-picture = Gemiddeld spectrum, met het meeste geluid rond { $hz }
app-picture-nothing = Er is niets te tekenen: het nummer is stil of te kort, of het formaat kan niet worden gemeten.
app-whole-track = Het hele nummer

app-close = Sluiten
app-settings = Instellingen
app-language = Taal
app-language-system = Die van het systeem
app-threads = Bestanden die tegelijk worden geanalyseerd
app-threads-automatic = Automatisch
app-threads-help = Minder bestanden tegelijk laten de computer vrijer voor andere dingen. Een wijziging geldt voor de bestanden die je daarna toevoegt.
app-range-low = Spectrogram, donkerste niveau
app-range-high = Spectrogram, lichtste niveau
app-find = Zoeken op naam
app-show-what = Wat te tonen
app-show-all = Alles ({ $n })
app-show-attention = Vraagt aandacht ({ $n })
app-show-listen = Het beluisteren waard ({ $n })
app-show-not-assessed = Niet beoordeeld ({ $n })
app-nothing-found = Geen nummer komt overeen.
app-keep-list = De lijst bewaren voor de volgende keer
app-keep-list-help = De lijst wordt op deze computer bewaard, met de paden van wat je hebt toegevoegd. De mappen worden elke keer opnieuw gelezen.
app-stored = Bewaarde resultaten
app-stored-help = De resultaten worden op deze computer bewaard, zodat een bestand dat niet is veranderd niet opnieuw wordt geanalyseerd. Ze bevatten geen namen.
app-stored-none = Er zijn er geen
app-stored-forget = Vergeten ({ $mb } MB)
app-settings-unsaved = De instellingen kunnen niet worden opgeslagen, en gelden tot je de toepassing sluit: { $error }
app-settings-unreadable = De opgeslagen instellingen konden niet worden gelezen, dus de gewone worden gebruikt.
app-about = Over
app-version = Versie { $version }
app-licence = Licentie:
app-disclaimer-evidence = Een resultaat is een aanwijzing, geen bewijs. De toepassing beschrijft hoe een signaal eruitziet; ze kan niet weten wie een bestand heeft gemaakt, of waarom. Ga niet alleen op een resultaat af om een persoon of verkoper te beschuldigen, geld terug te vragen of een bestand weg te gooien.
app-disclaimer = Ontwikkeld met aanzienlijke hulp van AI-hulpmiddelen. Het kan fouten bevatten en komt zonder enige garantie: je gebruikt het op eigen risico.
app-notices = Het bevat deze onderdelen en opensource-Rust-bibliotheken, elk onder een eigen licentie:
app-notices-open = Licenties van de bibliotheken

heading-figures = Alle cijfers

figure-length = Duur
figure-checksum = Controlesom
figure-cutoff = Afsnijfrequentie
figure-framing = Uitlijning van de codec
figure-holes = Gaten in de hoge frequenties
figure-wall = Upsampling
figure-bits = Effectieve bits
figure-framing-parts = Delen onderzocht op uitlijning van de codec
figure-cutoff-parts = Delen onderzocht op een afsnijding
figure-dr = Dynamisch bereik (DR)
figure-loudness = Luidheid
figure-loudest = Luidste 3 seconden
figure-loudness-range = Luidheidsbereik (LRA)
figure-true-peak = True peak
figure-sample-peak = Piek van de samples
figure-plr = Van luidheid tot piek (PLR)
figure-clipping = Afgesneden pieken
figure-correlation = Gelijkenis van de kanalen (van −1 tot 1)
figure-balance = Linkerkanaal ten opzichte van het rechter
figure-offset = Golf uit het midden
figure-quietest = Zachtste moment
figure-thresholds = Versie van de kalibratie
figure-none = niet gevonden
figure-not-examined = niet onderzocht

value-checksum-match = klopt
value-checksum-mismatch = klopt niet
value-checksum-missing = kon niet worden vergeleken
value-cutoff = { $khz } kHz, daalt { $db } dB
value-framing = { $codec }, score { $score }
value-from = vanaf { $khz } kHz
value-at = { $value }, bij { $at }
value-clipping = { $count ->
    [one] 1 plaats, van { $longest } samples
   *[other] { $count } plaatsen, tot { $longest } samples
}
value-of = { $parts } van { $of }

format-bits = { $count } bits
format-pcm = PCM
format-float = drijvende komma

## Terms explained. The words are separated by bars.

term-lossy = met verlies
term-lossy-help = Formaten met verlies, zoals MP3 en AAC, gooien een deel van het geluid weg om minder ruimte in te nemen. Het komt niet terug als het bestand naar een verliesvrij formaat wordt omgezet.
term-dsd = DSD
term-dsd-help = De manier waarop SACD's geluid opslaan: samples van één enkele bit, miljoenen keren per seconde. Het wordt onderzocht na omzetting naar gewone samples.
term-upsampling = Upsampling|upsampling|verhoogd naar
term-upsampling-help = Audio omzetten naar een hogere samplefrequentie dan waarop die gemaakt is. Het bestand groeit, en er komt geen detail bij.
term-traces = sporen
term-traces-help = Codecs ronden het geluid op hun eigen manier af. Die afronding is nog te meten nadat het bestand naar een ander formaat is omgezet.
term-alignment = dezelfde uitlijning
term-alignment-help = Codecs knippen het geluid in gelijke blokken. Hun sporen zijn alleen te zien als het bestand wordt gelezen vanaf waar die blokken beginnen, dus ze steeds op dezelfde plaats vinden is nauwelijks toeval.
term-cutoff = stopt abrupt|afsnijding
term-cutoff-help = De frequentie waarboven geen geluid is. Formaten met verlies snijden vaak de hoogste klanken af, die het moeilijkst te horen zijn. Sommige opnamen worden ook zo gefilterd.
term-khz = kHz
term-khz-help = Duizenden trillingen per seconde. Hoe meer, hoe hoger de toon. Jonge mensen horen tot ongeveer 20 kHz, en volwassenen minder.
term-checksum = controlesom
term-checksum-help = Een getal dat bij het maken van het bestand uit de audio is berekend. Als de audio verandert, klopt het niet meer.
term-bits = bits
term-bits-help = Hoe fijn elk sample wordt opgeslagen. Een cd gebruikt er 16. Meer bits verlagen alleen een ruis die al heel zwak is.
term-master = master|gemasterd|masteren
term-master-help = De definitieve versie van een opname, waarvan de kopieën worden gemaakt.
term-dynamics = dynamisch bereik
term-dynamics-help = Hoe ver de pieken boven de luidste passages liggen. Een laag bereik klinkt dicht en gelijkmatig; een hoog laat drums en aanslagen meer ruimte. Geen van beide is op zich beter.
term-dr = DR
term-dr-help = Het dynamisch bereik in decibel, zoals het voor veel albums wordt gepubliceerd. Het is te vergelijken tussen uitgaven van hetzelfde album. Vinyl of een gefilterde kopie kan met dezelfde master een hoger cijfer geven.
term-lufs = LUFS
term-lufs-help = De eenheid van luidheid zoals die wordt ervaren. Dichter bij nul is luider. Streamingdiensten spelen muziek meestal af rond −14.
term-lra = LRA
term-lra-help = Luidheidsbereik: hoeveel de luidheid in de loop van het nummer verandert, tussen zachte en luide passages.
term-dbtp = dBTP
term-dbtp-help = Het hoogste punt van de golf zodra die geluid wordt, ook tussen samples. Boven 0 vervormt sommige apparatuur.
term-mono = mono
term-mono-help = Hetzelfde geluid uit beide luidsprekers. Veel oude opnamen zijn zo.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Aanwijzingen, geen bewijs

# Saving a result.
app-save = Opslaan
app-save-track = Rapport van dit nummer
app-save-album = Rapport van het album
app-save-picture = Afbeelding
app-saving = Opslaan…
app-saved = Opgeslagen in { $place }
app-not-saved = Opslaan is niet gelukt: { $error }

## Op gehoor vergelijken

app-listen = Op gehoor vergelijken
app-listen-help = Beluister een fragment van dit nummer naast een andere versie. Tussen beide verschilt alleen het geluid.
app-listen-start = Fragment vanaf
app-listen-with = Vergelijken met
app-listen-mp3 = De MP3 ervan met { $kbps } kbps
app-listen-prepare = Voorbereiden
app-listen-preparing = Voorbereiden…
app-listen-free = Beluister ze zo vaak je wilt: A is dit nummer en B is { $other }.
app-listen-mp3-name = de MP3 ervan met { $kbps } kbps
app-listen-stop = Stoppen
app-listen-volume = Volume
app-listen-converted = Beide klinken op { $khz } kHz. Wat een andere frequentie heeft, wordt omgezet.
app-listen-levelled = Het hardste nummer wordt zachter gezet, tot het niveau van het andere.
app-listen-start-test = Blinde test starten
app-listen-change = Iets anders kiezen
app-listen-test-help = In elke ronde is X willekeurig A of B. Zeg welke van de twee. Aan het eind weet je hoe het ging.
app-listen-round = Ronde { $n } van { $rounds }
app-listen-x-is-a = X is A
app-listen-x-is-b = X is B
app-listen-leave = Test verlaten
app-listen-score = Je had het { $right } van de { $rounds } keer goed.
app-listen-chance = Wie gokt, doet het in { $percent } % van de gevallen even goed of beter.
app-listen-told = Je hoort het verschil in dit fragment, met deze apparatuur.
app-listen-maybe = Waarschijnlijk hoor je het verschil. Nog een test zou het zekerder maken.
app-listen-not = Dit toont niet aan dat je het verschil hoort. Het bewijst ook niet dat er niets te horen is.
app-listen-again = Nog een test
app-listen-lost = Het geluidsapparaat reageert niet meer.
listen-error-channels = Alleen nummers met een of twee kanalen kunnen worden vergeleken.
listen-error-short = Het fragment duurt korter dan een seconde.
listen-error-silence = Het fragment is stil. Kies een ander.
listen-error-rate = Alleen nummers op 32, 44,1 of 48 kHz kunnen met hun MP3 worden vergeleken. Vergelijk het met een ander nummer.
listen-error-strange = Een van de bestanden vermeldt een samplefrequentie, of bevat een niveau, dat geen enkel geluid heeft.
listen-error-crashed = De twee geluiden konden door een fout in de toepassing niet worden voorbereid.
listen-error-different = Ze lijken niet dezelfde opname te zijn, of ze beginnen meer dan twee seconden na elkaar.
listen-error-encoder = De MP3 kon niet worden gemaakt: { $error }
listen-error-no-device = Er is geen geluidsapparaat.
listen-error-device = Het geluidsapparaat werkt niet: { $error }
