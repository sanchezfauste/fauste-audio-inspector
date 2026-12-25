# Fauste Audio Inspector, español.

decimal-separator = ,

## The one result of a track

headline-damaged = Dañado
headline-lossy = Origen con pérdida casi seguro
headline-upsampled = Sobremuestreo casi seguro
headline-suspicious = Sospechoso
headline-not-assessed = No evaluado
headline-no-indications = Sin indicios

integrity-intact = Íntegro
integrity-damaged = Dañado
integrity-cannot-be-verified = No se puede verificar

## What was found, in a sentence

summary-damaged = El archivo está dañado: falta parte del audio o no es lo que se codificó.
summary-lossy-almost-certain = Es muy probable que este audio se hiciera a partir de un archivo con pérdida ({ $codec }).
summary-lossy-suspicious = Algo en este audio es típico de los archivos con pérdida, pero también tiene explicaciones inocentes.
summary-lossy-clean = La comprobación del origen con pérdida no ha encontrado nada raro.
summary-lossy-format = Este archivo usa un formato con pérdida, así que no hay que buscarle un origen con pérdida.
summary-upsampled-almost-certain = Es muy probable que este audio se hiciera a { $source } kHz y se subiera después a { $rate } kHz.
summary-upsampled-suspicious = Puede que este audio se hiciera a { $source } kHz y se subiera después a { $rate } kHz.
summary-dsd-from-pcm = Puede que este audio se hiciera a { $source } kHz y se convirtiera después a DSD.
summary-padded = Solo { $used } de sus { $stated } bits llevan información.
summary-no-indications = Las comprobaciones no han encontrado nada raro. Eso no demuestra de dónde viene el audio.
summary-not-assessed-lossy = No se ha podido comprobar si tiene un origen con pérdida: { $reason }
summary-not-assessed-upsampled = No se ha podido comprobar el sobremuestreo: { $reason }

reason-unknown-format = no se sabe si este formato es sin pérdida.
reason-too-short = la pista es demasiado corta.
reason-too-quiet = la pista está en silencio o casi.
reason-no-high-sound = tiene muy poco sonido en las frecuencias altas que se examinan.
reason-repeating = su sonido se repite con tanta exactitud que la casualidad parecería una prueba.
reason-too-damaged = hay muy poco audio seguido sin daños.
reason-rate-not-covered = la comprobación no cubre esta frecuencia de muestreo.
reason-rate-too-low = no es habitual subir audio de una frecuencia menor a esta.

## Evidence

evidence-cutoff = El sonido se corta de golpe en { $khz } kHz.
evidence-framing = Hay huellas como las de la codificación { $codec }, todas con la misma alineación.
evidence-framing-certain = Hay huellas de la codificación { $codec }, todas con la misma alineación.
evidence-holes = Las frecuencias altas, desde { $khz } kHz, se apagan y se encienden por bloques.
evidence-wall-empty = El sonido se corta donde acaba el de una grabación a { $source } kHz, y por encima no hay nada.
evidence-wall = El sonido se corta donde acaba el de una grabación a { $source } kHz, aunque por encima queda algo.
evidence-dsd-wall = El sonido se detiene donde acaba el de una grabación a { $source } kHz. Por encima solo hay, como mucho, el ruido propio del DSD.
evidence-padded = { $unused ->
    [one] El bit más bajo de todas las muestras es cero.
   *[other] Los { $unused } bits más bajos de todas las muestras son cero.
}
evidence-gap = Falta audio entre { $from } y { $to }.
evidence-gap-short = Faltan { $ms } ms de audio en { $at }.
evidence-corrupt = Hay datos dañados en { $at }.
evidence-truncated = El archivo acaba antes de tiempo: están { $decoded } de { $expected }.
evidence-truncated-short = El archivo acaba antes de tiempo: faltan los últimos { $ms } ms.
evidence-incomplete = El archivo debería durar { $expected }, pero solo se han podido leer { $decoded }.
evidence-incomplete-short = No se han podido leer los últimos { $ms } ms del archivo.
evidence-non-finite = { $count ->
    [one] Una muestra no es un número válido, en { $at }.
   *[other] { $count } muestras no son números válidos, la primera en { $at }.
}
evidence-checksum = El audio no es el que se codificó: su suma de verificación no coincide.
evidence-more-faults = { $count ->
    [one] Hay un fallo más.
   *[other] Hay { $count } fallos más.
}

share-throughout = Detectado en { $parts } de las { $of } partes analizadas ({ $percent } %), en toda la pista.
share-between = Detectado en { $parts } de las { $of } partes analizadas ({ $percent } %), entre { $from } y { $to }.

## What else could explain it

alternative-cutoff = La grabación se filtró al masterizarla, o viene de una fuente antigua o de radio.
alternative-framing = La propia discográfica la publicó a partir de un máster con pérdida, o usó un fragmento con pérdida en la mezcla.
alternative-holes = Se usó una puerta de ruido o una reducción de ruido fuerte, o la música es sintética y muy escasa.
alternative-wall = Se grabó o se masterizó a la frecuencia menor, o no tiene sonido en frecuencias tan altas.
alternative-dsd-wall = Muchos SACD los hizo así la propia discográfica, desde su máster digital. No es un defecto: el disco contiene lo que tenía el máster.
alternative-padded-16 = Un máster de 16 bits se entregó en un archivo mayor. El sonido es el mismo.
alternative-padded = Se grabó o se procesó con { $used } bits y se guardó en { $stated }. El sonido es el mismo.
alternative-damaged = La descarga o la copia se interrumpió, o el disco tiene errores.

## What you can do

advice-compare = Compáralo con otra edición o con una copia extraída del disco.
advice-ask = Si lo has comprado, pregunta a la tienda de dónde viene su máster.
advice-original-rate = Si es así, no hace falta sustituirlo: contiene lo mismo que un archivo a la frecuencia menor, pero ocupa más.
advice-again = Descarga o copia el archivo otra vez, y conserva este hasta comprobar el nuevo.
advice-nothing = No hace falta hacer nada.
advice-other-check = Su origen se puede comprobar de otras maneras, por ejemplo comparándolo con otra edición.

## What the result cannot rule out

limit-high-bitrate-lossy = Los archivos con pérdida de alta calidad pueden dejar muy pocas huellas.
limit-resampled-lossy = Un cambio de frecuencia de muestreo borra casi todas las huellas de un archivo con pérdida.
limit-not-covered-codecs = No hay una comprobación específica para algunos códecs, como Opus.
limit-framing-not-covered = Por encima de 48 kHz no se buscan huellas de códecs, solo cortes de frecuencia.
limit-hidden-padding = Un cambio de volumen o el ruido añadido pueden ocultar que un archivo tenía menos bits.
limit-gentle-upsampling = No se detecta el sobremuestreo con un filtro suave, ni el de una fuente sin frecuencias altas.
limit-dsd-noise = Todo DSD tiene un ruido por encima de lo audible: desde unos 25 kHz en DSD64 y más arriba en los demás. No es un defecto, pero puede ocultar lo demás que haya ahí.
limit-dsd-source = No se detecta el DSD hecho desde una grabación digital de frecuencia de muestreo alta, ni con un filtro suave.
limit-coverage = Se han podido examinar { $parts } de las { $of } partes de la pista.
limit-intact = Íntegro solo significa que el archivo contiene lo que se codificó, venga de donde venga.
limit-cannot-be-verified = El archivo no lleva una suma de verificación de su audio, así que no se puede descartar un cambio pequeño. La mayoría de los formatos no la tienen.

## How reliable the result is

calibration-lossy = { $count ->
    [0] En las pruebas con { $tracks } pistas auténticas de { $albums } discos, ninguna dio este resultado.
   *[other] En las pruebas con { $tracks } pistas auténticas de { $albums } discos, { $count } dieron este resultado.
}
calibration-one-artist = Todas eran de un mismo artista. Otra música no se ha probado y podría comportarse de otra manera.
calibration-filtered = Pero al aplicar un filtro abrupto a 20 kHz a esas mismas pistas, todas lo dieron.
calibration-other-format = No se han probado grabaciones auténticas como esta: todas eran a 44,1 kHz y 16 bits.
calibration-upsampled = La comprobación del sobremuestreo no se ha probado con grabaciones auténticas de alta resolución.

## Files that could not be analysed

error-io = No se ha podido leer el archivo: { $error }
error-unsupported = El formato no es compatible.
error-stereo-flac-32 = El FLAC estéreo de 32 bits todavía no es compatible.
error-hybrid-wavpack = El WavPack con pérdida, o con archivo de corrección, no es compatible.
error-multichannel-wavpack = El WavPack de más de dos canales no es compatible.
error-dsd-wavpack = El DSD dentro de WavPack no es compatible.
error-float-monkeys-audio = Monkey's Audio con muestras en coma flotante no es compatible.
error-compressed-dsd = El DSD comprimido con DST no es compatible.
error-multichannel-opus = El Opus de más de dos canales no es compatible.
error-no-audio = El archivo no tiene audio.
error-malformed = El archivo está mal formado: { $error }
error-crashed = No se ha podido analizar el archivo por un error de la aplicación.
error-changed = El archivo ha cambiado desde que se analizó. Analízalo de nuevo.
error-no-window =
    No se ha podido abrir la ventana: { $error }
    Necesita un controlador gráfico con OpenGL 2 o posterior, que falta en algunas máquinas virtuales y escritorios remotos. La orden fauste-inspect funciona sin él.

## Headings of the explanation

heading-why = ¿Por qué?
heading-alternatives = ¿Qué más podría explicarlo?
heading-advice = ¿Qué puedo hacer?
heading-limits = Lo que esto no puede descartar
heading-calibration = ¿Cuánto me puedo fiar?

## Worth a listen: what may be damage in the sound itself

heading-listen = Para escuchar
heading-album = Su álbum
summary-worth-a-listen = No se ha encontrado nada raro sobre el origen del audio, pero hay algo que merece una escucha.
listen-dropouts = { $count ->
    [one] El sonido cae al silencio total durante un instante en { $times }. Puede ser un salto de una mala copia o parte de la música.
   *[other] El sonido cae al silencio total durante un instante { $count } veces: { $times }. Pueden ser saltos de una mala copia o parte de la música.
}
listen-dropouts-habit = El sonido cae al silencio total durante un instante { $count } veces. Tantas suelen ser parte de la música.
listen-stuck = { $count ->
    [one] La onda se queda quieta un instante en { $times }. Puede ser un error de copia o parte de la música.
   *[other] La onda se queda quieta un instante { $count } veces: { $times }. Pueden ser errores de copia o parte de la música.
}
listen-stuck-habit = La onda se queda quieta un instante { $count } veces. Tantas suelen ser parte de la música.
listen-clicks = { $count ->
    [one] Puede haber un chasquido en { $times }: una sola muestra está fuera de sitio.
   *[other] Puede haber { $count } chasquidos: { $times }. En cada uno, una sola muestra está fuera de sitio.
}
listen-clicks-habit = Hay { $count } muestras sueltas fuera de sitio. Tantas suelen ser parte de la música o venir de un disco de vinilo.

## How a track was mastered

heading-mastering = ¿Cómo está masterizado?
mastering-silent = La pista está en silencio, así que no hay nada que medir.
mastering-too-short = La pista es demasiado corta, o tiene muy poco sonido, para medir su rango dinámico.
mastering-narrow = Sus picos destacan poco sobre el resto del sonido: tiene un rango dinámico bajo. También son así los sonidos sostenidos, como los de un órgano.
mastering-pushed = Sus picos destacan poco sobre el resto del sonido: tiene un rango dinámico bajo y suena fuerte. Es habitual en la música forzada para que suene fuerte.
mastering-moderate = Sus picos destacan algo sobre el resto del sonido: tiene un rango dinámico medio.
mastering-wide = Sus picos destacan mucho sobre el resto del sonido: tiene un rango dinámico alto. Es habitual cuando no se fuerza el volumen.
mastering-clipped = { $count ->
    [one] La cresta de la onda está recortada en un lugar, en { $at }. Puede oírse como aspereza o ser intencionado.
   *[other] Las crestas de la onda están recortadas en { $count } lugares, el primero en { $at }. Puede oírse como aspereza o ser intencionado.
}
mastering-over-limit = Entre sus muestras, la onda supera el límite en { $db } dB, en { $at }. Algunos equipos distorsionan ahí.
mastering-samples-over-limit = La onda supera el límite en { $db } dB, en { $at }. Algunos equipos distorsionan ahí.
mastering-mono = Los dos canales son idénticos: es mono, guardado como estéreo.
mastering-silent-left = El canal izquierdo está en silencio de principio a fin.
mastering-silent-right = El canal derecho está en silencio de principio a fin.
mastering-quieter-left = El canal izquierdo suena de media { $db } dB más bajo que el derecho.
mastering-quieter-right = El canal derecho suena de media { $db } dB más bajo que el izquierdo.
mastering-opposite = Los canales se anulan en parte: puede sonar hueco en estéreo y perder mucho en mono.
mastering-offset = La onda está descentrada un { $percent } % de la escala. No se oye, pero deja menos sitio a los picos.
album-mastering = El rango dinámico del conjunto es DR { $dr }. Sus pistas van de { $low } a { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Coincide con lo registrado
album-matches-note = El audio no ha cambiado desde aquella copia. Esto no dice si la copia era buena ni cómo se hizo el disco.
album-matches-line = { $count ->
    [one] { $paper }: el audio de su única pista es exactamente el que registra.
   *[other] { $paper }: el audio de sus { $count } pistas es exactamente el que registra.
}
album-matches-in-part = Coincide en parte
album-matches-part-line = { $paper }: el audio de { $count } de sus { $total } pistas es exactamente el que registra.
album-others = También registra que otras { $count } copias eran iguales.
album-files-match-line = { $count ->
    [one] { $paper }: el único archivo que nombra es exactamente el que registra.
   *[other] { $paper }: los { $count } archivos que nombra son exactamente los que registra.
}
album-differs = No coincide con lo registrado
album-differs-note = También lo explican un archivo dañado, un cambio de volumen, un silencio recortado, otra edición del disco o un registro traído de otra copia.
album-differs-line = { $paper }: el audio no es el que registra en: { $tracks }.
album-differs-rest = { $count ->
    [one] En otra pista sí.
   *[other] En otras { $count } sí.
}
album-other-audio-line = { $paper } habla de otro audio: ninguna pista de aquí es la que registra.
album-not-found-line = { $paper }: ninguna de las pistas que se han podido comparar es de las que registra. No hay tantas como las que nombra, o alguna no se ha podido leer, así que no demuestra nada.
album-disc-differs-line = { $paper }: solo tiene una suma para todo el disco, y no es la de estos archivos juntos. Basta con que las pausas se guardaran de otra forma, así que no demuestra nada.
album-files-differ = Archivos cambiados desde entonces
album-files-differ-note = Editar las etiquetas de un archivo basta para cambiarlo. No significa que haya cambiado su sonido.
album-files-differ-line = { $paper }: estos archivos no son exactamente los que registra: { $tracks }.
album-nothing = Nada que comparar
album-nothing-line = { $paper }: aquí no hay nada que se pueda comparar con él. Los registros de copia solo hablan de audio con calidad de CD.
album-nothing-files-line = { $paper }: ningún archivo de aquí se ha podido comparar con él.
album-paper-too-large = { $paper } no se ha leído: es demasiado grande.
album-paper-unreadable = { $paper } no se ha podido leer.
album-missing = { $count ->
    [one] { $paper } habla además de una pista que no está aquí: { $tracks }.
   *[other] { $paper } habla además de { $count } pistas que no están aquí: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } nombra además un archivo que no está aquí.
   *[other] { $paper } nombra además { $count } archivos que no están aquí.
}
album-ends-unknown = AccurateRip deja fuera el primer y el último instante de un disco (una quinceava parte de segundo), y { $paper } no los confirma en: { $tracks }.
album-extra = { $paper } no dice nada de: { $tracks }.
album-not-compared = No se han podido comparar con { $paper }: { $tracks }.
album-cut = Merece una escucha
album-cut-at-end = El sonido se para de golpe al final de: { $tracks }. Pueden estar incompletas o estar hechas así.
album-not-alike = No todas son iguales
album-odd-format = No tienen el formato de las demás: { $tracks }.
album-odd-rate = No tienen la frecuencia de muestreo de las demás: { $tracks }.
album-odd-bits = No tienen los bits de las demás: { $tracks }.
album-odd-lossy = La comprobación de origen con pérdida no dio el resultado de las demás en: { $tracks }.

## Command line

cli-about = Examina archivos de audio y explica lo que muestra su sonido. Los archivos solo se leen, y nada sale de este ordenador.
cli-paths = Archivos, o carpetas con todo su contenido
cli-why = Explica cada resultado por completo
cli-lang = Idioma de los resultados: { $languages }
cli-jobs = Archivos que se analizan a la vez
cli-help = Muestra esta ayuda
cli-version = Muestra la versión
cli-exit-codes = Código de salida: 0 si no se ha encontrado nada o no se ha podido evaluar, 1 si algún archivo es sospechoso o está dañado, o su audio no es el que consta en un registro de copia, 2 si alguno no se ha podido analizar.
cli-no-audio = Aquí no hay archivos de audio.
cli-unknown-language = No hay idioma { $tag }. Son estos: { $languages }
cli-folder = Carpeta { $name }
cli-not-analysed = No analizado

## The window

app-add-files = Añadir archivos
app-add-folder = Añadir carpeta
app-cancel = Cancelar
app-clear = Vaciar la lista
app-again = Volver a analizar
app-remove = Quitar de la lista
app-remove-help = El archivo no se toca.
app-progress = { $done } de { $all }
app-listing = Leyendo carpetas…
app-empty-title = Suelta aquí un disco o unos archivos
app-empty-text = Se examinan en este ordenador y nunca se modifican.
app-drop = Suelta para añadir
app-choose = Elige una pista para ver su resultado.
app-show = Ver
app-show-help = Verlo en el espectrograma
app-waiting = En espera
app-waiting-text = Este archivo espera su turno o se está analizando ahora.
app-cancelled = Cancelado
app-cancelled-text = Se canceló su análisis. Para analizarlo, añádelo otra vez.
app-audio-files = Archivos de audio
app-integrity = Integridad: { $result }
app-integrity-kept = Integridad: { $result }, la última vez que se leyó

app-channels = Canales
app-channel-mean = Todos los canales
app-channel = Canal { $n }
app-zoom-in = Ampliar el tiempo
app-zoom-out = Reducir el tiempo
app-zoom-in-hz = Ampliar la frecuencia
app-zoom-out-hz = Reducir la frecuencia
app-zoom-reset = Verlo todo
app-spectrogram = Espectrograma
app-spectrogram-help = El tiempo va de izquierda a derecha y la frecuencia de abajo arriba; cuanto más claro, más fuerte. La rueda amplía el tiempo, Ctrl y la rueda amplían la frecuencia, y al arrastrar se mueve. Con el teclado: + y − para el tiempo, Re Pág y Av Pág para la frecuencia, las flechas para moverse y 0 para verlo todo.
app-spectrogram-working = Calculando el espectrograma…
app-spectrogram-closer-failed = No se puede ampliar más el espectrograma: { $error }
app-spectrogram-crashed = ha habido un error en la aplicación.
app-spectrogram-failed = No se puede mostrar el espectrograma: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Sonoridad
app-loudness-picture = Sonoridad a lo largo de la pista, entre { $low } y { $high } LUFS
app-spectrum = Espectro medio
app-spectrum-picture = Espectro medio, con más sonido alrededor de { $hz }
app-picture-nothing = No hay nada que dibujar: la pista está en silencio, es demasiado corta o su formato no se puede medir.
app-whole-track = Toda la pista

app-close = Cerrar
app-settings = Ajustes
app-language = Idioma
app-language-system = El del sistema
app-threads = Archivos que se analizan a la vez
app-threads-automatic = Automático
app-threads-help = Con menos archivos a la vez, el ordenador queda más libre para otras cosas. El cambio vale para los archivos que añadas después.
app-range-low = Espectrograma, nivel más oscuro
app-range-high = Espectrograma, nivel más claro
app-find = Buscar por nombre
app-show-what = Qué mostrar
app-show-all = Todo ({ $n })
app-show-attention = Requiere atención ({ $n })
app-show-listen = Merece una escucha ({ $n })
app-show-not-assessed = No evaluado ({ $n })
app-nothing-found = Ninguna pista coincide.
app-keep-list = Conservar la lista para la próxima vez
app-keep-list-help = La lista se guarda en este ordenador, con las rutas de lo que has añadido. Sus carpetas se vuelven a leer cada vez.
app-stored = Resultados guardados
app-stored-help = Los resultados se guardan en este ordenador para no volver a analizar un archivo que no ha cambiado. No contienen nombres.
app-stored-none = No hay ninguno
app-stored-forget = Olvidarlos ({ $mb } MB)
app-settings-unsaved = Los ajustes no se pueden guardar y durarán hasta que cierres la aplicación: { $error }
app-settings-unreadable = No se han podido leer los ajustes guardados, así que se usan los habituales.
app-about = Acerca de
app-version = Versión { $version }
app-licence = Licencia:
app-disclaimer-evidence = Un resultado es un indicio, no una demostración. La aplicación describe cómo es una señal; no puede saber quién hizo un archivo ni por qué. No te bases solo en un resultado para acusar a una persona o a un vendedor, pedir una devolución o deshacerte de un archivo.
app-disclaimer = Desarrollado con mucha ayuda de herramientas de IA. Puede contener errores y no tiene ninguna garantía: lo usas por tu cuenta y riesgo.
app-notices = Incluye estos componentes y bibliotecas de Rust de código abierto, cada uno con su licencia:
app-notices-open = Licencias de las bibliotecas

heading-figures = Todas las cifras

figure-length = Duración
figure-checksum = Suma de verificación
figure-cutoff = Frecuencia de corte
figure-framing = Huella del códec
figure-holes = Huecos en frecuencias altas
figure-wall = Sobremuestreo
figure-bits = Bits efectivos
figure-framing-parts = Partes examinadas en busca de la huella del códec
figure-cutoff-parts = Partes examinadas en busca de un corte
figure-dr = Rango dinámico (DR)
figure-loudness = Sonoridad
figure-loudest = Los 3 segundos más fuertes
figure-loudness-range = Variación de la sonoridad (LRA)
figure-true-peak = Pico real
figure-sample-peak = Pico de las muestras
figure-plr = De la sonoridad al pico (PLR)
figure-clipping = Picos recortados
figure-correlation = Parecido entre canales (de −1 a 1)
figure-balance = Canal izquierdo sobre el derecho
figure-offset = Desvío del centro de la onda
figure-quietest = Momento más silencioso
figure-thresholds = Versión de la calibración
figure-none = no se encuentra
figure-not-examined = no se ha examinado

value-checksum-match = coincide
value-checksum-mismatch = no coincide
value-checksum-missing = no se ha podido comparar
value-cutoff = { $khz } kHz, cae { $db } dB
value-framing = { $codec }, puntuación { $score }
value-from = desde { $khz } kHz
value-at = { $value }, en { $at }
value-clipping = { $count ->
    [one] 1 lugar, de { $longest } muestras
   *[other] { $count } lugares, de hasta { $longest } muestras
}
value-of = { $parts } de { $of }

format-bits = { $count } bits
format-pcm = PCM
format-float = coma flotante

## Terms explained. The words are separated by bars.

term-lossy = con pérdida
term-lossy-help = Los formatos con pérdida, como MP3 y AAC, descartan parte del sonido para ocupar menos. Esa parte no vuelve al convertir el archivo a uno sin pérdida.
term-dsd = DSD
term-dsd-help = La forma en que los discos SACD guardan el sonido: muestras de un solo bit, millones de veces por segundo. Se examina después de convertirlo a muestras corrientes.
term-upsampling = sobremuestreo|se subiera después
term-upsampling-help = Pasar un audio a una frecuencia de muestreo mayor que aquella a la que se hizo. El archivo crece y no se gana ningún detalle.
term-traces = huellas
term-traces-help = Cada códec redondea el sonido a su manera. Ese redondeo se puede medir incluso después de convertir el archivo a otro formato.
term-alignment = misma alineación
term-alignment-help = Los códecs parten el sonido en bloques de la misma longitud. Sus huellas solo se ven al leer el archivo desde donde empiezan esos bloques, así que encontrarlas siempre en el mismo sitio difícilmente es casualidad.
term-cutoff = se corta de golpe|cortes de frecuencia
term-cutoff-help = La frecuencia por encima de la cual no hay sonido. Los formatos con pérdida suelen cortar los sonidos más agudos, que son los más difíciles de oír. Algunas grabaciones también se filtran así.
term-khz = kHz
term-khz-help = Miles de vibraciones por segundo. Cuantas más, más agudo es el sonido. Una persona joven oye hasta unos 20 kHz, y un adulto menos.
term-checksum = suma de verificación
term-checksum-help = Un número calculado a partir del audio al crear el archivo. Si el audio cambia, deja de coincidir.
term-bits = bits
term-bits-help = Con cuánta finura se guarda cada muestra. Un CD usa 16. Tener más solo reduce un ruido que ya es muy débil.
term-master = máster|masterizarla|masterizó
term-master-help = La versión final de una grabación, a partir de la que se hacen las copias.
term-dynamics = rango dinámico
term-dynamics-help = Cuánto sobresalen los picos sobre los pasajes más fuertes. Si es bajo, suena denso y uniforme; si es alto, la percusión y los ataques tienen más sitio. Ninguno es mejor por sí mismo.
term-dr = DR
term-dr-help = El rango dinámico en decibelios, tal como se publica para muchos discos. Sirve para comparar ediciones de un mismo disco. Un vinilo o una copia filtrada pueden dar una cifra mayor con el mismo máster.
term-lufs = LUFS
term-lufs-help = La unidad de la sonoridad tal como se percibe. Cuanto más cerca de cero, más fuerte. Los servicios de streaming suelen reproducir la música a unos −14.
term-lra = LRA
term-lra-help = Cuánto cambia la sonoridad a lo largo de la pista, entre sus pasajes suaves y los fuertes.
term-dbtp = dBTP
term-dbtp-help = El punto más alto de la onda al convertirla en sonido, también entre muestras. Por encima de 0, algunos equipos distorsionan.
term-mono = mono
term-mono-help = El mismo sonido en los dos altavoces. Muchas grabaciones antiguas son así.

# Al pie de un informe o una imagen guardados.
report-signature = Fauste Audio Inspector { $version } · Indicios, no pruebas

# Guardar un resultado.
app-save = Guardar
app-save-track = Informe de esta pista
app-save-album = Informe de su álbum
app-save-picture = Imagen
app-saving = Guardando…
app-saved = Guardado en { $place }
app-not-saved = No se ha podido guardar: { $error }

## Comparar de oído

app-listen = Comparar de oído
app-listen-help = Escucha un pasaje de esta pista junto a otra versión. Entre las dos solo cambia el sonido.
app-listen-start = Pasaje desde
app-listen-with = Comparar con
app-listen-mp3 = Su MP3 a { $kbps } kbps
app-listen-prepare = Preparar
app-listen-preparing = Preparando…
app-listen-free = Escúchalas cuantas veces quieras: A es esta pista y B es { $other }.
app-listen-mp3-name = su MP3 a { $kbps } kbps
app-listen-stop = Parar
app-listen-volume = Volumen
app-listen-converted = Las dos se oyen a { $khz } kHz. Lo que tiene otra frecuencia se convierte.
app-listen-levelled = La de más volumen se baja hasta igualar a la otra.
app-listen-start-test = Empezar la prueba a ciegas
app-listen-change = Elegir otra cosa
app-listen-test-help = En cada ronda, X es A o B al azar. Di cuál de las dos. Al final sabrás cómo ha ido.
app-listen-round = Ronda { $n } de { $rounds }
app-listen-x-is-a = X es A
app-listen-x-is-b = X es B
app-listen-leave = Dejar la prueba
app-listen-score = Has acertado { $right } de { $rounds }.
app-listen-chance = Quien responde al azar lo hace igual de bien o mejor el { $percent } % de las veces.
app-listen-told = Las distingues en este pasaje y con este equipo.
app-listen-maybe = Probablemente las distingues. Otra prueba lo haría más seguro.
app-listen-not = Esto no muestra que las distingas. Tampoco demuestra que no haya nada que oír.
app-listen-again = Otra prueba
app-listen-lost = El dispositivo de sonido ha dejado de responder.
listen-error-channels = Solo se pueden comparar pistas de uno o dos canales.
listen-error-short = El pasaje dura menos de un segundo.
listen-error-silence = El pasaje está en silencio. Elige otro.
listen-error-rate = Solo las pistas a 32, 44,1 o 48 kHz se pueden comparar con su MP3. Compárala con otra pista.
listen-error-strange = Uno de los archivos declara una frecuencia de muestreo, o contiene un nivel, que ningún sonido tiene.
listen-error-crashed = No se han podido preparar los dos sonidos por un error de la aplicación.
listen-error-different = No parecen la misma grabación, o empiezan con más de dos segundos de diferencia.
listen-error-encoder = No se ha podido hacer el MP3: { $error }
listen-error-no-device = No hay ningún dispositivo de sonido.
listen-error-device = El dispositivo de sonido no funciona: { $error }
