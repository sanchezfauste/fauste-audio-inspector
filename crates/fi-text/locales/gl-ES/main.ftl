# Fauste Audio Inspector, Galego.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Danado
headline-lossy = Orixe con perda case seguro
headline-upsampled = Sobremostraxe case segura
headline-suspicious = Sospeitoso
headline-not-assessed = Non avaliado
headline-no-indications = Sen indicios

integrity-intact = Íntegro
integrity-damaged = Danado
integrity-cannot-be-verified = Non se pode verificar

## What was found, in a sentence

summary-damaged = O ficheiro está danado: falta parte do audio ou non é o que se codificou.
summary-lossy-almost-certain = É moi probable que este audio se fixese a partir dun ficheiro con perda ({ $codec }).
summary-lossy-suspicious = Algo neste audio é típico dos ficheiros con perda, pero tamén ten explicacións inocentes.
summary-lossy-clean = A comprobación da orixe con perda non atopou nada raro.
summary-lossy-format = Este ficheiro está nun formato con perda, así que non hai que buscarlle unha orixe con perda.
summary-upsampled-almost-certain = É moi probable que este audio se fixese a { $source } kHz e se subise despois a { $rate } kHz.
summary-upsampled-suspicious = Pode que este audio se fixese a { $source } kHz e se subise despois a { $rate } kHz.
summary-dsd-from-pcm = Pode que este audio se fixese a { $source } kHz e se convertese despois a DSD.
summary-padded = Só { $used } dos seus { $stated } bits levan información.
summary-no-indications = As comprobacións non atoparon nada raro. Iso non demostra de onde vén o audio.
summary-not-assessed-lossy = Non se puido comprobar se ten unha orixe con perda: { $reason }
summary-not-assessed-upsampled = Non se puido comprobar a sobremostraxe: { $reason }

reason-unknown-format = non se sabe se este formato é sen perda.
reason-too-short = a pista é curta de máis.
reason-too-quiet = a pista está en silencio ou case.
reason-no-high-sound = ten moi pouco son nas frecuencias altas que se examinan.
reason-repeating = o seu son repítese con tanta exactitude que o azar parecería un indicio.
reason-too-damaged = hai moi pouco audio seguido sen danos.
reason-rate-not-covered = a comprobación non cobre esta frecuencia de mostraxe.
reason-rate-too-low = non é habitual subir nada máis baixo a esta frecuencia de mostraxe.

## Evidence

evidence-cutoff = O son remata en seco en { $khz } kHz.
evidence-framing = Hai rastros como os da codificación { $codec }, todos co mesmo aliñamento.
evidence-framing-certain = Hai rastros de codificación { $codec }, todos co mesmo aliñamento.
evidence-holes = As frecuencias altas, desde { $khz } kHz, apáganse e acéndense por bloques.
evidence-wall-empty = O son detense onde remata o dunha gravación a { $source } kHz, e por riba non hai nada.
evidence-wall = O son detense onde remata o dunha gravación a { $source } kHz, aínda que por riba queda algo.
evidence-dsd-wall = O son detense onde remata o dunha gravación a { $source } kHz. Por riba hai, como moito, o ruído propio do DSD.
evidence-padded = { $unused ->
    [one] O bit máis baixo de cada mostra é cero.
   *[other] Os { $unused } bits máis baixos de cada mostra son cero.
}
evidence-gap = Falta audio entre { $from } e { $to }.
evidence-gap-short = Faltan { $ms } ms de audio en { $at }.
evidence-corrupt = Hai datos danados en { $at }.
evidence-truncated = O ficheiro remata antes de tempo: hai { $decoded } de { $expected }.
evidence-truncated-short = O ficheiro remata antes de tempo: faltan os últimos { $ms } ms.
evidence-incomplete = O ficheiro debería durar { $expected }, pero só se puideron ler { $decoded }.
evidence-incomplete-short = Non se puideron ler os últimos { $ms } ms do ficheiro.
evidence-non-finite = { $count ->
    [one] Unha mostra non é un número válido, en { $at }.
   *[other] { $count } mostras non son números válidos, a primeira en { $at }.
}
evidence-checksum = O audio non é o que se codificou: a suma de verificación non coincide.
evidence-more-faults = { $count ->
    [one] Hai un fallo máis.
   *[other] Hai { $count } fallos máis.
}

share-throughout = Atopado en { $parts } das { $of } partes analizadas ({ $percent } %), ao longo de toda a pista.
share-between = Atopado en { $parts } das { $of } partes analizadas ({ $percent } %), entre { $from } e { $to }.

## What else could explain it

alternative-cutoff = A gravación filtrouse ao masterizala, ou vén dunha fonte antiga ou de radio.
alternative-framing = A propia discográfica publicouna a partir dun máster con perda, ou usou unha mostra con perda na mestura.
alternative-holes = Usouse unha porta de ruído ou unha forte redución de ruído, ou a música é sintética e moi espazada.
alternative-wall = Gravouse ou masterizouse á frecuencia máis baixa, ou non ten son en frecuencias tan altas.
alternative-dsd-wall = A propia discográfica fixo así moitos SACD, a partir do seu máster dixital. Non é un defecto: o disco contén o que tiña o máster.
alternative-padded-16 = Entregouse un máster de 16 bits nun ficheiro máis grande. O son é o mesmo.
alternative-padded = Gravouse ou procesouse con { $used } bits e gardouse en { $stated }. O son é o mesmo.
alternative-damaged = A descarga ou a copia interrompeuse, ou o disco ten erros.

## What you can do

advice-compare = Compárao con outra edición ou cunha extracción do disco.
advice-ask = Se o mercaches, pregunta na tenda de onde vén o seu máster.
advice-original-rate = Se é así, non cómpre substituílo: contén o mesmo ca un ficheiro á frecuencia máis baixa, ocupando máis.
advice-again = Volve descargar ou copiar o ficheiro, e conserva este ata comprobar o novo.
advice-nothing = Non hai que facer nada.
advice-other-check = A súa orixe aínda se pode comprobar doutras maneiras, como comparándoo con outra edición.

## What the result cannot rule out

limit-high-bitrate-lossy = Os ficheiros con perda de alta calidade poden deixar moi poucos rastros para notalos.
limit-resampled-lossy = Un cambio de frecuencia de mostraxe borra a maioría dos rastros dun ficheiro con perda.
limit-not-covered-codecs = Non hai unha comprobación específica para algúns códecs, como Opus.
limit-framing-not-covered = Por riba de 48 kHz non se buscan rastros de códecs, só un corte.
limit-hidden-padding = Un cambio de volume ou un ruído engadido poden agochar que un ficheiro tiña menos bits.
limit-gentle-upsampling = Non se nota a sobremostraxe cun filtro suave, nin a dunha fonte sen frecuencias altas.
limit-dsd-noise = Todo DSD ten ruído por riba do que se oe: desde uns 25 kHz en DSD64, e máis arriba nos demais. Non é un defecto, pero pode agochar que máis hai.
limit-dsd-source = Non se nota o DSD feito a partir dunha gravación dixital de alta frecuencia de mostraxe, ou cun filtro suave.
limit-coverage = Puidéronse examinar { $parts } das { $of } partes da pista.
limit-intact = Íntegro só significa que o ficheiro contén o que se codificou nel, viñese de onde viñese.
limit-cannot-be-verified = O ficheiro non leva unha suma de verificación do seu audio, así que non se pode descartar un pequeno cambio. A maioría dos formatos non a teñen.

## How reliable the result is

calibration-lossy = { $count ->
    [0] En probas con { $tracks } pistas xenuínas de { $albums } álbums, ningunha deu este resultado.
   *[other] En probas con { $tracks } pistas xenuínas de { $albums } álbums, { $count } deron este resultado.
}
calibration-one-artist = Todas eran dun só artista. Non se probou outra música, e podería comportarse doutra maneira.
calibration-filtered = Pero ao aplicarlles un filtro abrupto en 20 kHz a esas mesmas pistas, todas o deron.
calibration-other-format = Non se probaron gravacións xenuínas coma esta: todas eran a 44,1 kHz e 16 bits.
calibration-upsampled = A comprobación da sobremostraxe non se probou con gravacións xenuínas de alta resolución.

## Files that could not be analysed

error-io = Non se puido ler o ficheiro: { $error }
error-unsupported = O formato non é compatible.
error-stereo-flac-32 = O FLAC estéreo de 32 bits aínda non é compatible.
error-hybrid-wavpack = O WavPack con perda, ou con ficheiro de corrección, non é compatible.
error-multichannel-wavpack = O WavPack de máis de dúas canles non é compatible.
error-dsd-wavpack = O DSD dentro de WavPack non é compatible.
error-float-monkeys-audio = Monkey's Audio con mostras en coma flotante non é compatible.
error-compressed-dsd = O DSD comprimido con DST non é compatible.
error-multichannel-opus = O Opus de máis de dúas canles non é compatible.
error-no-audio = O ficheiro non ten audio.
error-malformed = O ficheiro está mal formado: { $error }
error-crashed = Non se puido analizar o ficheiro por un erro da aplicación.
error-changed = O ficheiro cambiou desde que se analizou. Analízao de novo.
error-no-window =
    Non se puido abrir a xanela: { $error }
    Precisa un controlador gráfico con OpenGL 2 ou posterior, que falta nalgunhas máquinas virtuais e escritorios remotos. A orde fauste-inspect funciona sen el.

## Headings of the explanation

heading-why = Por que?
heading-alternatives = Que máis o podería explicar?
heading-advice = Que podo facer?
heading-limits = Que non pode descartar isto
heading-calibration = Ata que punto é fiable?

## Worth a listen: what may be damage in the sound itself

heading-listen = Merece unha escoita
heading-album = O seu álbum
summary-worth-a-listen = Non se atopou nada raro sobre a orixe do audio, pero hai algo que merece unha escoita.
listen-dropouts = { $count ->
    [one] O son cae no silencio total un instante en { $times }. Pode ser un salto dunha mala copia ou parte da música.
   *[other] O son cae no silencio total un instante { $count } veces: { $times }. Poden ser saltos dunha mala copia ou parte da música.
}
listen-dropouts-habit = O son cae no silencio total un instante { $count } veces. Tantas adoitan ser parte da música.
listen-stuck = { $count ->
    [one] A onda queda quieta un instante en { $times }. Pode ser un erro dunha copia ou parte da música.
   *[other] A onda queda quieta un instante { $count } veces: { $times }. Poden ser erros dunha copia ou parte da música.
}
listen-stuck-habit = A onda queda quieta un instante { $count } veces. Tantas adoitan ser parte da música.
listen-clicks = { $count ->
    [one] Pode haber un clic en { $times }: unha soa mostra está fóra de sitio.
   *[other] Pode haber { $count } clics: { $times }. En cada un, unha soa mostra está fóra de sitio.
}
listen-clicks-habit = Hai { $count } mostras soltas fóra de sitio. Tantas adoitan ser parte da música, ou vir dun disco de vinilo.

## How a track was mastered

heading-mastering = Como está masterizado?
mastering-silent = A pista está en silencio, así que non hai nada que medir.
mastering-too-short = A pista é curta de máis, ou ten moi pouco son, para medir o seu rango dinámico.
mastering-pushed = Os seus picos destacan pouco sobre o resto do son: soa forte, cun rango dinámico baixo. É habitual na música forzada para que soe forte.
mastering-narrow = Os seus picos destacan pouco sobre o resto do son: ten un rango dinámico baixo. Tamén son así os sons sostidos, como os dun órgano.
mastering-moderate = Os seus picos destacan algo sobre o resto do son: ten un rango dinámico medio.
mastering-wide = Os seus picos destacan moito sobre o resto do son: ten un rango dinámico alto. É habitual cando non se forzou o volume.
mastering-clipped = { $count ->
    [one] O cumio da onda está recortado nun sitio, en { $at }. Pode oírse como aspereza, ou ser a propósito.
   *[other] Os cumios da onda están recortados en { $count } sitios, o primeiro en { $at }. Pode oírse como aspereza, ou ser a propósito.
}
mastering-over-limit = Entre as súas mostras, a onda pasa do límite en { $db } dB, en { $at }. Algúns equipos distorsionan aí.
mastering-samples-over-limit = A onda pasa do límite en { $db } dB, en { $at }. Algúns equipos distorsionan aí.
mastering-mono = As dúas canles son idénticas: é mono, gardado como estéreo.
mastering-silent-left = A canle esquerda está en silencio todo o tempo.
mastering-silent-right = A canle dereita está en silencio todo o tempo.
mastering-quieter-left = A canle esquerda soa { $db } dB máis baixa ca a dereita de media.
mastering-quieter-right = A canle dereita soa { $db } dB máis baixa ca a esquerda de media.
mastering-opposite = As canles anúlanse en parte: pode soar oco en estéreo e perder moito en mono.
mastering-offset = A onda está descentrada un { $percent } % da escala. Non se oe, pero deixa menos marxe para os picos.
album-mastering = O rango dinámico do conxunto é DR { $dr }. As súas pistas van de { $low } a { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Coincide co que se rexistrou
album-matches-note = O audio non cambiou desde aquela extracción. Isto non di se a extracción era boa nin como se fixo o disco.
album-matches-line = { $count ->
    [one] { $paper }: o audio da súa única pista é exactamente o que rexistra.
   *[other] { $paper }: o audio das súas { $count } pistas é exactamente o que rexistra.
}
album-matches-in-part = Coincide en parte
album-matches-part-line = { $paper }: o audio de { $count } das súas { $total } pistas é exactamente o que rexistra.
album-others = Tamén rexistra que outras { $count } extraccións eran iguais.
album-files-match-line = { $count ->
    [one] { $paper }: o único ficheiro que nomea é exactamente o que rexistra.
   *[other] { $paper }: os { $count } ficheiros que nomea son exactamente os que rexistra.
}
album-differs = Non coincide co que se rexistrou
album-differs-note = Tamén o explican un ficheiro danado, un cambio de volume, un silencio recortado, outra edición do disco ou un rexistro traído doutra copia.
album-differs-line = { $paper }: o audio non é o que rexistra en: { $tracks }.
album-differs-rest = { $count ->
    [one] Noutra pista si.
   *[other] Noutras { $count } si.
}
album-other-audio-line = { $paper } fala doutro audio: ningunha pista de aquí é o que rexistra.
album-not-found-line = { $paper }: ningunha das pistas que se puideron comparar é unha das que rexistra. Non hai tantas como di, ou algunhas non se puideron ler, así que non demostra nada.
album-disc-differs-line = { $paper }: só ten unha suma para todo o disco, e non é a destes ficheiros xuntos. Abondan unhas pausas gardadas doutra maneira, así que non demostra nada.
album-files-differ = Ficheiros cambiados desde entón
album-files-differ-note = Abonda con editar as etiquetas dun ficheiro para cambialo. Iso non significa que cambiase o seu son.
album-files-differ-line = { $paper }: estes ficheiros non son exactamente os que rexistra: { $tracks }.
album-nothing = Nada que comparar
album-nothing-line = { $paper }: aquí non hai nada que se poida comparar con el. Os rexistros de extracción só falan de audio con calidade de CD.
album-nothing-files-line = { $paper }: non se puido comparar con el ningún dos ficheiros de aquí.
album-paper-too-large = Non se leu { $paper }: é grande de máis.
album-paper-unreadable = Non se puido ler { $paper }.
album-missing = { $count ->
    [one] { $paper } tamén fala dunha pista que non está aquí: { $tracks }.
   *[other] { $paper } tamén fala de { $count } pistas que non están aquí: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } tamén nomea un ficheiro que non está aquí.
   *[other] { $paper } tamén nomea { $count } ficheiros que non están aquí.
}
album-ends-unknown = AccurateRip deixa fóra os primeiros e os últimos momentos dun disco (unha quinceava parte de segundo), e { $paper } non os confirma en: { $tracks }.
album-extra = { $paper } non di nada de: { $tracks }.
album-not-compared = Non se puideron comparar con { $paper }: { $tracks }.
album-cut = Merece unha escoita
album-cut-at-end = O son detense de súpeto ao final de: { $tracks }. Poden estar incompletas, ou rematar así a propósito.
album-not-alike = Non son todas iguais
album-odd-format = Non teñen o formato das demais: { $tracks }.
album-odd-rate = Non teñen a frecuencia de mostraxe das demais: { $tracks }.
album-odd-bits = Non teñen os bits das demais: { $tracks }.
album-odd-lossy = A comprobación da orixe con perda non deu o resultado das demais en: { $tracks }.

## Command line

cli-about = Examina ficheiros de audio e explica o que mostra o seu son. Os ficheiros só se len, e nada sae deste ordenador.
cli-paths = Ficheiros, ou cartafoles con todo o seu contido
cli-why = Explicar cada resultado por completo
cli-lang = Idioma dos resultados: { $languages }
cli-jobs = Ficheiros que se analizan á vez
cli-help = Mostrar esta axuda
cli-version = Mostrar a versión
cli-exit-codes = Código de saída: 0 se non se atopou nada ou un ficheiro non se puido avaliar, 1 se un ficheiro é sospeitoso ou está danado, ou o seu audio non é o que consta nun rexistro de extracción, 2 se algún non se puido analizar.
cli-no-audio = Aquí non hai ficheiros de audio.
cli-unknown-language = Non hai o idioma { $tag }. Son estes: { $languages }
cli-folder = Cartafol { $name }
cli-not-analysed = Non analizado

## The window

app-add-files = Engadir ficheiros
app-add-folder = Engadir cartafol
app-cancel = Cancelar
app-clear = Baleirar a lista
app-again = Volver analizar
app-remove = Quitar da lista
app-remove-help = O ficheiro non se toca.
app-progress = { $done } de { $all }
app-listing = Lendo cartafoles…
app-empty-title = Solta aquí un álbum ou uns ficheiros
app-empty-text = Examínanse neste ordenador e nunca se modifican.
app-drop = Solta para engadir
app-choose = Escolle unha pista para ver o seu resultado.
app-show = Mostrar
app-show-help = Mostralo no espectrograma
app-waiting = En espera
app-waiting-text = Este ficheiro agarda para analizarse, ou estase a analizar agora.
app-cancelled = Cancelado
app-cancelled-text = Cancelouse a súa análise. Engádeo outra vez para analizalo.
app-audio-files = Ficheiros de audio
app-integrity = Integridade: { $result }
app-integrity-kept = Integridade: { $result }, a última vez que se leu

app-channels = Canles
app-channel-mean = Todas as canles
app-channel = Canle { $n }
app-zoom-in = Ampliar o tempo
app-zoom-out = Reducir o tempo
app-zoom-in-hz = Ampliar a frecuencia
app-zoom-out-hz = Reducir a frecuencia
app-zoom-reset = Mostralo todo
app-spectrogram = Espectrograma
app-spectrogram-help = O tempo de esquerda a dereita, a frecuencia de abaixo arriba; canto máis claro, máis forte. A roda amplía o tempo, Ctrl e a roda amplían a frecuencia, e arrastrar move. Co teclado: + e − para o tempo, Re Páx e Av Páx para a frecuencia, as frechas para mover e 0 para velo todo.
app-spectrogram-working = Calculando o espectrograma…
app-spectrogram-closer-failed = O espectrograma non se pode mostrar máis de preto: { $error }
app-spectrogram-crashed = houbo un erro na aplicación.
app-spectrogram-failed = Non se pode mostrar o espectrograma: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Sonoridade
app-loudness-picture = Sonoridade ao longo da pista, entre { $low } e { $high } LUFS
app-spectrum = Espectro medio
app-spectrum-picture = Espectro medio, con máis son arredor de { $hz }
app-picture-nothing = Non hai nada que debuxar: a pista está en silencio ou é curta de máis, ou o seu formato non se pode medir.
app-whole-track = Toda a pista

app-close = Pechar
app-settings = Axustes
app-language = Idioma
app-language-system = O do sistema
app-threads = Ficheiros que se analizan á vez
app-threads-automatic = Automático
app-threads-help = Menos ficheiros á vez deixan o ordenador máis libre para outras cousas. O cambio vale para os ficheiros que engadas despois.
app-range-low = Espectrograma, nivel máis escuro
app-range-high = Espectrograma, nivel máis claro
app-find = Buscar por nome
app-show-what = Que mostrar
app-show-all = Todo ({ $n })
app-show-attention = Require atención ({ $n })
app-show-listen = Merece unha escoita ({ $n })
app-show-not-assessed = Non avaliado ({ $n })
app-nothing-found = Non coincide ningunha pista.
app-keep-list = Conservar a lista para a próxima vez
app-keep-list-help = A lista gárdase neste ordenador, coas rutas do que engadiches. Os seus cartafoles lense de novo cada vez.
app-stored = Resultados gardados
app-stored-help = Os resultados gárdanse neste ordenador para non volver analizar un ficheiro que non cambiou. Non conteñen nomes.
app-stored-none = Non hai ningún
app-stored-forget = Esquecelos ({ $mb } MB)
app-settings-unsaved = Non se poden gardar os axustes, e durarán ata que peches a aplicación: { $error }
app-settings-unreadable = Non se puideron ler os axustes gardados, así que se usan os habituais.
app-about = Acerca de
app-version = Versión { $version }
app-licence = Licenza:
app-disclaimer-evidence = Un resultado é un indicio, non unha proba. A aplicación describe como é un sinal; non pode saber quen fixo un ficheiro nin por que. Non te bases só nun resultado para acusar unha persoa ou un vendedor, pedir un reembolso ou tirar un ficheiro.
app-disclaimer = Desenvolvido con moita axuda de ferramentas de IA. Pode conter erros e non ten ningunha garantía: úsalo baixo a túa responsabilidade.
app-notices = Inclúe estes compoñentes e bibliotecas de Rust de código aberto, cada un coa súa licenza:
app-notices-open = Licenzas das bibliotecas

heading-figures = Todas as cifras

figure-length = Duración
figure-checksum = Suma de verificación
figure-cutoff = Frecuencia de corte
figure-framing = Aliñamento do códec
figure-holes = Ocos nas frecuencias altas
figure-wall = Sobremostraxe
figure-bits = Bits efectivos
figure-framing-parts = Partes examinadas para o aliñamento do códec
figure-cutoff-parts = Partes examinadas para o corte
figure-dr = Rango dinámico (DR)
figure-loudness = Sonoridade
figure-loudest = Os 3 segundos máis fortes
figure-loudness-range = Rango de sonoridade (LRA)
figure-true-peak = Pico real
figure-sample-peak = Pico das mostras
figure-plr = Da sonoridade ao pico (PLR)
figure-clipping = Picos recortados
figure-correlation = Semellanza das canles (de −1 a 1)
figure-balance = Canle esquerda respecto da dereita
figure-offset = Onda descentrada
figure-quietest = Momento máis baixo
figure-thresholds = Versión da calibración
figure-none = non atopado
figure-not-examined = non examinado

value-checksum-match = coincide
value-checksum-mismatch = non coincide
value-checksum-missing = non se puido comparar
value-cutoff = { $khz } kHz, cae { $db } dB
value-framing = { $codec }, puntuación { $score }
value-from = desde { $khz } kHz
value-at = { $value }, en { $at }
value-clipping = { $count ->
    [one] 1 sitio, de { $longest } mostras
   *[other] { $count } sitios, de ata { $longest } mostras
}
value-of = { $parts } de { $of }

format-bits = { $count } bits
format-pcm = PCM
format-float = coma flotante

## Terms explained. The words are separated by bars.

term-lossy = con perda
term-lossy-help = Os formatos con perda, como MP3 e AAC, tiran parte do son para ocupar menos. Non volve cando o ficheiro se converte a un formato sen perda.
term-dsd = DSD
term-dsd-help = A maneira en que os discos SACD gardan o son: mostras dun só bit, millóns de veces por segundo. Examínase despois de convertelo a mostras normais.
term-upsampling = sobremostraxe|se subise
term-upsampling-help = Cambiar o audio a unha frecuencia de mostraxe máis alta ca a que tiña. O ficheiro medra e non se gaña ningún detalle.
term-traces = rastros
term-traces-help = Os códecs redondean o son dunha maneira propia. Ese redondeo aínda se pode medir despois de converter o ficheiro a outro formato.
term-alignment = mesmo aliñamento
term-alignment-help = Os códecs cortan o son en bloques iguais. Os seus rastros só se ven ao ler o ficheiro desde onde comezan eses bloques, así que atopalos sempre no mesmo sitio dificilmente é casualidade.
term-cutoff = remata en seco|corte
term-cutoff-help = A frecuencia por riba da cal non hai son. Os formatos con perda adoitan cortar os sons máis agudos, que son os máis difíciles de oír. Algunhas gravacións tamén se filtran así.
term-khz = kHz
term-khz-help = Miles de vibracións por segundo. Cantas máis, máis agudo é o son. A xente nova oe ata uns 20 kHz, e os adultos menos.
term-checksum = suma de verificación
term-checksum-help = Un número calculado a partir do audio cando se fixo o ficheiro. Se o audio cambia, xa non coincide.
term-bits = bits
term-bits-help = Con que finura se garda cada mostra. Un CD usa 16. Ter máis só baixa un ruído que xa é moi feble.
term-master = máster|masterizala|masterizouse
term-master-help = A versión final dunha gravación, a partir da que se fan as copias.
term-dynamics = rango dinámico
term-dynamics-help = Canto sobresaen os picos das pasaxes máis fortes. Un baixo soa denso e uniforme; un alto deixa máis espazo á percusión e aos ataques. Ningún é mellor por si só.
term-dr = DR
term-dr-help = Rango dinámico en decibelios, como se publica de moitos álbums. Pódese comparar entre edicións do mesmo álbum. Un vinilo ou unha copia filtrada poden dar unha cifra máis alta co mesmo máster.
term-lufs = LUFS
term-lufs-help = A unidade da sonoridade tal como se percibe. Máis preto de cero é máis forte. Os servizos de música en liña adoitan reproducir arredor de −14.
term-lra = LRA
term-lra-help = Rango de sonoridade: canto cambia a sonoridade ao longo da pista, entre as pasaxes baixas e as fortes.
term-dbtp = dBTP
term-dbtp-help = O punto máis alto da onda unha vez convertida en son, tamén entre mostras. Por riba de 0, algúns equipos distorsionan.
term-mono = mono
term-mono-help = O mesmo son nos dous altofalantes. Moitas gravacións antigas son así.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Indicios, non probas

# Saving a result.
app-save = Gardar
app-save-track = Informe desta pista
app-save-album = Informe do seu álbum
app-save-picture = Imaxe
app-saving = Gardando…
app-saved = Gardado en { $place }
app-not-saved = Non se puido gardar: { $error }

## Comparar de oído

app-listen = Comparar de oído
app-listen-help = Escoita unha pasaxe desta pista xunto a outra versión. Entre as dúas só cambia o son.
app-listen-start = Pasaxe desde
app-listen-with = Comparar con
app-listen-mp3 = O seu MP3 a { $kbps } kbps
app-listen-prepare = Preparar
app-listen-preparing = Preparando…
app-listen-free = Escóitaas cantas veces queiras: A é esta pista e B é { $other }.
app-listen-mp3-name = o seu MP3 a { $kbps } kbps
app-listen-stop = Parar
app-listen-volume = Volume
app-listen-converted = As dúas óense a { $khz } kHz. O que ten outra frecuencia convértese.
app-listen-levelled = A de máis volume báixase ata igualar a outra.
app-listen-start-test = Comezar a proba a cegas
app-listen-change = Escoller outra cousa
app-listen-test-help = En cada rolda, X é A ou B ao chou. Di cal das dúas. Ao final saberás como foi.
app-listen-round = Rolda { $n } de { $rounds }
app-listen-x-is-a = X é A
app-listen-x-is-b = X é B
app-listen-leave = Deixar a proba
app-listen-score = Acertaches { $right } de { $rounds }.
app-listen-chance = Quen responde ao chou faino igual de ben ou mellor o { $percent } % das veces.
app-listen-told = Distíngueas nesta pasaxe e con este equipo.
app-listen-maybe = Probablemente as distingues. Outra proba faríao máis seguro.
app-listen-not = Isto non mostra que as distingas. Tampouco demostra que non haxa nada que oír.
app-listen-again = Outra proba
app-listen-lost = O dispositivo de son deixou de responder.
listen-error-channels = Só se poden comparar pistas dunha ou dúas canles.
listen-error-short = A pasaxe dura menos dun segundo.
listen-error-silence = A pasaxe está en silencio. Escolle outra.
listen-error-rate = Só as pistas a 32, 44,1 ou 48 kHz se poden comparar co seu MP3. Compáraa con outra pista.
listen-error-strange = Un dos ficheiros declara unha frecuencia de mostraxe, ou contén un nivel, que ningún son ten.
listen-error-crashed = Non se puideron preparar os dous sons por un erro da aplicación.
listen-error-different = Non parecen a mesma gravación, ou comezan con máis de dous segundos de diferenza.
listen-error-encoder = Non se puido facer o MP3: { $error }
listen-error-no-device = Non hai ningún dispositivo de son.
listen-error-device = O dispositivo de son non funciona: { $error }
