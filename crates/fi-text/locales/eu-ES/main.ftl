# Fauste Audio Inspector, Euskara.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Hondatuta
headline-lossy = Galeradun jatorria ia ziurra
headline-upsampled = Gainlaginketa ia ziurra
headline-suspicious = Susmagarria
headline-not-assessed = Ebaluatu gabea
headline-no-indications = Zantzurik ez

integrity-intact = Osorik
integrity-damaged = Hondatuta
integrity-cannot-be-verified = Ezin da egiaztatu

## What was found, in a sentence

summary-damaged = Fitxategia hondatuta dago: audioaren zati bat falta da, edo ez da kodetu zena.
summary-lossy-almost-certain = Oso litekeena da audio hau galeradun fitxategi batetik egina izatea ({ $codec }).
summary-lossy-suspicious = Audio honetako zerbait galeradun fitxategien ohikoa da, baina azalpen errugabeak ere baditu.
summary-lossy-clean = Galeradun jatorriaren egiaztapenak ez du ezer arrarorik aurkitu.
summary-lossy-format = Fitxategi hau galeradun formatu batean dago, beraz ez dago galeradun jatorririk bilatu beharrik.
summary-upsampled-almost-certain = Oso litekeena da audio hau { $source } kHz-ean egin eta gero { $rate } kHz-era igo izana.
summary-upsampled-suspicious = Baliteke audio hau { $source } kHz-ean egin eta gero { $rate } kHz-era igo izana.
summary-dsd-from-pcm = Baliteke audio hau { $source } kHz-ean egin eta gero DSD bihurtu izana.
summary-padded = Informazioa daramaten bit kopurua: { $used } / { $stated }.
summary-no-indications = Egiaztapenek ez dute ezer arrarorik aurkitu. Horrek ez du frogatzen audioa nondik datorren.
summary-not-assessed-lossy = Ezin izan da galeradun jatorria egiaztatu: { $reason }
summary-not-assessed-upsampled = Ezin izan da gainlaginketa egiaztatu: { $reason }

reason-unknown-format = ez dakigu formatu hau galerarik gabea den.
reason-too-short = pista laburregia da.
reason-too-quiet = pista isilik dago, edo ia.
reason-no-high-sound = soinu gutxiegi du aztertzen diren maiztasun altuetan.
reason-repeating = pistaren soinua hain zehatz errepikatzen da, non kasualitateak zantzu baten itxura izango lukeen.
reason-too-damaged = hondatu gabeko audio jarraitu gutxiegi dago.
reason-rate-not-covered = egiaztapenak ez du laginketa-maiztasun hau hartzen.
reason-rate-too-low = ez da ohikoa ezer baxuagorik laginketa-maiztasun honetara igotzea.

## Evidence

evidence-cutoff = Soinua bat-batean eteten da { $khz } kHz-ean.
evidence-framing = { $codec } kodeketaren antzeko arrastoak daude, guztiak lerrokatze berean.
evidence-framing-certain = { $codec } kodeketaren arrastoak daude, guztiak lerrokatze berean.
evidence-holes = Maiztasun altuak, { $khz } kHz-etik gora, blokeka itzali eta pizten dira.
evidence-wall-empty = Soinua { $source } kHz-eko grabazio batena amaitzen den lekuan gelditzen da, eta gainetik ez dago ezer.
evidence-wall = Soinua { $source } kHz-eko grabazio batena amaitzen den lekuan gelditzen da, gainetik zerbait geratzen den arren.
evidence-dsd-wall = Soinua { $source } kHz-eko grabazio batena amaitzen den lekuan gelditzen da. Gainetik, gehienez ere, DSD formatuaren beraren zarata dago.
evidence-padded = { $unused ->
    [one] Lagin bakoitzaren bit baxuena zero da.
   *[other] Lagin bakoitzaren { $unused } bit baxuenak zero dira.
}
evidence-gap = Audioa falta da { $from } eta { $to } artean.
evidence-gap-short = Audioaren { $ms } ms falta dira hemen: { $at }.
evidence-corrupt = Datu hondatuak daude hemen: { $at }.
evidence-truncated = Fitxategia garaia baino lehen amaitzen da: { $decoded } dago, { $expected } izan beharrean.
evidence-truncated-short = Fitxategia garaia baino lehen amaitzen da: azken { $ms } ms falta dira.
evidence-incomplete = Fitxategiak { $expected } iraun beharko luke, baina { $decoded } baino ez da irakurri ahal izan.
evidence-incomplete-short = Ezin izan dira fitxategiaren azken { $ms } ms irakurri.
evidence-non-finite = { $count ->
    [one] Lagin bat ez da baliozko zenbakia, hemen: { $at }.
   *[other] { $count } lagin ez dira baliozko zenbakiak; lehena, hemen: { $at }.
}
evidence-checksum = Audioa ez da kodetu zena: egiaztapen-batura ez dator bat.
evidence-more-faults = { $count ->
    [one] Beste akats bat dago.
   *[other] Beste { $count } akats daude.
}

share-throughout = Aztertutako zatietan aurkitua: { $parts } / { $of } ({ $percent } %), pista osoan zehar.
share-between = Aztertutako zatietan aurkitua: { $parts } / { $of } ({ $percent } %), { $from } eta { $to } artean.

## What else could explain it

alternative-cutoff = Grabazioa masterizatzean iragazi zuten, edo iturri zahar edo irrati bidezko batetik dator.
alternative-framing = Diskoetxeak berak argitaratu zuen galeradun master batetik, edo galeradun lagin bat erabili zuen nahasketan.
alternative-holes = Zarata-ate bat edo zarata-murrizketa handia erabili zen, edo musika sintetikoa eta oso soila da.
alternative-wall = Maiztasun baxuagoan grabatu edo masterizatu zuten, edo ez du soinurik hain maiztasun altuetan.
alternative-dsd-wall = Diskoetxeak berak egin zituen horrela SACD asko, bere master digitaletik. Ez da akatsa: diskoak masterrak zuena dauka.
alternative-padded-16 = 16 biteko master bat fitxategi handiago batean entregatu zen. Soinua bera da.
alternative-padded = { $used } bitekin grabatu edo prozesatu zen, eta { $stated } bitetan gorde. Soinua bera da.
alternative-damaged = Deskarga edo kopia eten egin zen, edo diskoak akatsak ditu.

## What you can do

advice-compare = Alderatu beste edizio batekin, edo diskotik ateratako kopia batekin.
advice-ask = Erosi baduzu, galdetu dendan nondik datorren bere masterra.
advice-original-rate = Hala bada, ez dago ordezkatu beharrik: maiztasun baxuagoko fitxategi batek edukiko lukeena dauka, leku gehiago hartuta.
advice-again = Deskargatu edo kopiatu berriro fitxategia, eta gorde hau berria egiaztatu arte.
advice-nothing = Ez dago ezer egin beharrik.
advice-other-check = Haren jatorria beste modu batzuetan ere egiazta daiteke, hala nola beste edizio batekin alderatuta.

## What the result cannot rule out

limit-high-bitrate-lossy = Kalitate handiko galeradun fitxategiek arrasto gutxiegi utz ditzakete nabaritzeko.
limit-resampled-lossy = Laginketa-maiztasuna aldatzeak galeradun fitxategi baten arrasto gehienak ezabatzen ditu.
limit-not-covered-codecs = Ez dago egiaztapen berezirik kodek batzuentzat, hala nola Opusentzat.
limit-framing-not-covered = 48 kHz-etik gora ez da kodeken arrastorik bilatzen, mozketa bat baizik.
limit-hidden-padding = Bolumen-aldaketa batek edo gehitutako zaratak ezkuta dezake fitxategi batek bit gutxiago zituela.
limit-gentle-upsampling = Ez da nabaritzen iragazki leun batekin egindako gainlaginketa, ezta maiztasun alturik gabeko iturri batena ere.
limit-dsd-noise = DSD orok zarata du entzuten denaren gainetik: 25 kHz ingurutik aurrera DSD64 formatuan, eta gorago besteetan. Ez da akatsa, baina gainerakoa ezkuta dezake.
limit-dsd-source = Ez da nabaritzen laginketa-maiztasun altuko grabazio digital batetik, edo iragazki leun batekin, egindako DSD.
limit-coverage = Aztertu ahal izan diren pistaren zatiak: { $parts } / { $of }.
limit-intact = Osorik egoteak esan nahi du soilik fitxategiak bertan kodetu zena daukala, edonondik etorrita ere.
limit-cannot-be-verified = Fitxategiak ez du bere audioaren egiaztapen-baturarik, beraz ezin da aldaketa txiki bat baztertu. Formatu gehienek ez dute.

## How reliable the result is

calibration-lossy = { $count ->
    [0] { $albums } albumetako benetako { $tracks } pistarekin egindako probetan, batek ere ez zuen emaitza hau eman.
   *[other] { $albums } albumetako benetako { $tracks } pistarekin egindako probetan, { $count } aldiz atera zen emaitza hau.
}
calibration-one-artist = Guztiak artista bakar batenak ziren. Ez da beste musikarik probatu, eta bestela joka lezake.
calibration-filtered = Baina pista berei 20 kHz-eko iragazki zorrotz bat ezartzean, guztiek eman zuten.
calibration-other-format = Ez da honelako benetako grabaziorik probatu: guztiak 44,1 kHz-ekoak eta 16 bitekoak ziren.
calibration-upsampled = Gainlaginketaren egiaztapena ez da bereizmen handiko benetako grabazioekin probatu.

## Files that could not be analysed

error-io = Ezin izan da fitxategia irakurri: { $error }
error-unsupported = Formatua ez da bateragarria.
error-stereo-flac-32 = 32 biteko FLAC estereoa ez da oraindik bateragarria.
error-hybrid-wavpack = Galeradun WavPack, edo zuzenketa-fitxategia duena, ez da bateragarria.
error-multichannel-wavpack = Bi kanal baino gehiagoko WavPack ez da bateragarria.
error-dsd-wavpack = WavPack barruko DSD ez da bateragarria.
error-float-monkeys-audio = Koma higikorreko laginak dituen Monkey's Audio ez da bateragarria.
error-compressed-dsd = DST bidez konprimitutako DSD ez da bateragarria.
error-multichannel-opus = Bi kanal baino gehiagoko Opus ez da bateragarria.
error-no-audio = Fitxategiak ez du audiorik.
error-malformed = Fitxategia gaizki osatuta dago: { $error }
error-crashed = Ezin izan da fitxategia aztertu, aplikazioaren errore bat dela eta.
error-changed = Fitxategia aldatu egin da aztertu zenetik. Aztertu berriro.
error-no-window =
    Ezin izan da leihoa ireki: { $error }
    OpenGL 2 edo berriagoa duen kontrolatzaile grafiko bat behar du, eta makina birtual eta urruneko mahaigain batzuek ez dute. fauste-inspect komandoak hori gabe funtzionatzen du.

## Headings of the explanation

heading-why = Zergatik?
heading-alternatives = Beste zerk azal lezake?
heading-advice = Zer egin dezaket?
heading-limits = Honek ezin duena baztertu
heading-calibration = Zenbateraino da fidagarria?

## Worth a listen: what may be damage in the sound itself

heading-listen = Entzutea merezi du
heading-album = Bere albuma
summary-worth-a-listen = Ez da ezer arrarorik aurkitu audioaren jatorriaz, baina bada entzutea merezi duen zerbait.
listen-dropouts = { $count ->
    [one] Soinua une batez erabateko isiltasunera erortzen da hemen: { $times }. Kopia txar baten jauzia izan daiteke, edo musikaren zati bat.
   *[other] Soinua une batez erabateko isiltasunera erortzen da { $count } aldiz: { $times }. Kopia txar baten jauziak izan daitezke, edo musikaren zati bat.
}
listen-dropouts-habit = Soinua une batez erabateko isiltasunera erortzen da { $count } aldiz. Hainbeste izanik, musikaren zati izan ohi dira.
listen-stuck = { $count ->
    [one] Uhina geldirik geratzen da une batez hemen: { $times }. Kopia baten errorea izan daiteke, edo musikaren zati bat.
   *[other] Uhina geldirik geratzen da une batez { $count } aldiz: { $times }. Kopia baten erroreak izan daitezke, edo musikaren zati bat.
}
listen-stuck-habit = Uhina geldirik geratzen da une batez { $count } aldiz. Hainbeste izanik, musikaren zati izan ohi dira.
listen-clicks = { $count ->
    [one] Baliteke klik bat egotea hemen: { $times }. Lagin bakar bat lekuz kanpo dago.
   *[other] Baliteke { $count } klik egotea: { $times }. Bakoitzean, lagin bakar bat lekuz kanpo dago.
}
listen-clicks-habit = { $count } lagin solte daude lekuz kanpo. Hainbeste izanik, musikaren zati izan ohi dira, edo binilozko disko batetik datoz.

## How a track was mastered

heading-mastering = Nola dago masterizatuta?
mastering-silent = Pista isilik dago, beraz ez dago ezer neurtzekorik.
mastering-too-short = Pista laburregia da, edo soinu gutxiegi du, bere barruti dinamikoa neurtzeko.
mastering-pushed = Bere gailurrak gutxi nabarmentzen dira gainerako soinutik: ozena da, eta barruti dinamikoa baxua du. Ohikoa da ozen entzuteko behartutako musikan.
mastering-narrow = Bere gailurrak gutxi nabarmentzen dira gainerako soinutik: barruti dinamikoa baxua du. Horrelakoak dira soinu jarraituak ere, organo batenak adibidez.
mastering-moderate = Bere gailurrak pixka bat nabarmentzen dira gainerako soinutik: barruti dinamikoa ertaina du.
mastering-wide = Bere gailurrak asko nabarmentzen dira gainerako soinutik: barruti dinamikoa altua du. Ohikoa da bolumena behartu ez denean.
mastering-clipped = { $count ->
    [one] Uhinaren gailurra moztuta dago leku batean, hemen: { $at }. Latz entzun daiteke, edo nahita izan.
   *[other] Uhinaren gailurrak moztuta daude { $count } lekutan; lehena, hemen: { $at }. Latz entzun daiteke, edo nahita izan.
}
mastering-over-limit = Laginen artean, uhinak { $db } dB-z gainditzen du muga, hemen: { $at }. Ekipo batzuek distortsionatu egiten dute hor.
mastering-samples-over-limit = Uhinak { $db } dB-z gainditzen du muga, hemen: { $at }. Ekipo batzuek distortsionatu egiten dute hor.
mastering-mono = Bi kanalak berdinak dira: mono da, estereo gisa gordeta.
mastering-silent-left = Ezkerreko kanala isilik dago hasieratik amaierara.
mastering-silent-right = Eskuineko kanala isilik dago hasieratik amaierara.
mastering-quieter-left = Ezkerreko kanala eskuinekoa baino { $db } dB apalagoa da batez beste.
mastering-quieter-right = Eskuineko kanala ezkerrekoa baino { $db } dB apalagoa da batez beste.
mastering-opposite = Kanalek elkar ezeztatzen dute neurri batean: huts entzun daiteke estereoan, eta asko gal dezake mono entzutean.
mastering-offset = Uhina erdigunetik desbideratuta dago, eskalaren { $percent } %. Ez da entzuten, baina leku gutxiago uzten die gailurrei.
album-mastering = Multzoaren barruti dinamikoa DR { $dr } da. Bere pistak { $low } eta { $high } LUFS artean daude.

## A folder and its papers (rip logs and checksum files)

album-matches = Bat dator erregistratutakoarekin
album-matches-note = Audioa ez da aldatu erauzketa hartatik. Horrek ez du esaten erauzketa ona zen, ezta diskoa nola egin zen ere.
album-matches-line = { $count ->
    [one] { $paper }: bere pista bakarraren audioa erregistratzen duena da, zehatz-mehatz.
   *[other] { $paper }: bere { $count } pisten audioa erregistratzen duena da, zehatz-mehatz.
}
album-matches-in-part = Zati batean dator bat
album-matches-part-line = { $paper }: audioa zehatz-mehatz erregistratutakoa duten pistak: { $count } / { $total }.
album-others = Beste { $count } erauzketa berdinak zirela ere erregistratzen du.
album-files-match-line = { $count ->
    [one] { $paper }: aipatzen duen fitxategi bakarra erregistratzen duena da, zehatz-mehatz.
   *[other] { $paper }: aipatzen dituen { $count } fitxategiak erregistratzen dituenak dira, zehatz-mehatz.
}
album-differs = Ez dator bat erregistratutakoarekin
album-differs-note = Hondatutako fitxategi batek, bolumen-aldaketa batek, moztutako isilune batek, diskoaren beste edizio batek edo beste kopia batetik ekarritako erregistro batek ere azaltzen dute.
album-differs-line = { $paper }: audioa ez da erregistratzen duena hauetan: { $tracks }.
album-differs-rest = { $count ->
    [one] Beste pista batean bai.
   *[other] Beste { $count } pistatan bai.
}
album-other-audio-line = { $paper }: beste audio bati buruzkoa da; hemengo pista bat ere ez da erregistratzen duena.
album-not-found-line = { $paper }: alderatu ahal izan diren pistetatik bat ere ez da erregistratzen dituenetakoa. Ez daude dioen adina, edo batzuk ezin izan dira irakurri, beraz ez du ezer frogatzen.
album-disc-differs-line = { $paper }: batura bakarra du disko osoarentzat, eta ez da fitxategi hauek batera ematen dutena. Nahikoa da etenak beste modu batera gordetzea, beraz ez du ezer frogatzen.
album-files-differ = Harrezkero aldatutako fitxategiak
album-files-differ-note = Nahikoa da fitxategi baten etiketak editatzea fitxategia aldatzeko. Horrek ez du esan nahi bere soinua aldatu denik.
album-files-differ-line = { $paper }: fitxategi hauek ez dira zehazki erregistratzen dituenak: { $tracks }.
album-nothing = Ez dago zer alderaturik
album-nothing-line = { $paper }: hemen ez dago harekin aldera daitekeen ezer. Erauzketa-erregistroek CD kalitateko audioaz baino ez dute hitz egiten.
album-nothing-files-line = { $paper }: hemengo fitxategi bat ere ezin izan da harekin alderatu.
album-paper-too-large = Ez da irakurri { $paper }: handiegia da.
album-paper-unreadable = Ezin izan da irakurri { $paper }.
album-missing = { $count ->
    [one] { $paper }: hemen ez dagoen pista bat ere aipatzen du: { $tracks }.
   *[other] { $paper }: hemen ez dauden { $count } pista ere aipatzen ditu: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper }: hemen ez dagoen fitxategi bat ere aipatzen du.
   *[other] { $paper }: hemen ez dauden { $count } fitxategi ere aipatzen ditu.
}
album-ends-unknown = AccurateRip zerbitzuak disko baten lehen eta azken uneak kanpoan uzten ditu (segundo baten hamabosten bat), eta { $paper } fitxategiak ez ditu berresten hauetan: { $tracks }.
album-extra = { $paper }: ez du ezer esaten hauei buruz: { $tracks }.
album-not-compared = { $paper }: ezin izan dira harekin alderatu: { $tracks }.
album-cut = Entzutea merezi du
album-cut-at-end = Soinua bat-batean gelditzen da hauen amaieran: { $tracks }. Osatu gabe egon daitezke, edo nahita horrela amaitu.
album-not-alike = Ez dira guztiak berdinak
album-odd-format = Ez dute gainerakoen formatua: { $tracks }.
album-odd-rate = Ez dute gainerakoen laginketa-maiztasuna: { $tracks }.
album-odd-bits = Ez dute gainerakoen bit kopurua: { $tracks }.
album-odd-lossy = Galeradun jatorriaren egiaztapenak ez du gainerakoen emaitza eman hauetan: { $tracks }.

## Command line

cli-about = Audio-fitxategiak aztertzen ditu eta haien soinuak zer erakusten duen azaltzen du. Fitxategiak irakurri baino ez dira egiten, eta ezer ez da ordenagailu honetatik ateratzen.
cli-paths = Fitxategiak, edo karpetak barruko guztiarekin
cli-why = Azaldu emaitza bakoitza osorik
cli-lang = Emaitzen hizkuntza: { $languages }
cli-jobs = Aldi berean aztertzen diren fitxategiak
cli-help = Erakutsi laguntza hau
cli-version = Erakutsi bertsioa
cli-exit-codes = Irteera-kodea: 0, ezer aurkitu ez bada edo fitxategi bat ezin izan bada ebaluatu; 1, fitxategi bat susmagarria bada edo hondatuta badago, edo bere audioa erauzketa-erregistro batek dioena ez bada; 2, fitxategiren bat ezin izan bada aztertu.
cli-no-audio = Hemen ez dago audio-fitxategirik.
cli-unknown-language = Ez dago { $tag } hizkuntza. Hauek daude: { $languages }
cli-folder = Karpeta: { $name }
cli-not-analysed = Aztertu gabea

## The window

app-add-files = Gehitu fitxategiak
app-add-folder = Gehitu karpeta
app-cancel = Utzi
app-clear = Hustu zerrenda
app-again = Aztertu berriro
app-remove = Kendu zerrendatik
app-remove-help = Fitxategia bera ez da ukitzen.
app-progress = { $done } / { $all }
app-listing = Karpetak irakurtzen…
app-empty-title = Jaregin hemen album bat edo fitxategi batzuk
app-empty-text = Ordenagailu honetan aztertzen dira, eta inoiz ez dira aldatzen.
app-drop = Jaregin gehitzeko
app-choose = Aukeratu pista bat bere emaitza ikusteko.
app-show = Erakutsi
app-show-help = Erakutsi espektrograman
app-waiting = Zain
app-waiting-text = Fitxategi hau aztertzeko zain dago, edo orain aztertzen ari da.
app-cancelled = Bertan behera utzita
app-cancelled-text = Bere azterketa bertan behera utzi zen. Gehitu berriro aztertzeko.
app-audio-files = Audio-fitxategiak
app-integrity = Fitxategiaren egoera: { $result }
app-integrity-kept = Fitxategiaren egoera: { $result }, azkenekoz irakurri zenean

app-channels = Kanalak
app-channel-mean = Kanal guztiak
app-channel = { $n }. kanala
app-zoom-in = Handitu denbora
app-zoom-out = Txikitu denbora
app-zoom-in-hz = Handitu maiztasuna
app-zoom-out-hz = Txikitu maiztasuna
app-zoom-reset = Erakutsi dena
app-spectrogram = Espektrograma
app-spectrogram-help = Denbora ezkerretik eskuinera, maiztasuna behetik gora; zenbat eta argiago, orduan eta ozenago. Gurpilak denbora handitzen du, Ctrl eta gurpilak maiztasuna, eta arrastatzeak mugitzen du. Teklatuarekin: + eta − denborarako, Page Up eta Page Down maiztasunerako, geziak mugitzeko eta 0 dena ikusteko.
app-spectrogram-working = Espektrograma kalkulatzen…
app-spectrogram-closer-failed = Espektrograma ezin da hurbilagotik erakutsi: { $error }
app-spectrogram-crashed = errore bat gertatu da aplikazioan.
app-spectrogram-failed = Ezin da espektrograma erakutsi: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Ozentasuna
app-loudness-picture = Ozentasuna pistan zehar, { $low } eta { $high } LUFS artean
app-spectrum = Batez besteko espektroa
app-spectrum-picture = Batez besteko espektroa; soinu gehiena, { $hz } inguruan
app-picture-nothing = Ez dago zer marrazturik: pista isilik dago edo laburregia da, edo bere formatua ezin da neurtu.
app-whole-track = Pista osoa

app-close = Itxi
app-settings = Ezarpenak
app-language = Hizkuntza
app-language-system = Sistemarena
app-threads = Aldi berean aztertzen diren fitxategiak
app-threads-automatic = Automatikoa
app-threads-help = Aldi berean fitxategi gutxiago aztertuz, ordenagailua libreago geratzen da beste gauzetarako. Aldaketak ondoren gehitzen dituzun fitxategietarako balio du.
app-range-low = Espektrograma, mailarik ilunena
app-range-high = Espektrograma, mailarik argiena
app-find = Bilatu izenez
app-show-what = Zer erakutsi
app-show-all = Dena ({ $n })
app-show-attention = Arreta behar du ({ $n })
app-show-listen = Entzutea merezi du ({ $n })
app-show-not-assessed = Ebaluatu gabea ({ $n })
app-nothing-found = Ez dator bat pistarik.
app-keep-list = Gorde zerrenda hurrengorako
app-keep-list-help = Zerrenda ordenagailu honetan gordetzen da, gehitu duzunaren bide-izenekin. Bere karpetak berriro irakurtzen dira aldiro.
app-stored = Gordetako emaitzak
app-stored-help = Emaitzak ordenagailu honetan gordetzen dira, aldatu ez den fitxategi bat berriro ez aztertzeko. Ez dute izenik.
app-stored-none = Ez dago bat ere
app-stored-forget = Ahaztu ({ $mb } MB)
app-settings-unsaved = Ezin dira ezarpenak gorde, eta aplikazioa itxi arte iraungo dute: { $error }
app-settings-unreadable = Ezin izan dira gordetako ezarpenak irakurri, beraz ohikoak erabiltzen dira.
app-about = Honi buruz
app-version = { $version } bertsioa
app-licence = Lizentzia:
app-disclaimer-evidence = Emaitza bat zantzu bat da, ez froga bat. Aplikazioak seinale bat nolakoa den deskribatzen du; ezin du jakin nork egin zuen fitxategi bat, ezta zergatik ere. Ez oinarritu emaitza batean soilik pertsona edo saltzaile bat salatzeko, dirua itzultzeko eskatzeko edo fitxategi bat botatzeko.
app-disclaimer = Adimen artifizialeko tresnen laguntza handiz garatua. Erroreak izan ditzake eta ez du inolako bermerik: zure ardurapean erabiltzen duzu.
app-notices = Osagai hauek eta kode irekiko Rust liburutegiak ditu, bakoitza bere lizentziarekin:
app-notices-open = Liburutegien lizentziak

heading-figures = Zifra guztiak

figure-length = Iraupena
figure-checksum = Egiaztapen-batura
figure-cutoff = Mozketa-maiztasuna
figure-framing = Kodekaren lerrokatzea
figure-holes = Zuloak maiztasun altuetan
figure-wall = Gainlaginketa
figure-bits = Bit eraginkorrak
figure-framing-parts = Kodekaren lerrokatzerako aztertutako zatiak
figure-cutoff-parts = Mozketarako aztertutako zatiak
figure-dr = Barruti dinamikoa (DR)
figure-loudness = Ozentasuna
figure-loudest = 3 segundo ozenenak
figure-loudness-range = Ozentasun-barrutia (LRA)
figure-true-peak = Benetako gailurra
figure-sample-peak = Laginen gailurra
figure-plr = Ozentasunetik gailurrera (PLR)
figure-clipping = Moztutako gailurrak
figure-correlation = Kanalen antzekotasuna (−1etik 1era)
figure-balance = Ezkerreko kanala eskuinekoarekiko
figure-offset = Erdigunetik desbideratutako uhina
figure-quietest = Unerik apalena
figure-thresholds = Kalibrazioaren bertsioa
figure-none = ez da aurkitu
figure-not-examined = ez da aztertu

value-checksum-match = bat dator
value-checksum-mismatch = ez dator bat
value-checksum-missing = ezin izan da alderatu
value-cutoff = { $khz } kHz, { $db } dB jaisten da
value-framing = { $codec }, puntuazioa: { $score }
value-from = { $khz } kHz-etik gora
value-at = { $value }, hemen: { $at }
value-clipping = { $count ->
    [one] Leku 1, { $longest } laginekoa
   *[other] { $count } leku, { $longest } laginera artekoak
}
value-of = { $parts } / { $of }

format-bits = { $count } bit
format-pcm = PCM
format-float = koma higikorra

## Terms explained. The words are separated by bars.

term-lossy = galeradun|Galeradun
term-lossy-help = Galeradun formatuek, MP3 eta AAC adibidez, soinuaren zati bat botatzen dute leku gutxiago hartzeko. Ez da itzultzen fitxategia galerarik gabeko batera bihurtzean.
term-dsd = DSD
term-dsd-help = SACD diskoek soinua gordetzeko duten modua: bit bakarreko laginak, segundoko milioika aldiz. Ohiko lagin bihurtu ondoren aztertzen da.
term-upsampling = gainlaginketa|Gainlaginketaren|igo izana
term-upsampling-help = Audioa egin zen baino laginketa-maiztasun altuagora aldatzea. Fitxategia hazi egiten da, eta ez da xehetasunik irabazten.
term-traces = arrastoak|arrastorik|arrasto
term-traces-help = Kodekek beren erara biribiltzen dute soinua. Biribiltze hori oraindik neur daiteke fitxategia beste formatu batera bihurtu ondoren.
term-alignment = lerrokatze berean
term-alignment-help = Kodekek luzera bereko bloketan zatitzen dute soinua. Haien arrastoak fitxategia bloke horiek hasten diren lekutik irakurrita bakarrik ikusten dira; beraz, beti leku berean aurkitzea nekez da kasualitatea.
term-cutoff = bat-batean eteten|mozketa
term-cutoff-help = Hortik gora soinurik ez dagoen maiztasuna. Galeradun formatuek sarritan mozten dituzte soinurik altuenak, entzuteko zailenak direnak. Grabazio batzuk ere horrela iragazten dira.
term-khz = kHz
term-khz-help = Milaka bibrazio segundoko. Zenbat eta gehiago, orduan eta altuagoa da soinua. Gazteek 20 kHz ingururaino entzuten dute, eta helduek gutxiago.
term-checksum = egiaztapen-batura|egiaztapen-baturarik
term-checksum-help = Fitxategia egin zenean audiotik kalkulatutako zenbakia. Audioa aldatzen bada, jada ez dator bat.
term-bits = bit|bitekin|bitekoak
term-bits-help = Lagin bakoitza zenbateko zehaztasunez gordetzen den. CD batek 16 erabiltzen ditu. Gehiago izateak lehendik oso ahula den zarata bat baino ez du jaisten.
term-master = master|masterra|masterizatzean|masterizatuta|masterizatu
term-master-help = Grabazio baten azken bertsioa, kopiak egiteko erabiltzen dena.
term-dynamics = barruti dinamikoa
term-dynamics-help = Gailurrak pasarte ozenenen gainetik zenbat dauden. Baxua denean trinko eta berdin entzuten da; altuak leku gehiago uzten die perkusioari eta erasoei. Bat ere ez da berez hobea.
term-dr = DR
term-dr-help = Barruti dinamikoa dezibeletan, album askorentzat argitaratzen den moduan. Album beraren edizioen artean aldera daiteke. Binilo batek edo iragazitako kopia batek zifra altuagoa eman dezake master berarekin.
term-lufs = LUFS
term-lufs-help = Ozentasunaren unitatea, hautematen den moduan. Zerotik hurbilago, ozenago. Streaming zerbitzuek −14 inguruan erreproduzitu ohi dute.
term-lra = LRA
term-lra-help = Ozentasun-barrutia: ozentasuna zenbat aldatzen den pistan zehar, pasarte apalen eta ozenen artean.
term-dbtp = dBTP
term-dbtp-help = Uhinaren punturik altuena soinu bihurtutakoan, laginen artean ere bai. 0tik gora, ekipo batzuek distortsionatu egiten dute.
term-mono = mono
term-mono-help = Soinu bera bi bozgorailuetan. Grabazio zahar asko horrelakoak dira.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Zantzuak, ez frogak

# Saving a result.
app-save = Gorde
app-save-track = Pista honen txostena
app-save-album = Bere albumaren txostena
app-save-picture = Irudia
app-saving = Gordetzen…
app-saved = Hemen gordeta: { $place }
app-not-saved = Ezin izan da gorde: { $error }

## Belarriz alderatzea

app-listen = Belarriz alderatu
app-listen-help = Entzun pista honen pasarte bat beste bertsio baten ondoan. Bien artean soinua bakarrik aldatzen da.
app-listen-start = Pasartearen hasiera
app-listen-with = Honekin alderatu
app-listen-mp3 = Bere MP3a, { $kbps } kbps
app-listen-prepare = Prestatu
app-listen-preparing = Prestatzen…
app-listen-free = Entzun nahi adina aldiz: A pista hau da, eta B hau: { $other }.
app-listen-mp3-name = bere MP3a, { $kbps } kbps
app-listen-stop = Gelditu
app-listen-volume = Bolumena
app-listen-converted = Biak { $khz } kHz-tan entzuten dira. Beste maiztasun bat duena bihurtu egiten da.
app-listen-levelled = Bolumen handiena duena bestearen mailara jaisten da.
app-listen-start-test = Hasi proba itsua
app-listen-change = Aukeratu beste zerbait
app-listen-test-help = Txanda bakoitzean, X zoriz da A edo B. Esan zein den. Amaieran jakingo duzu nola joan den.
app-listen-round = { $n }. txanda, guztira { $rounds }
app-listen-x-is-a = X da A
app-listen-x-is-b = X da B
app-listen-leave = Utzi proba
app-listen-score = { $rounds } txandatik { $right } asmatu dituzu.
app-listen-chance = Zoriz erantzuten duenak hain ondo edo hobeto egiten du kasuen % { $percent } batean.
app-listen-told = Bereizten dituzu pasarte honetan, ekipo honekin.
app-listen-maybe = Ziurrenik bereizten dituzu. Beste proba batek seguruago egingo luke.
app-listen-not = Honek ez du erakusten bereizten dituzunik. Ez du frogatzen ere entzuteko ezer ez dagoenik.
app-listen-again = Beste proba bat
app-listen-lost = Soinu-gailuak erantzuteari utzi dio.
listen-error-channels = Kanal bat edo bi dituzten pistak bakarrik aldera daitezke.
listen-error-short = Pasarteak segundo bat baino gutxiago irauten du.
listen-error-silence = Pasartea isilik dago. Aukeratu beste bat.
listen-error-rate = 32, 44,1 edo 48 kHz-ko pistak bakarrik aldera daitezke beren MP3arekin. Alderatu beste pista batekin.
listen-error-strange = Fitxategietako batek inongo soinuk ez duen laginketa-maiztasun edo maila bat du.
listen-error-crashed = Ezin izan dira bi soinuak prestatu, aplikazioaren errore bat dela eta.
listen-error-different = Ez dirudite grabazio bera, edo bi segundo baino gehiagoko aldearekin hasten dira.
listen-error-encoder = Ezin izan da MP3a egin: { $error }
listen-error-no-device = Ez dago soinu-gailurik.
listen-error-device = Soinu-gailuak ez du funtzionatzen: { $error }
