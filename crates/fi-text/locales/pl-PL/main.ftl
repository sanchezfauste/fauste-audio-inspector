# Fauste Audio Inspector, Polski.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Uszkodzony
headline-lossy = Stratne pochodzenie prawie pewne
headline-upsampled = Nadpróbkowanie prawie pewne
headline-suspicious = Podejrzany
headline-not-assessed = Nie oceniono
headline-no-indications = Brak oznak

integrity-intact = Nienaruszony
integrity-damaged = Uszkodzony
integrity-cannot-be-verified = Nie można sprawdzić

## What was found, in a sentence

summary-damaged = Plik jest uszkodzony: brakuje części dźwięku albo nie jest on tym, co zakodowano.
summary-lossy-almost-certain = Ten dźwięk bardzo prawdopodobnie powstał z pliku stratnego ({ $codec }).
summary-lossy-suspicious = Coś w tym dźwięku jest typowe dla plików stratnych, ale ma też niewinne wyjaśnienia.
summary-lossy-clean = Sprawdzenie stratnego pochodzenia nie wykazało niczego niezwykłego.
summary-lossy-format = Ten plik ma format stratny, więc nie ma sensu szukać stratnego pochodzenia.
summary-upsampled-almost-certain = Ten dźwięk bardzo prawdopodobnie powstał przy { $source } kHz i został później podniesiony do { $rate } kHz.
summary-upsampled-suspicious = Ten dźwięk mógł powstać przy { $source } kHz i zostać później podniesiony do { $rate } kHz.
summary-dsd-from-pcm = Ten dźwięk mógł powstać przy { $source } kHz i zostać później przekształcony na DSD.
summary-padded = Liczba bitów, które niosą informację: { $used } z { $stated }.
summary-no-indications = Sprawdzenia nie wykazały niczego niezwykłego. To nie dowodzi, skąd pochodzi dźwięk.
summary-not-assessed-lossy = Nie udało się sprawdzić stratnego pochodzenia: { $reason }
summary-not-assessed-upsampled = Nie udało się sprawdzić nadpróbkowania: { $reason }

reason-unknown-format = nie wiadomo, czy ten format jest bezstratny.
reason-too-short = utwór jest za krótki.
reason-too-quiet = utwór to cisza lub prawie cisza.
reason-no-high-sound = utwór ma za mało dźwięku w badanych wysokich częstotliwościach.
reason-repeating = dźwięk utworu powtarza się tak dokładnie, że przypadek wyglądałby jak oznaka.
reason-too-damaged = jest za mało nieuszkodzonego dźwięku z rzędu.
reason-rate-not-covered = sprawdzenie nie obejmuje tej częstotliwości próbkowania.
reason-rate-too-low = zwykle nie podnosi się niczego niższego do tej częstotliwości próbkowania.

## Evidence

evidence-cutoff = Dźwięk urywa się przy { $khz } kHz.
evidence-framing = Są ślady podobne do śladów kodowania { $codec }, wszystkie z tym samym wyrównaniem.
evidence-framing-certain = Są ślady kodowania { $codec }, wszystkie z tym samym wyrównaniem.
evidence-holes = Wysokie częstotliwości, od { $khz } kHz, wyłączają się i włączają blokami.
evidence-wall-empty = Dźwięk kończy się tam, gdzie kończy się dźwięk nagrania { $source } kHz, a powyżej nie ma nic.
evidence-wall = Dźwięk kończy się tam, gdzie kończy się dźwięk nagrania { $source } kHz, choć powyżej coś zostaje.
evidence-dsd-wall = Dźwięk kończy się tam, gdzie kończy się dźwięk nagrania { $source } kHz. Powyżej jest co najwyżej szum samego DSD.
evidence-padded = { $unused ->
    [one] Najniższy bit każdej próbki to zero.
    [few] Najniższe { $unused } bity każdej próbki to zera.
    [many] Najniższe { $unused } bitów każdej próbki to zera.
   *[other] Najniższe { $unused } bitu każdej próbki to zera.
}
evidence-gap = Brakuje dźwięku między { $from } a { $to }.
evidence-gap-short = Brakuje { $ms } ms dźwięku w { $at }.
evidence-corrupt = W { $at } są uszkodzone dane.
evidence-truncated = Plik kończy się za wcześnie: jest { $decoded } z { $expected }.
evidence-truncated-short = Plik kończy się za wcześnie: brakuje ostatnich { $ms } ms.
evidence-incomplete = Plik powinien trwać { $expected }, ale udało się odczytać tylko { $decoded }.
evidence-incomplete-short = Nie udało się odczytać ostatnich { $ms } ms pliku.
evidence-non-finite = { $count ->
    [one] Jedna próbka nie jest poprawną liczbą, w { $at }.
    [few] { $count } próbki nie są poprawnymi liczbami, pierwsza w { $at }.
    [many] { $count } próbek nie jest poprawnymi liczbami, pierwsza w { $at }.
   *[other] { $count } próbki nie jest poprawnymi liczbami, pierwsza w { $at }.
}
evidence-checksum = Dźwięk nie jest tym, co zakodowano: jego suma kontrolna się nie zgadza.
evidence-more-faults = { $count ->
    [one] Jest jeszcze jeden błąd.
    [few] Są jeszcze { $count } błędy.
    [many] Jest jeszcze { $count } błędów.
   *[other] Jest jeszcze { $count } błędu.
}

share-throughout = Znaleziono w { $parts } z { $of } zbadanych części ({ $percent } %), w całym utworze.
share-between = Znaleziono w { $parts } z { $of } zbadanych części ({ $percent } %), między { $from } a { $to }.

## What else could explain it

alternative-cutoff = Nagranie przefiltrowano podczas masteringu albo pochodzi ono ze starego lub radiowego źródła.
alternative-framing = Sama wytwórnia wydała je ze stratnego mastera albo użyła stratnego fragmentu w miksie.
alternative-holes = Użyto bramki szumów lub silnej redukcji szumu albo muzyka jest syntetyczna i bardzo oszczędna.
alternative-wall = Nagrano je lub zmasterowano przy niższej częstotliwości albo nie ma w nim dźwięku o tak wysokich częstotliwościach.
alternative-dsd-wall = Wiele płyt SACD sama wytwórnia zrobiła w ten sposób, ze swojego cyfrowego mastera. To nie wada: płyta zawiera to, co miał master.
alternative-padded-16 = 16-bitowy master dostarczono w większym pliku. Dźwięk jest taki sam.
alternative-padded = Liczba bitów przy nagraniu lub obróbce: { $used }, a przy zapisie: { $stated }. Dźwięk jest taki sam.
alternative-damaged = Pobieranie lub kopiowanie zostało przerwane albo dysk ma błędy.

## What you can do

advice-compare = Porównaj go z innym wydaniem lub z kopią zgraną z płyty.
advice-ask = Jeśli go kupiono, warto zapytać sklep, skąd pochodzi jego master.
advice-original-rate = Jeśli tak jest, nie trzeba go wymieniać: zawiera to, co zawierałby plik o niższej częstotliwości, tylko zajmuje więcej miejsca.
advice-again = Pobierz lub skopiuj plik jeszcze raz i zachowaj ten, dopóki nowy nie zostanie sprawdzony.
advice-nothing = Nic nie trzeba robić.
advice-other-check = Jego pochodzenie można jeszcze sprawdzić inaczej, na przykład porównując go z innym wydaniem.

## What the result cannot rule out

limit-high-bitrate-lossy = Pliki stratne wysokiej jakości mogą zostawiać zbyt mało śladów, by dało się je zauważyć.
limit-resampled-lossy = Zmiana częstotliwości próbkowania zaciera większość śladów pliku stratnego.
limit-not-covered-codecs = Dla niektórych kodeków, takich jak Opus, nie ma osobnego sprawdzenia.
limit-framing-not-covered = Powyżej 48 kHz nie szuka się śladów kodeków, tylko odcięcia.
limit-hidden-padding = Zmiana głośności lub dodany szum mogą ukryć, że plik miał mniej bitów.
limit-gentle-upsampling = Nadpróbkowanie z łagodnym filtrem albo ze źródła bez wysokich częstotliwości nie jest zauważane.
limit-dsd-noise = Każdy DSD ma szum powyżej tego, co słychać: od około 25 kHz w DSD64, a w pozostałych wyżej. To nie wada, ale może ukryć, co jeszcze tam jest.
limit-dsd-source = DSD zrobiony z cyfrowego nagrania o wysokiej częstotliwości próbkowania lub z łagodnym filtrem nie jest zauważany.
limit-coverage = Udało się zbadać { $parts } z { $of } części utworu.
limit-intact = Nienaruszony znaczy tylko tyle, że plik zawiera to, co w nim zakodowano, skądkolwiek to pochodziło.
limit-cannot-be-verified = Plik nie zawiera sumy kontrolnej swojego dźwięku, więc nie można wykluczyć drobnej zmiany. Większość formatów jej nie ma.

## How reliable the result is

calibration-lossy = { $count ->
    [0] W testach na autentycznych utworach (utwory: { $tracks }, albumy: { $albums }) żaden nie dał tego wyniku.
   *[other] W testach na autentycznych utworach (utwory: { $tracks }, albumy: { $albums }) liczba takich wyników: { $count }.
}
calibration-one-artist = Wszystkie były jednego wykonawcy. Innej muzyki nie sprawdzono i mogłaby zachować się inaczej.
calibration-filtered = Ale gdy na te same utwory nałożono stromy filtr przy 20 kHz, wszystkie go dały.
calibration-other-format = Nie sprawdzono autentycznych nagrań takich jak to: wszystkie miały 44,1 kHz i 16 bitów.
calibration-upsampled = Sprawdzenia nadpróbkowania nie przetestowano na autentycznych nagraniach wysokiej rozdzielczości.

## Files that could not be analysed

error-io = Nie udało się odczytać pliku: { $error }
error-unsupported = Ten format nie jest obsługiwany.
error-stereo-flac-32 = Stereofoniczny FLAC 32-bitowy nie jest jeszcze obsługiwany.
error-hybrid-wavpack = WavPack stratny lub z plikiem korekcji nie jest obsługiwany.
error-multichannel-wavpack = WavPack z więcej niż dwoma kanałami nie jest obsługiwany.
error-dsd-wavpack = DSD wewnątrz WavPack nie jest obsługiwany.
error-float-monkeys-audio = Monkey's Audio z próbkami zmiennoprzecinkowymi nie jest obsługiwany.
error-compressed-dsd = DSD skompresowany metodą DST nie jest obsługiwany.
error-multichannel-opus = Opus z więcej niż dwoma kanałami nie jest obsługiwany.
error-no-audio = Plik nie zawiera dźwięku.
error-malformed = Plik ma niepoprawną budowę: { $error }
error-crashed = Nie udało się przeanalizować pliku z powodu błędu aplikacji.
error-changed = Plik zmienił się od czasu analizy. Przeanalizuj go ponownie.
error-no-window =
    Nie udało się otworzyć okna: { $error }
    Potrzebuje ono sterownika graficznego z OpenGL 2 lub nowszym, którego nie mają niektóre maszyny wirtualne i pulpity zdalne. Polecenie fauste-inspect działa bez niego.

## Headings of the explanation

heading-why = Dlaczego?
heading-alternatives = Co jeszcze mogłoby to wyjaśnić?
heading-advice = Co mogę zrobić?
heading-limits = Czego to nie może wykluczyć
heading-calibration = Na ile to wiarygodne?

## Worth a listen: what may be damage in the sound itself

heading-listen = Warto posłuchać
heading-album = Jego album
summary-worth-a-listen = Nie znaleziono niczego niezwykłego w pochodzeniu dźwięku, ale jest coś, czego warto posłuchać.
listen-dropouts = { $count ->
    [one] Dźwięk na chwilę zapada w zupełną ciszę w { $times }. To może być przeskok złej kopii albo część muzyki.
    [few] Dźwięk { $count } razy na chwilę zapada w zupełną ciszę: { $times }. To mogą być przeskoki złej kopii albo część muzyki.
    [many] Dźwięk { $count } razy na chwilę zapada w zupełną ciszę: { $times }. To mogą być przeskoki złej kopii albo część muzyki.
   *[other] Dźwięk { $count } razy na chwilę zapada w zupełną ciszę: { $times }. To mogą być przeskoki złej kopii albo część muzyki.
}
listen-dropouts-habit = Dźwięk na chwilę zapada w zupełną ciszę { $count } razy. Tak wiele to zwykle część muzyki.
listen-stuck = { $count ->
    [one] Fala na chwilę staje w miejscu w { $times }. To może być błąd kopii albo część muzyki.
    [few] Fala { $count } razy na chwilę staje w miejscu: { $times }. To mogą być błędy kopii albo część muzyki.
    [many] Fala { $count } razy na chwilę staje w miejscu: { $times }. To mogą być błędy kopii albo część muzyki.
   *[other] Fala { $count } razy na chwilę staje w miejscu: { $times }. To mogą być błędy kopii albo część muzyki.
}
listen-stuck-habit = Fala na chwilę staje w miejscu { $count } razy. Tak wiele to zwykle część muzyki.
listen-clicks = { $count ->
    [one] W { $times } może być trzask: pojedyncza próbka odstaje od sąsiednich.
    [few] Mogą być { $count } trzaski: { $times }. W każdym pojedyncza próbka odstaje od sąsiednich.
    [many] Może być { $count } trzasków: { $times }. W każdym pojedyncza próbka odstaje od sąsiednich.
   *[other] Może być { $count } trzasku: { $times }. W każdym pojedyncza próbka odstaje od sąsiednich.
}
listen-clicks-habit = Pojedyncze próbki odstające od sąsiednich: { $count }. Tak wiele to zwykle część muzyki albo ślad płyty winylowej.

## How a track was mastered

heading-mastering = Jak zrobiono mastering?
mastering-silent = Utwór to sama cisza, więc nie ma czego mierzyć.
mastering-too-short = Utwór jest za krótki lub ma za mało dźwięku, by zmierzyć jego zakres dynamiki.
mastering-pushed = Jego szczyty niewiele wystają ponad resztę dźwięku: jest głośny, a jego zakres dynamiki jest niski. To typowe dla muzyki podkręconej, by brzmiała głośno.
mastering-narrow = Jego szczyty niewiele wystają ponad resztę dźwięku: jego zakres dynamiki jest niski. Takie są też dźwięki ciągłe, na przykład organów.
mastering-moderate = Jego szczyty trochę wystają ponad resztę dźwięku: jego zakres dynamiki jest średni.
mastering-wide = Jego szczyty mocno wystają ponad resztę dźwięku: jego zakres dynamiki jest wysoki. To typowe, gdy nie podkręcano głośności.
mastering-clipped = { $count ->
    [one] Szczyt fali jest płasko ścięty w jednym miejscu, w { $at }. Może to brzmieć ostro albo być zamierzone.
    [few] Szczyty fali są płasko ścięte w { $count } miejscach, najpierw w { $at }. Może to brzmieć ostro albo być zamierzone.
    [many] Szczyty fali są płasko ścięte w { $count } miejscach, najpierw w { $at }. Może to brzmieć ostro albo być zamierzone.
   *[other] Szczyty fali są płasko ścięte w { $count } miejscach, najpierw w { $at }. Może to brzmieć ostro albo być zamierzone.
}
mastering-over-limit = Między próbkami fala przekracza granicę o { $db } dB, w { $at }. Niektóre urządzenia zniekształcają wtedy dźwięk.
mastering-samples-over-limit = Fala przekracza granicę o { $db } dB, w { $at }. Niektóre urządzenia zniekształcają wtedy dźwięk.
mastering-mono = Oba kanały są identyczne: to mono zapisane jako stereo.
mastering-silent-left = W lewym kanale przez cały czas jest cisza.
mastering-silent-right = W prawym kanale przez cały czas jest cisza.
mastering-quieter-left = Lewy kanał jest średnio o { $db } dB cichszy od prawego.
mastering-quieter-right = Prawy kanał jest średnio o { $db } dB cichszy od lewego.
mastering-opposite = Kanały częściowo się znoszą: może to brzmieć pusto w stereo i dużo tracić w mono.
mastering-offset = Fala jest przesunięta względem środka o { $percent } % skali. Tego nie słychać, ale zostaje mniej miejsca na szczyty.
album-mastering = Zakres dynamiki całości to DR { $dr }. Głośność utworów mieści się od { $low } do { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Zgadza się z zapisem
album-matches-note = Dźwięk nie zmienił się od tamtego zgrania. To nie mówi, czy zgranie było dobre ani jak powstała płyta.
album-matches-line = { $count ->
    [one] { $paper }: dźwięk jedynego utworu jest dokładnie taki, jak w zapisie.
    [few] { $paper }: dźwięk { $count } utworów jest dokładnie taki, jak w zapisie.
    [many] { $paper }: dźwięk { $count } utworów jest dokładnie taki, jak w zapisie.
   *[other] { $paper }: dźwięk { $count } utworu jest dokładnie taki, jak w zapisie.
}
album-matches-in-part = Częściowo się zgadza
album-matches-part-line = { $paper }: utwory, których dźwięk jest dokładnie taki, jak w zapisie: { $count } z { $total }.
album-others = Według zapisu inne zgrania były takie same: { $count }.
album-files-match-line = { $count ->
    [one] { $paper }: jedyny wymieniony plik jest dokładnie tym z zapisu.
    [few] { $paper }: { $count } wymienione pliki są dokładnie tymi z zapisu.
    [many] { $paper }: { $count } wymienionych plików to dokładnie te z zapisu.
   *[other] { $paper }: { $count } wymienionego pliku to dokładnie te z zapisu.
}
album-differs = Różni się od zapisu
album-differs-note = Tłumaczą to też uszkodzony plik, zmiana głośności, przycięta cisza, inne tłoczenie płyty albo dziennik pochodzący z innej kopii.
album-differs-line = { $paper }: dźwięk nie jest taki, jak w zapisie, w: { $tracks }.
album-differs-rest = { $count ->
    [one] W jednym innym utworze jest.
    [few] W { $count } innych jest.
    [many] W { $count } innych jest.
   *[other] W { $count } innych jest.
}
album-other-audio-line = { $paper } mówi o innym dźwięku: żaden utwór tutaj nie jest tym z zapisu.
album-not-found-line = { $paper }: żaden z utworów, które dało się porównać, nie jest jednym z zapisanych. Nie ma ich tylu, ile podano, albo niektórych nie udało się odczytać, więc to niczego nie dowodzi.
album-disc-differs-line = { $paper }: jest tylko jedna suma dla całej płyty i nie jest to suma tych plików razem. Wystarczą do tego inaczej zapisane przerwy, więc to niczego nie dowodzi.
album-files-differ = Pliki zmienione od tamtej pory
album-files-differ-note = Wystarczy edycja tagów, by zmienić plik. To nie znaczy, że zmienił się jego dźwięk.
album-files-differ-line = { $paper }: te pliki nie są dokładnie tymi z zapisu: { $tracks }.
album-nothing = Nie ma czego porównać
album-nothing-line = { $paper }: niczego tutaj nie można z tym porównać. Dzienniki zgrywania mówią tylko o dźwięku w jakości CD.
album-nothing-files-line = { $paper }: żadnego z plików tutaj nie dało się z tym porównać.
album-paper-too-large = Nie odczytano { $paper }: plik jest za duży.
album-paper-unreadable = Nie udało się odczytać { $paper }.
album-missing = { $count ->
    [one] { $paper } mówi też o utworze, którego tu nie ma: { $tracks }.
    [few] { $paper } mówi też o { $count } utworach, których tu nie ma: { $tracks }.
    [many] { $paper } mówi też o { $count } utworach, których tu nie ma: { $tracks }.
   *[other] { $paper } mówi też o { $count } utworu, których tu nie ma: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } wymienia też plik, którego tu nie ma.
    [few] { $paper } wymienia też { $count } pliki, których tu nie ma.
    [many] { $paper } wymienia też { $count } plików, których tu nie ma.
   *[other] { $paper } wymienia też { $count } pliku, których tu nie ma.
}
album-ends-unknown = AccurateRip pomija pierwsze i ostatnie chwile płyty (jedną piętnastą sekundy), a { $paper } nie potwierdza ich w: { $tracks }.
album-extra = { $paper } nic nie mówi o: { $tracks }.
album-not-compared = Tych nie dało się porównać z { $paper }: { $tracks }.
album-cut = Warto posłuchać
album-cut-at-end = Dźwięk nagle się urywa na końcu: { $tracks }. Mogą być niekompletne albo celowo tak się kończyć.
album-not-alike = Nie wszystkie jednakowe
album-odd-format = W innym formacie niż reszta: { $tracks }.
album-odd-rate = Z inną częstotliwością próbkowania niż reszta: { $tracks }.
album-odd-bits = Z inną liczbą bitów niż reszta: { $tracks }.
album-odd-lossy = Sprawdzenie stratnego pochodzenia nie dało takiego wyniku jak u reszty w: { $tracks }.

## Command line

cli-about = Bada pliki dźwiękowe i wyjaśnia, co pokazuje ich dźwięk. Pliki są tylko odczytywane i nic nie opuszcza tego komputera.
cli-paths = Pliki lub foldery z całą zawartością
cli-why = Wyjaśnij każdy wynik w całości
cli-lang = Język wyników: { $languages }
cli-jobs = Liczba plików analizowanych jednocześnie
cli-help = Pokaż tę pomoc
cli-version = Pokaż wersję
cli-exit-codes = Kod wyjścia: 0, jeśli nic nie znaleziono lub nie dało się ocenić pliku; 1, jeśli plik jest podejrzany lub uszkodzony albo jego dźwięk nie jest taki, jak w dzienniku zgrywania; 2, jeśli któregoś pliku nie dało się przeanalizować.
cli-no-audio = Nie ma tu plików dźwiękowych.
cli-unknown-language = Nie ma języka { $tag }. Dostępne: { $languages }
cli-folder = Folder { $name }
cli-not-analysed = Nieprzeanalizowany

## The window

app-add-files = Dodaj pliki
app-add-folder = Dodaj folder
app-cancel = Anuluj
app-clear = Wyczyść listę
app-again = Przeanalizuj ponownie
app-remove = Usuń z listy
app-remove-help = Sam plik pozostaje nietknięty.
app-progress = { $done } z { $all }
app-listing = Odczytywanie folderów…
app-empty-title = Upuść tutaj album lub pliki
app-empty-text = Są badane na tym komputerze i nigdy nie są zmieniane.
app-drop = Upuść, aby dodać
app-choose = Wybierz utwór, aby zobaczyć jego wynik.
app-show = Pokaż
app-show-help = Pokaż na spektrogramie
app-waiting = Czeka
app-waiting-text = Ten plik czeka na analizę lub jest właśnie analizowany.
app-cancelled = Anulowany
app-cancelled-text = Jego analizę anulowano. Dodaj go ponownie, aby go przeanalizować.
app-audio-files = Pliki dźwiękowe
app-integrity = Stan pliku: { $result }
app-integrity-kept = Stan pliku: { $result }, przy ostatnim odczycie

app-channels = Kanały
app-channel-mean = Wszystkie kanały
app-channel = Kanał { $n }
app-zoom-in = Powiększ czas
app-zoom-out = Pomniejsz czas
app-zoom-in-hz = Powiększ częstotliwość
app-zoom-out-hz = Pomniejsz częstotliwość
app-zoom-reset = Pokaż wszystko
app-spectrogram = Spektrogram
app-spectrogram-help = Czas od lewej do prawej, częstotliwość od dołu do góry; im jaśniej, tym głośniej. Kółko powiększa czas, Ctrl i kółko powiększają częstotliwość, a przeciąganie przesuwa. Z klawiatury: + i − dla czasu, Page Up i Page Down dla częstotliwości, strzałki do przesuwania i 0, aby zobaczyć wszystko.
app-spectrogram-working = Obliczanie spektrogramu…
app-spectrogram-closer-failed = Nie można bardziej powiększyć spektrogramu: { $error }
app-spectrogram-crashed = wystąpił błąd aplikacji.
app-spectrogram-failed = Nie można pokazać spektrogramu: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Głośność
app-loudness-picture = Głośność w ciągu utworu, od { $low } do { $high } LUFS
app-spectrum = Średnie widmo
app-spectrum-picture = Średnie widmo, najwięcej dźwięku w okolicy { $hz }
app-picture-nothing = Nie ma czego narysować: utwór to sama cisza, jest za krótki albo jego formatu nie można zmierzyć.
app-whole-track = Cały utwór

app-close = Zamknij
app-settings = Ustawienia
app-language = Język
app-language-system = Systemowy
app-threads = Pliki analizowane jednocześnie
app-threads-automatic = Automatycznie
app-threads-help = Mniej plików naraz zostawia komputerowi więcej swobody na inne rzeczy. Zmiana dotyczy plików dodanych później.
app-range-low = Spektrogram, najciemniejszy poziom
app-range-high = Spektrogram, najjaśniejszy poziom
app-find = Szukaj po nazwie
app-show-what = Co pokazać
app-show-all = Wszystko ({ $n })
app-show-attention = Wymaga uwagi ({ $n })
app-show-listen = Warto posłuchać ({ $n })
app-show-not-assessed = Nie oceniono ({ $n })
app-nothing-found = Żaden utwór nie pasuje.
app-keep-list = Zachowaj listę na następny raz
app-keep-list-help = Lista jest przechowywana na tym komputerze, ze ścieżkami dodanych rzeczy. Jej foldery są za każdym razem odczytywane na nowo.
app-stored = Zachowane wyniki
app-stored-help = Wyniki są przechowywane na tym komputerze, aby niezmieniony plik nie był analizowany ponownie. Nie zawierają nazw.
app-stored-none = Nie ma żadnych
app-stored-forget = Zapomnij je ({ $mb } MB)
app-settings-unsaved = Nie można zapisać ustawień; będą obowiązywać do zamknięcia aplikacji: { $error }
app-settings-unreadable = Nie udało się odczytać zapisanych ustawień, więc używane są zwykłe.
app-about = O programie
app-version = Wersja { $version }
app-licence = Licencja:
app-disclaimer-evidence = Wynik jest oznaką, a nie dowodem. Aplikacja opisuje, jak wygląda sygnał; nie może wiedzieć, kto zrobił plik ani dlaczego. Nie opieraj się na samym wyniku, by oskarżyć osobę lub sprzedawcę, żądać zwrotu pieniędzy lub wyrzucić plik.
app-disclaimer = Opracowano ze znaczną pomocą narzędzi AI. Może zawierać błędy i nie ma żadnej gwarancji: używasz go na własne ryzyko.
app-notices = Zawiera te składniki i otwarte biblioteki Rust, każdą na własnej licencji:
app-notices-open = Licencje bibliotek

heading-figures = Wszystkie wartości

figure-length = Długość
figure-checksum = Suma kontrolna
figure-cutoff = Częstotliwość odcięcia
figure-framing = Wyrównanie kodeka
figure-holes = Dziury w wysokich częstotliwościach
figure-wall = Nadpróbkowanie
figure-bits = Efektywne bity
figure-framing-parts = Części zbadane pod kątem wyrównania kodeka
figure-cutoff-parts = Części zbadane pod kątem odcięcia
figure-dr = Zakres dynamiki (DR)
figure-loudness = Głośność
figure-loudest = Najgłośniejsze 3 sekundy
figure-loudness-range = Zakres głośności (LRA)
figure-true-peak = Szczyt rzeczywisty
figure-sample-peak = Szczyt próbek
figure-plr = Od głośności do szczytu (PLR)
figure-clipping = Ścięte szczyty
figure-correlation = Podobieństwo kanałów (od −1 do 1)
figure-balance = Lewy kanał względem prawego
figure-offset = Fala poza środkiem
figure-quietest = Najcichszy moment
figure-thresholds = Wersja kalibracji
figure-none = nie znaleziono
figure-not-examined = nie zbadano

value-checksum-match = zgadza się
value-checksum-mismatch = nie zgadza się
value-checksum-missing = nie dało się porównać
value-cutoff = { $khz } kHz, spadek o { $db } dB
value-framing = { $codec }, wynik { $score }
value-from = od { $khz } kHz
value-at = { $value }, w { $at }
value-clipping = { $count ->
    [one] 1 miejsce, liczba próbek: { $longest }
    [few] { $count } miejsca, liczba próbek do { $longest }
    [many] { $count } miejsc, liczba próbek do { $longest }
   *[other] { $count } miejsca, liczba próbek do { $longest }
}
value-of = { $parts } z { $of }

format-bits = { $count ->
    [one] { $count } bit
    [few] { $count } bity
    [many] { $count } bitów
   *[other] { $count } bitu
}
format-pcm = PCM
format-float = zmiennoprzecinkowy

## Terms explained. The words are separated by bars.

term-lossy = stratny|stratnego|stratnych|Stratne
term-lossy-help = Formaty stratne, takie jak MP3 i AAC, wyrzucają część dźwięku, by zajmować mniej miejsca. Nie wraca ona, gdy plik zostanie przekształcony na bezstratny.
term-dsd = DSD
term-dsd-help = Sposób, w jaki płyty SACD zapisują dźwięk: próbki o jednym bicie, miliony razy na sekundę. Jest badany po przekształceniu na zwykłe próbki.
term-upsampling = Nadpróbkowanie|nadpróbkowania|podniesiony do
term-upsampling-help = Zmiana dźwięku na wyższą częstotliwość próbkowania niż ta, z którą powstał. Plik rośnie, a szczegółów nie przybywa.
term-traces = ślady|śladów
term-traces-help = Kodeki zaokrąglają dźwięk na swój sposób. To zaokrąglenie można jeszcze zmierzyć po przekształceniu pliku na inny format.
term-alignment = tym samym wyrównaniem
term-alignment-help = Kodeki tną dźwięk na bloki równej długości. Ich ślady widać tylko wtedy, gdy plik jest czytany od miejsca, w którym te bloki się zaczynają, więc znajdowanie ich zawsze w tym samym miejscu to raczej nie przypadek.
term-cutoff = urywa się przy|odcięcia
term-cutoff-help = Częstotliwość, powyżej której nie ma dźwięku. Formaty stratne często ucinają najwyższe dźwięki, które najtrudniej usłyszeć. Niektóre nagrania też są tak filtrowane.
term-khz = kHz
term-khz-help = Tysiące drgań na sekundę. Im ich więcej, tym wyższy dźwięk. Młodzi ludzie słyszą do około 20 kHz, a dorośli mniej.
term-checksum = suma kontrolna|sumy kontrolnej
term-checksum-help = Liczba obliczona z dźwięku przy tworzeniu pliku. Jeśli dźwięk się zmieni, przestaje się zgadzać.
term-bits = bitów|bity
term-bits-help = Jak dokładnie zapisana jest każda próbka. CD używa 16. Większa liczba tylko obniża szum, który i tak jest bardzo słaby.
term-master = master|mastera|mastering|masteringu|zmasterowano
term-master-help = Ostateczna wersja nagrania, z której robi się kopie.
term-dynamics = zakres dynamiki|Zakres dynamiki
term-dynamics-help = Jak bardzo szczyty wystają ponad najgłośniejsze fragmenty. Niski brzmi gęsto i równo; wysoki zostawia więcej miejsca perkusji i atakom. Żaden nie jest lepszy sam w sobie.
term-dr = DR
term-dr-help = Zakres dynamiki w decybelach, publikowany dla wielu albumów. Można go porównywać między wydaniami tego samego albumu. Winyl lub przefiltrowana kopia mogą dać wyższą wartość z tego samego mastera.
term-lufs = LUFS
term-lufs-help = Jednostka głośności w takiej postaci, w jakiej jest odbierana. Bliżej zera znaczy głośniej. Serwisy strumieniowe zwykle odtwarzają muzykę przy około −14.
term-lra = LRA
term-lra-help = Zakres głośności: jak bardzo głośność zmienia się w ciągu utworu, między cichymi a głośnymi fragmentami.
term-dbtp = dBTP
term-dbtp-help = Najwyższy punkt fali po zamianie na dźwięk, także między próbkami. Powyżej 0 niektóre urządzenia zniekształcają dźwięk.
term-mono = mono
term-mono-help = Ten sam dźwięk w obu głośnikach. Wiele starych nagrań takich jest.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Oznaki, nie dowody

# Saving a result.
app-save = Zapisz
app-save-track = Raport o tym utworze
app-save-album = Raport o jego albumie
app-save-picture = Obraz
app-saving = Zapisywanie…
app-saved = Zapisano w { $place }
app-not-saved = Nie udało się zapisać: { $error }

## Porównywanie na słuch

app-listen = Porównaj na słuch
app-listen-help = Posłuchaj fragmentu tego utworu obok innej wersji. Różni je tylko dźwięk.
app-listen-start = Fragment od
app-listen-with = Porównaj z
app-listen-mp3 = Jego MP3 { $kbps } kbps
app-listen-prepare = Przygotuj
app-listen-preparing = Przygotowywanie…
app-listen-free = Słuchaj ich, ile razy chcesz: A to ten utwór, a B to { $other }.
app-listen-mp3-name = jego MP3 { $kbps } kbps
app-listen-stop = Zatrzymaj
app-listen-volume = Głośność
app-listen-converted = Oba są odtwarzane z częstotliwością { $khz } kHz. To, co ma inną, jest przekształcane.
app-listen-levelled = Głośniejszy jest ściszany do poziomu drugiego.
app-listen-start-test = Rozpocznij ślepy test
app-listen-change = Wybierz coś innego
app-listen-test-help = W każdej rundzie X to losowo A albo B. Wskaż, które z nich. Wynik poznasz na końcu.
app-listen-round = Runda { $n } z { $rounds }
app-listen-x-is-a = X to A
app-listen-x-is-b = X to B
app-listen-leave = Opuść test
app-listen-score = Trafne odpowiedzi: { $right } z { $rounds }.
app-listen-chance = Ktoś, kto zgaduje, wypada tak samo dobrze lub lepiej w { $percent } % przypadków.
app-listen-told = Odróżniasz je w tym fragmencie i na tym sprzęcie.
app-listen-maybe = Prawdopodobnie je odróżniasz. Kolejny test dałby większą pewność.
app-listen-not = To nie pokazuje, że je odróżniasz. Nie dowodzi też, że nie ma czego usłyszeć.
app-listen-again = Kolejny test
app-listen-lost = Urządzenie dźwiękowe przestało odpowiadać.
listen-error-channels = Można porównywać tylko utwory z jednym lub dwoma kanałami.
listen-error-short = Fragment trwa krócej niż sekundę.
listen-error-silence = W tym fragmencie jest cisza. Wybierz inny.
listen-error-rate = Tylko utwory 32, 44,1 lub 48 kHz można porównać z ich MP3. Porównaj go z innym utworem.
listen-error-strange = Jeden z plików podaje częstotliwość próbkowania albo zawiera poziom, jakiego nie ma żaden dźwięk.
listen-error-crashed = Nie udało się przygotować obu dźwięków z powodu błędu aplikacji.
listen-error-different = To chyba nie to samo nagranie albo początki dzieli ponad dwie sekundy.
listen-error-encoder = Nie udało się utworzyć MP3: { $error }
listen-error-no-device = Nie ma urządzenia dźwiękowego.
listen-error-device = Urządzenie dźwiękowe nie działa: { $error }
