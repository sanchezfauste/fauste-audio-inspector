# Fauste Audio Inspector, Deutsch.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Beschädigt
headline-lossy = Verlustbehaftete Herkunft fast sicher
headline-upsampled = Upsampling fast sicher
headline-suspicious = Verdächtig
headline-not-assessed = Nicht bewertet
headline-no-indications = Keine Anzeichen

integrity-intact = Unversehrt
integrity-damaged = Beschädigt
integrity-cannot-be-verified = Nicht überprüfbar

## What was found, in a sentence

summary-damaged = Die Datei ist beschädigt: Ein Teil des Tons fehlt oder ist nicht das, was kodiert wurde.
summary-lossy-almost-certain = Dieser Ton stammt sehr wahrscheinlich aus einer verlustbehafteten Datei ({ $codec }).
summary-lossy-suspicious = Etwas an diesem Ton ist typisch für verlustbehaftete Dateien, hat aber auch harmlose Erklärungen.
summary-lossy-clean = Die Suche nach einer verlustbehafteten Herkunft hat nichts Ungewöhnliches gefunden.
summary-lossy-format = Diese Datei hat ein verlustbehaftetes Format, daher gibt es keine verlustbehaftete Herkunft zu suchen.
summary-upsampled-almost-certain = Dieser Ton wurde sehr wahrscheinlich mit { $source } kHz erstellt und später auf { $rate } kHz angehoben.
summary-upsampled-suspicious = Dieser Ton wurde vielleicht mit { $source } kHz erstellt und später auf { $rate } kHz angehoben.
summary-dsd-from-pcm = Dieser Ton wurde vielleicht mit { $source } kHz erstellt und später in DSD umgewandelt.
summary-padded = Nur { $used } der { $stated } Bits tragen Information.
summary-no-indications = Die Prüfungen haben nichts Ungewöhnliches gefunden. Das beweist nicht, woher der Ton stammt.
summary-not-assessed-lossy = Eine verlustbehaftete Herkunft konnte nicht geprüft werden: { $reason }
summary-not-assessed-upsampled = Upsampling konnte nicht geprüft werden: { $reason }

reason-unknown-format = Es ist nicht bekannt, ob dieses Format verlustfrei ist.
reason-too-short = Der Titel ist zu kurz.
reason-too-quiet = Der Titel ist still oder fast still.
reason-no-high-sound = Der Titel hat zu wenig Klang in den hohen Frequenzen, die untersucht werden.
reason-repeating = Der Klang des Titels wiederholt sich so genau, dass Zufall wie ein Anzeichen aussähe.
reason-too-damaged = Es gibt zu wenig unbeschädigten Ton am Stück.
reason-rate-not-covered = Die Prüfung deckt diese Abtastrate nicht ab.
reason-rate-too-low = Üblicherweise wird nichts Niedrigeres auf diese Abtastrate angehoben.

## Evidence

evidence-cutoff = Der Klang endet abrupt bei { $khz } kHz.
evidence-framing = Es gibt Spuren wie die einer { $codec }-Kodierung, alle mit derselben Ausrichtung.
evidence-framing-certain = Es gibt Spuren einer { $codec }-Kodierung, alle mit derselben Ausrichtung.
evidence-holes = Hohe Frequenzen ab { $khz } kHz schalten sich blockweise aus und ein.
evidence-wall-empty = Der Klang endet dort, wo der einer Aufnahme mit { $source } kHz endet, und darüber ist nichts.
evidence-wall = Der Klang endet dort, wo der einer Aufnahme mit { $source } kHz endet, auch wenn darüber etwas bleibt.
evidence-dsd-wall = Der Klang endet dort, wo der einer Aufnahme mit { $source } kHz endet. Darüber ist höchstens das Rauschen von DSD selbst.
evidence-padded = { $unused ->
    [one] Das niedrigste Bit jedes Samples ist null.
   *[other] Die niedrigsten { $unused } Bits jedes Samples sind null.
}
evidence-gap = Zwischen { $from } und { $to } fehlt Ton.
evidence-gap-short = Bei { $at } fehlen { $ms } ms Ton.
evidence-corrupt = Bei { $at } gibt es beschädigte Daten.
evidence-truncated = Die Datei endet zu früh: { $decoded } von { $expected } sind vorhanden.
evidence-truncated-short = Die Datei endet zu früh: Die letzten { $ms } ms fehlen.
evidence-incomplete = Die Datei sollte { $expected } dauern, aber nur { $decoded } konnten gelesen werden.
evidence-incomplete-short = Die letzten { $ms } ms der Datei konnten nicht gelesen werden.
evidence-non-finite = { $count ->
    [one] Ein Sample ist keine gültige Zahl, bei { $at }.
   *[other] { $count } Samples sind keine gültigen Zahlen, das erste bei { $at }.
}
evidence-checksum = Der Ton ist nicht das, was kodiert wurde: Die Prüfsumme stimmt nicht überein.
evidence-more-faults = { $count ->
    [one] Es gibt einen weiteren Fehler.
   *[other] Es gibt { $count } weitere Fehler.
}

share-throughout = Gefunden in { $parts } der { $of } untersuchten Teile ({ $percent } %), im ganzen Titel.
share-between = Gefunden in { $parts } der { $of } untersuchten Teile ({ $percent } %), zwischen { $from } und { $to }.

## What else could explain it

alternative-cutoff = Die Aufnahme wurde beim Mastering gefiltert oder stammt aus einer alten Quelle oder einer Rundfunksendung.
alternative-framing = Das Label selbst hat sie von einem verlustbehafteten Master veröffentlicht oder ein verlustbehaftetes Klangstück in der Mischung verwendet.
alternative-holes = Es wurde ein Noise-Gate oder eine starke Rauschminderung verwendet, oder die Musik ist synthetisch und sehr spärlich.
alternative-wall = Es wurde mit der niedrigeren Rate aufgenommen oder gemastert, oder es hat keinen Klang bei so hohen Frequenzen.
alternative-dsd-wall = Viele SACDs hat das Label selbst so von seinem digitalen Master hergestellt. Das ist kein Mangel: Die Disc enthält, was der Master hatte.
alternative-padded-16 = Ein 16-Bit-Master wurde in einer größeren Datei geliefert. Der Klang ist derselbe.
alternative-padded = Es wurde mit { $used } Bit aufgenommen oder bearbeitet und in { $stated } gespeichert. Der Klang ist derselbe.
alternative-damaged = Das Herunterladen oder Kopieren wurde unterbrochen, oder der Datenträger hat Fehler.

## What you can do

advice-compare = Vergleiche sie mit einer anderen Ausgabe oder mit einer Kopie von der Disc.
advice-ask = Wenn du sie gekauft hast, frage den Shop, woher sein Master stammt.
advice-original-rate = Wenn ja, muss sie nicht ersetzt werden: Sie enthält, was eine Datei mit der niedrigeren Rate enthielte, und braucht nur mehr Platz.
advice-again = Lade oder kopiere die Datei noch einmal, und behalte diese, bis die neue geprüft ist.
advice-nothing = Es ist nichts zu tun.
advice-other-check = Die Herkunft lässt sich noch auf andere Weise prüfen, etwa durch den Vergleich mit einer anderen Ausgabe.

## What the result cannot rule out

limit-high-bitrate-lossy = Verlustbehaftete Dateien von hoher Qualität können zu wenige Spuren hinterlassen, um aufzufallen.
limit-resampled-lossy = Eine Änderung der Abtastrate löscht die meisten Spuren einer verlustbehafteten Datei.
limit-not-covered-codecs = Für manche Codecs, etwa Opus, gibt es keine eigene Prüfung.
limit-framing-not-covered = Oberhalb von 48 kHz wird nicht nach Spuren von Codecs gesucht, nur nach einer Grenzfrequenz.
limit-hidden-padding = Eine geänderte Lautstärke oder zugefügtes Rauschen kann verbergen, dass eine Datei weniger Bits hatte.
limit-gentle-upsampling = Upsampling mit einem sanften Filter oder von einer Quelle ohne hohe Frequenzen fällt nicht auf.
limit-dsd-noise = Jedes DSD rauscht oberhalb dessen, was man hört: ab etwa 25 kHz bei DSD64, bei den anderen weiter oben. Das ist kein Mangel, kann aber verbergen, was sonst noch da ist.
limit-dsd-source = DSD, das aus einer digitalen Aufnahme mit hoher Abtastrate oder mit einem sanften Filter gemacht wurde, fällt nicht auf.
limit-coverage = { $parts } der { $of } Teile des Titels konnten untersucht werden.
limit-intact = Unversehrt heißt nur, dass die Datei enthält, was in sie kodiert wurde, woher es auch kam.
limit-cannot-be-verified = Die Datei enthält keine Prüfsumme ihres Tons, daher ist eine kleine Änderung nicht auszuschließen. Die meisten Formate haben keine.

## How reliable the result is

calibration-lossy = { $count ->
    [0] Bei Tests mit { $tracks } echten Titeln aus { $albums } Alben ergab keiner dieses Ergebnis.
   *[other] Bei Tests mit { $tracks } echten Titeln aus { $albums } Alben kam dieses Ergebnis { $count }-mal vor.
}
calibration-one-artist = Alle stammten von einem einzigen Interpreten. Andere Musik wurde nicht getestet und könnte sich anders verhalten.
calibration-filtered = Aber als auf dieselben Titel ein steiler Filter bei 20 kHz angewendet wurde, ergaben es alle.
calibration-other-format = Echte Aufnahmen wie diese wurden nicht getestet: Alle hatten 44,1 kHz und 16 Bit.
calibration-upsampled = Die Prüfung auf Upsampling wurde nicht mit echten hochauflösenden Aufnahmen getestet.

## Files that could not be analysed

error-io = Die Datei konnte nicht gelesen werden: { $error }
error-unsupported = Das Format wird nicht unterstützt.
error-stereo-flac-32 = Stereo-FLAC mit 32 Bit wird noch nicht unterstützt.
error-hybrid-wavpack = Verlustbehaftetes WavPack oder WavPack mit Korrekturdatei wird nicht unterstützt.
error-multichannel-wavpack = WavPack mit mehr als zwei Kanälen wird nicht unterstützt.
error-dsd-wavpack = DSD in WavPack wird nicht unterstützt.
error-float-monkeys-audio = Monkey's Audio mit Gleitkomma-Samples wird nicht unterstützt.
error-compressed-dsd = Mit DST komprimiertes DSD wird nicht unterstützt.
error-multichannel-opus = Opus mit mehr als zwei Kanälen wird nicht unterstützt.
error-no-audio = Die Datei enthält keinen Ton.
error-malformed = Die Datei ist fehlerhaft aufgebaut: { $error }
error-crashed = Die Datei konnte wegen eines Fehlers der Anwendung nicht analysiert werden.
error-changed = Die Datei hat sich seit ihrer Analyse geändert. Analysiere sie erneut.
error-no-window =
    Das Fenster konnte nicht geöffnet werden: { $error }
    Es braucht einen Grafiktreiber mit OpenGL 2 oder neuer, der auf manchen virtuellen Maschinen und Remotedesktops fehlt. Der Befehl fauste-inspect funktioniert ohne ihn.

## Headings of the explanation

heading-why = Warum?
heading-alternatives = Was könnte es noch erklären?
heading-advice = Was kann ich tun?
heading-limits = Was das nicht ausschließen kann
heading-calibration = Wie zuverlässig ist das?

## Worth a listen: what may be damage in the sound itself

heading-listen = Zum Nachhören
heading-album = Sein Album
summary-worth-a-listen = Zur Herkunft des Tons wurde nichts Ungewöhnliches gefunden, aber es gibt etwas, das man sich anhören sollte.
listen-dropouts = { $count ->
    [one] Der Klang fällt bei { $times } für einen Augenblick in völlige Stille. Das kann ein Sprung einer schlechten Kopie oder Teil der Musik sein.
   *[other] Der Klang fällt { $count }-mal für einen Augenblick in völlige Stille: { $times }. Das können Sprünge einer schlechten Kopie oder Teil der Musik sein.
}
listen-dropouts-habit = Der Klang fällt { $count }-mal für einen Augenblick in völlige Stille. So viele Stellen sind meist Teil der Musik.
listen-stuck = { $count ->
    [one] Die Welle steht bei { $times } für einen Augenblick still. Das kann ein Kopierfehler oder Teil der Musik sein.
   *[other] Die Welle steht { $count }-mal für einen Augenblick still: { $times }. Das können Kopierfehler oder Teil der Musik sein.
}
listen-stuck-habit = Die Welle steht { $count }-mal für einen Augenblick still. So viele Stellen sind meist Teil der Musik.
listen-clicks = { $count ->
    [one] Bei { $times } gibt es vielleicht ein Knacken: Ein einzelnes Sample fällt aus der Reihe.
   *[other] Vielleicht knackt es { $count }-mal: { $times }. Jedes Mal fällt ein einzelnes Sample aus der Reihe.
}
listen-clicks-habit = { $count } einzelne Samples fallen aus der Reihe. So viele sind meist Teil der Musik oder stammen von einer Schallplatte.

## How a track was mastered

heading-mastering = Wie ist der Titel gemastert?
mastering-silent = Der Titel ist still, es gibt also nichts zu messen.
mastering-too-short = Der Titel ist zu kurz oder hat zu wenig Klang, um seinen Dynamikumfang zu messen.
mastering-pushed = Die Spitzen ragen kaum aus dem übrigen Klang heraus: Der Titel ist laut, mit niedrigem Dynamikumfang. Das ist üblich bei Musik, die auf Lautheit getrimmt ist.
mastering-narrow = Die Spitzen ragen kaum aus dem übrigen Klang heraus: Der Titel hat einen niedrigen Dynamikumfang. So sind auch gehaltene Klänge, etwa die einer Orgel.
mastering-moderate = Die Spitzen ragen etwas aus dem übrigen Klang heraus: Der Titel hat einen mittleren Dynamikumfang.
mastering-wide = Die Spitzen ragen weit aus dem übrigen Klang heraus: Der Titel hat einen hohen Dynamikumfang. Das ist üblich, wenn die Lautstärke nicht hochgetrieben wurde.
mastering-clipped = { $count ->
    [one] Die Spitze der Welle ist an einer Stelle flach abgeschnitten, bei { $at }. Das kann hart klingen oder Absicht sein.
   *[other] Die Spitzen der Welle sind an { $count } Stellen flach abgeschnitten, zuerst bei { $at }. Das kann hart klingen oder Absicht sein.
}
mastering-over-limit = Zwischen den Samples überschreitet die Welle bei { $at } die Grenze um { $db } dB. Manche Geräte verzerren dort.
mastering-samples-over-limit = Die Welle überschreitet bei { $at } die Grenze um { $db } dB. Manche Geräte verzerren dort.
mastering-mono = Beide Kanäle sind gleich: Es ist mono, als Stereo gespeichert.
mastering-silent-left = Der linke Kanal ist durchgehend still.
mastering-silent-right = Der rechte Kanal ist durchgehend still.
mastering-quieter-left = Der linke Kanal ist im Mittel { $db } dB leiser als der rechte.
mastering-quieter-right = Der rechte Kanal ist im Mittel { $db } dB leiser als der linke.
mastering-opposite = Die Kanäle löschen sich teilweise aus: Das kann in Stereo hohl klingen und in mono viel verlieren.
mastering-offset = Die Welle liegt um { $percent } % der Skala neben der Mitte. Das hört man nicht, aber es lässt den Spitzen weniger Raum.
album-mastering = Der Dynamikumfang des Ganzen ist DR { $dr }. Die Titel reichen von { $low } bis { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Stimmt mit der Aufzeichnung überein
album-matches-note = Der Ton hat sich seit diesem Auslesen nicht verändert. Das sagt nicht, wie gut das Auslesen war oder wie die Disc entstand.
album-matches-line = { $count ->
    [one] { $paper }: Der Ton des einzigen Titels ist genau das, was dort aufgezeichnet ist.
   *[other] { $paper }: Der Ton der { $count } Titel ist genau das, was dort aufgezeichnet ist.
}
album-matches-in-part = Stimmt teilweise überein
album-matches-part-line = { $paper }: Der Ton von { $count } der { $total } Titel ist genau das, was dort aufgezeichnet ist.
album-others = Dort steht auch, dass { $count } andere Kopien gleich waren.
album-files-match-line = { $count ->
    [one] { $paper }: Die einzige genannte Datei ist genau die aufgezeichnete.
   *[other] { $paper }: Die { $count } genannten Dateien sind genau die aufgezeichneten.
}
album-differs = Weicht von der Aufzeichnung ab
album-differs-note = Auch eine beschädigte Datei, eine geänderte Lautstärke, gekürzte Stille, eine andere Pressung der Disc oder ein Protokoll von einer anderen Kopie erklären das.
album-differs-line = { $paper }: Der Ton ist nicht der aufgezeichnete bei: { $tracks }.
album-differs-rest = { $count ->
    [one] Bei einem weiteren Titel ist er es.
   *[other] Bei { $count } weiteren ist er es.
}
album-other-audio-line = { $paper } spricht von anderem Ton: Kein Titel hier ist der aufgezeichnete.
album-not-found-line = { $paper }: Keiner der vergleichbaren Titel ist einer der aufgezeichneten. Es sind nicht so viele wie angegeben, oder einige konnten nicht gelesen werden, daher beweist das nichts.
album-disc-differs-line = { $paper }: Es gibt nur eine Summe für die ganze Disc, und es ist nicht die dieser Dateien zusammen. Dafür genügen anders gespeicherte Pausen, daher beweist das nichts.
album-files-differ = Dateien seither geändert
album-files-differ-note = Schon das Bearbeiten der Tags ändert eine Datei. Das heißt nicht, dass sich ihr Klang geändert hat.
album-files-differ-line = { $paper }: Diese Dateien sind nicht genau die aufgezeichneten: { $tracks }.
album-nothing = Nichts zu vergleichen
album-nothing-line = { $paper }: Hier lässt sich nichts damit vergleichen. Ausleseprotokolle sprechen nur von Ton in CD-Qualität.
album-nothing-files-line = { $paper }: Keine der Dateien hier konnte damit verglichen werden.
album-paper-too-large = { $paper } wurde nicht gelesen: Die Datei ist zu groß.
album-paper-unreadable = { $paper } konnte nicht gelesen werden.
album-missing = { $count ->
    [one] { $paper } spricht auch von einem Titel, der nicht hier ist: { $tracks }.
   *[other] { $paper } spricht auch von { $count } Titeln, die nicht hier sind: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } nennt auch eine Datei, die nicht hier ist.
   *[other] { $paper } nennt auch { $count } Dateien, die nicht hier sind.
}
album-ends-unknown = AccurateRip lässt den ersten und den letzten Moment einer Disc aus (eine Fünfzehntelsekunde), und { $paper } bestätigt sie nicht bei: { $tracks }.
album-extra = { $paper } sagt nichts über: { $tracks }.
album-not-compared = Diese konnten nicht mit { $paper } verglichen werden: { $tracks }.
album-cut = Zum Nachhören
album-cut-at-end = Der Klang bricht plötzlich ab am Ende von: { $tracks }. Die Titel können unvollständig sein oder absichtlich so enden.
album-not-alike = Nicht alle gleich
album-odd-format = Nicht im Format der übrigen: { $tracks }.
album-odd-rate = Nicht mit der Abtastrate der übrigen: { $tracks }.
album-odd-bits = Nicht mit den Bits der übrigen: { $tracks }.
album-odd-lossy = Die Suche nach einer verlustbehafteten Herkunft ergab nicht das Ergebnis der übrigen bei: { $tracks }.

## Command line

cli-about = Untersucht Audiodateien und erklärt, was ihr Klang zeigt. Die Dateien werden nur gelesen, und nichts verlässt diesen Computer.
cli-paths = Dateien, oder Ordner mit ihrem gesamten Inhalt
cli-why = Jedes Ergebnis ausführlich erklären
cli-lang = Sprache der Ergebnisse: { $languages }
cli-jobs = Gleichzeitig analysierte Dateien
cli-help = Diese Hilfe anzeigen
cli-version = Die Version anzeigen
cli-exit-codes = Rückgabewert: 0, wenn nichts gefunden wurde oder eine Datei nicht bewertet werden konnte; 1, wenn eine Datei verdächtig oder beschädigt ist oder ihr Ton nicht das ist, was ein Ausleseprotokoll aufzeichnet; 2, wenn eine Datei nicht analysiert werden konnte.
cli-no-audio = Hier sind keine Audiodateien.
cli-unknown-language = Die Sprache { $tag } gibt es nicht. Es gibt diese: { $languages }
cli-folder = Ordner { $name }
cli-not-analysed = Nicht analysiert

## The window

app-add-files = Dateien hinzufügen
app-add-folder = Ordner hinzufügen
app-cancel = Abbrechen
app-clear = Liste leeren
app-again = Erneut analysieren
app-remove = Aus der Liste nehmen
app-remove-help = Die Datei selbst bleibt unberührt.
app-progress = { $done } von { $all }
app-listing = Ordner werden gelesen…
app-empty-title = Lege hier ein Album oder Dateien ab
app-empty-text = Sie werden auf diesem Computer untersucht und nie verändert.
app-drop = Zum Hinzufügen ablegen
app-choose = Wähle einen Titel, um sein Ergebnis zu sehen.
app-show = Zeigen
app-show-help = Im Spektrogramm zeigen
app-waiting = Wartet
app-waiting-text = Diese Datei wartet auf die Analyse oder wird gerade analysiert.
app-cancelled = Abgebrochen
app-cancelled-text = Die Analyse wurde abgebrochen. Füge die Datei erneut hinzu, um sie zu analysieren.
app-audio-files = Audiodateien
app-integrity = Zustand: { $result }
app-integrity-kept = Zustand: { $result }, als sie zuletzt gelesen wurde

app-channels = Kanäle
app-channel-mean = Alle Kanäle
app-channel = Kanal { $n }
app-zoom-in = Zeit vergrößern
app-zoom-out = Zeit verkleinern
app-zoom-in-hz = Frequenz vergrößern
app-zoom-out-hz = Frequenz verkleinern
app-zoom-reset = Alles zeigen
app-spectrogram = Spektrogramm
app-spectrogram-help = Zeit von links nach rechts, Frequenz von unten nach oben; je heller, desto lauter. Das Mausrad vergrößert die Zeit, Strg und das Mausrad die Frequenz, und Ziehen verschiebt. Mit der Tastatur: + und − für die Zeit, Bild auf und Bild ab für die Frequenz, die Pfeile zum Verschieben und 0, um alles zu sehen.
app-spectrogram-working = Das Spektrogramm wird berechnet…
app-spectrogram-closer-failed = Das Spektrogramm lässt sich nicht näher zeigen: { $error }
app-spectrogram-crashed = In der Anwendung ist ein Fehler aufgetreten.
app-spectrogram-failed = Das Spektrogramm lässt sich nicht zeigen: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Lautheit
app-loudness-picture = Lautheit im Verlauf des Titels, zwischen { $low } und { $high } LUFS
app-spectrum = Mittleres Spektrum
app-spectrum-picture = Mittleres Spektrum, mit dem meisten Klang um { $hz }
app-picture-nothing = Es gibt nichts zu zeichnen: Der Titel ist still oder zu kurz, oder sein Format lässt sich nicht messen.
app-whole-track = Der ganze Titel

app-close = Schließen
app-settings = Einstellungen
app-language = Sprache
app-language-system = Die des Systems
app-threads = Gleichzeitig analysierte Dateien
app-threads-automatic = Automatisch
app-threads-help = Weniger Dateien gleichzeitig lassen dem Computer mehr Luft für anderes. Eine Änderung gilt für Dateien, die du danach hinzufügst.
app-range-low = Spektrogramm, dunkelster Pegel
app-range-high = Spektrogramm, hellster Pegel
app-find = Nach Namen suchen
app-show-what = Was gezeigt wird
app-show-all = Alles ({ $n })
app-show-attention = Braucht Beachtung ({ $n })
app-show-listen = Zum Nachhören ({ $n })
app-show-not-assessed = Nicht bewertet ({ $n })
app-nothing-found = Kein Titel passt.
app-keep-list = Liste für das nächste Mal behalten
app-keep-list-help = Die Liste bleibt auf diesem Computer, mit den Pfaden dessen, was du hinzugefügt hast. Ihre Ordner werden jedes Mal neu gelesen.
app-stored = Gespeicherte Ergebnisse
app-stored-help = Die Ergebnisse bleiben auf diesem Computer, damit eine unveränderte Datei nicht erneut analysiert wird. Sie enthalten keine Namen.
app-stored-none = Es gibt keine
app-stored-forget = Vergessen ({ $mb } MB)
app-settings-unsaved = Die Einstellungen lassen sich nicht speichern und gelten, bis du die Anwendung schließt: { $error }
app-settings-unreadable = Die gespeicherten Einstellungen konnten nicht gelesen werden, daher gelten die üblichen.
app-about = Über
app-version = Version { $version }
app-licence = Lizenz:
app-disclaimer-evidence = Ein Ergebnis ist ein Anzeichen, kein Beweis. Die Anwendung beschreibt, wie ein Signal aussieht; sie kann nicht wissen, wer eine Datei gemacht hat oder warum. Verlass dich nicht allein auf ein Ergebnis, um einen Menschen oder Verkäufer zu beschuldigen, Geld zurückzufordern oder eine Datei wegzuwerfen.
app-disclaimer = Mit wesentlicher Hilfe von KI-Werkzeugen entwickelt. Die Anwendung kann Fehler enthalten und kommt ohne jede Gewähr: Du nutzt sie auf eigenes Risiko.
app-notices = Sie enthält diese Komponenten und quelloffenen Rust-Bibliotheken, jede unter ihrer eigenen Lizenz:
app-notices-open = Lizenzen der Bibliotheken

heading-figures = Alle Werte

figure-length = Länge
figure-checksum = Prüfsumme
figure-cutoff = Grenzfrequenz
figure-framing = Ausrichtung des Codecs
figure-holes = Löcher in den hohen Frequenzen
figure-wall = Upsampling
figure-bits = Tatsächliche Bits
figure-framing-parts = Auf Ausrichtung des Codecs untersuchte Teile
figure-cutoff-parts = Auf eine Grenzfrequenz untersuchte Teile
figure-dr = Dynamikumfang (DR)
figure-loudness = Lautheit
figure-loudest = Lauteste 3 Sekunden
figure-loudness-range = Lautheitsumfang (LRA)
figure-true-peak = True Peak
figure-sample-peak = Spitze der Samples
figure-plr = Von der Lautheit zur Spitze (PLR)
figure-clipping = Abgeschnittene Spitzen
figure-correlation = Ähnlichkeit der Kanäle (von −1 bis 1)
figure-balance = Linker Kanal gegenüber dem rechten
figure-offset = Welle neben der Mitte
figure-quietest = Leisester Moment
figure-thresholds = Version der Kalibrierung
figure-none = nicht gefunden
figure-not-examined = nicht untersucht

value-checksum-match = stimmt überein
value-checksum-mismatch = stimmt nicht überein
value-checksum-missing = konnte nicht verglichen werden
value-cutoff = { $khz } kHz, fällt um { $db } dB
value-framing = { $codec }, Wert { $score }
value-from = ab { $khz } kHz
value-at = { $value }, bei { $at }
value-clipping = { $count ->
    [one] 1 Stelle, { $longest } Samples lang
   *[other] { $count } Stellen, bis zu { $longest } Samples lang
}
value-of = { $parts } von { $of }

format-bits = { $count } Bit
format-pcm = PCM
format-float = Gleitkomma

## Terms explained. The words are separated by bars.

term-lossy = verlustbehaftete|verlustbehafteten|verlustbehaftetes
term-lossy-help = Verlustbehaftete Formate wie MP3 und AAC werfen einen Teil des Klangs weg, um weniger Platz zu brauchen. Er kommt nicht zurück, wenn die Datei in ein verlustfreies Format umgewandelt wird.
term-dsd = DSD
term-dsd-help = Die Art, wie SACDs Klang speichern: Samples aus einem einzigen Bit, Millionen Mal pro Sekunde. Es wird nach der Umwandlung in gewöhnliche Samples untersucht.
term-upsampling = Upsampling|angehoben
term-upsampling-help = Das Umrechnen von Ton auf eine höhere Abtastrate als die ursprüngliche. Die Datei wächst, und es kommt kein Detail hinzu.
term-traces = Spuren
term-traces-help = Codecs runden den Klang auf ihre eigene Art. Diese Rundung lässt sich noch messen, nachdem die Datei in ein anderes Format umgewandelt wurde.
term-alignment = derselben Ausrichtung
term-alignment-help = Codecs teilen den Klang in gleich lange Blöcke. Ihre Spuren zeigen sich nur, wenn die Datei vom Anfang dieser Blöcke an gelesen wird. Sie immer an derselben Stelle zu finden, ist also kaum Zufall.
term-cutoff = endet abrupt|Grenzfrequenz
term-cutoff-help = Die Frequenz, über der es keinen Klang gibt. Verlustbehaftete Formate schneiden oft die höchsten Töne ab, die am schwersten zu hören sind. Auch manche Aufnahmen werden so gefiltert.
term-khz = kHz
term-khz-help = Tausende Schwingungen pro Sekunde. Je mehr, desto höher der Ton. Junge Menschen hören bis etwa 20 kHz, Erwachsene weniger.
term-checksum = Prüfsumme
term-checksum-help = Eine Zahl, die beim Erstellen der Datei aus dem Ton berechnet wurde. Ändert sich der Ton, stimmt sie nicht mehr.
term-bits = Bits|Bit
term-bits-help = Wie fein jedes Sample gespeichert wird. Eine CD verwendet 16. Mehr davon senken nur ein Rauschen, das schon sehr schwach ist.
term-master = Master|gemastert|Mastering
term-master-help = Die endgültige Fassung einer Aufnahme, von der die Kopien gemacht werden.
term-dynamics = Dynamikumfang
term-dynamics-help = Wie weit die Spitzen über den lautesten Passagen liegen. Ein niedriger klingt dicht und gleichmäßig, ein hoher lässt Schlagzeug und Anschlägen mehr Raum. Keiner ist an sich besser.
term-dr = DR
term-dr-help = Der Dynamikumfang in Dezibel, wie er für viele Alben veröffentlicht wird. Er lässt sich zwischen Ausgaben desselben Albums vergleichen. Eine Schallplatte oder eine gefilterte Kopie kann beim selben Master einen höheren Wert ergeben.
term-lufs = LUFS
term-lufs-help = Die Einheit der Lautheit, wie sie empfunden wird. Näher an null ist lauter. Streamingdienste spielen Musik meist bei etwa −14 ab.
term-lra = LRA
term-lra-help = Lautheitsumfang: wie stark sich die Lautheit im Verlauf des Titels ändert, zwischen leisen und lauten Passagen.
term-dbtp = dBTP
term-dbtp-help = Der höchste Punkt der Welle, sobald sie zu Klang wird, auch zwischen den Samples. Über 0 verzerren manche Geräte.
term-mono = mono
term-mono-help = Derselbe Klang aus beiden Lautsprechern. Viele alte Aufnahmen sind so.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Anzeichen, keine Beweise

# Saving a result.
app-save = Speichern
app-save-track = Bericht zu diesem Titel
app-save-album = Bericht zu seinem Album
app-save-picture = Bild
app-saving = Wird gespeichert…
app-saved = Gespeichert in { $place }
app-not-saved = Speichern war nicht möglich: { $error }

## Nach Gehör vergleichen

app-listen = Nach Gehör vergleichen
app-listen-help = Höre eine Stelle dieses Titels neben einer anderen Fassung. Zwischen beiden ändert sich nur der Klang.
app-listen-start = Stelle ab
app-listen-with = Vergleichen mit
app-listen-mp3 = Sein MP3 mit { $kbps } kbps
app-listen-prepare = Vorbereiten
app-listen-preparing = Wird vorbereitet …
app-listen-free = Höre beide, so oft du möchtest: A ist dieser Titel, B ist { $other }.
app-listen-mp3-name = sein MP3 mit { $kbps } kbps
app-listen-stop = Stopp
app-listen-volume = Lautstärke
app-listen-converted = Beide werden mit { $khz } kHz wiedergegeben. Was eine andere Rate hat, wird umgewandelt.
app-listen-levelled = Der lautere Titel wird auf die Lautstärke des anderen gesenkt.
app-listen-start-test = Blindtest starten
app-listen-change = Etwas anderes wählen
app-listen-test-help = In jeder Runde ist X zufällig A oder B. Sag, was es ist. Das Ergebnis erfährst du am Ende.
app-listen-round = Runde { $n } von { $rounds }
app-listen-x-is-a = X ist A
app-listen-x-is-b = X ist B
app-listen-leave = Test abbrechen
app-listen-score = Du lagst { $right } von { $rounds } Mal richtig.
app-listen-chance = Wer rät, schneidet in { $percent } % der Fälle genauso gut oder besser ab.
app-listen-told = Du unterscheidest die beiden an dieser Stelle und mit dieser Anlage.
app-listen-maybe = Wahrscheinlich unterscheidest du die beiden. Ein weiterer Test würde es sicherer machen.
app-listen-not = Das zeigt nicht, dass du die beiden unterscheidest. Es beweist aber auch nicht, dass nichts zu hören ist.
app-listen-again = Noch ein Test
app-listen-lost = Das Audiogerät antwortet nicht mehr.
listen-error-channels = Nur Titel mit einem oder zwei Kanälen lassen sich vergleichen.
listen-error-short = Die Stelle ist kürzer als eine Sekunde.
listen-error-silence = An dieser Stelle ist Stille. Wähle eine andere.
listen-error-rate = Nur Titel mit 32, 44,1 oder 48 kHz lassen sich mit ihrem MP3 vergleichen. Vergleiche ihn mit einem anderen Titel.
listen-error-strange = Eine der Dateien gibt eine Abtastrate an oder enthält einen Pegel, den kein Ton hat.
listen-error-crashed = Die beiden Klänge konnten wegen eines Fehlers der Anwendung nicht vorbereitet werden.
listen-error-different = Die beiden scheinen nicht dieselbe Aufnahme zu sein, oder sie beginnen mehr als zwei Sekunden versetzt.
listen-error-encoder = Das MP3 konnte nicht erstellt werden: { $error }
listen-error-no-device = Es gibt kein Audiogerät.
listen-error-device = Das Audiogerät funktioniert nicht: { $error }
