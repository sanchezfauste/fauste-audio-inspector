# Fauste Audio Inspector: guía de usuario

Examina tus archivos de audio y explica lo que muestra su sonido. Los archivos
solo se leen, y nada sale de tu ordenador.

## Instalación

Los paquetes están en la
[página de versiones](https://github.com/sanchezfauste/fauste-audio-inspector/releases),
cuando haya una. Cada uno trae la ventana, la orden `fauste-inspect` y las
licencias. Ninguno se convierte en el programa con el que se abre tu música.

Los programas no están firmados: una firma cuesta dinero cada año. Por eso
Windows y macOS dicen que no saben quién los ha hecho. El `.sha256` que acompaña
a cada archivo te permite comprobar que lo que tienes es lo que se publicó.

- **Windows:** abre el `.msi`. Si una ventana azul dice que Windows protegió tu
  PC, elige **Más información** y **Ejecutar de todas formas**. Se instala solo
  para ti y no pide permisos de administrador. Tus archivos de audio y carpetas
  tendrán entonces el programa en su menú: en **Abrir con** los archivos, y en su
  propio menú las carpetas (en Windows 11, en **Mostrar más opciones**).
  Si Windows 11 lo bloquea sin ofrecer **Ejecutar de todas formas**, está activado
  **Control inteligente de aplicaciones**. No admite excepciones, y no conviene
  desactivarlo por un solo programa: mira antes de qué te protege (**Seguridad de
  Windows › Control de aplicaciones y navegador**).
- **macOS:** abre el `.dmg` y arrastra el programa a **Aplicaciones**. La primera
  vez, macOS se niega a abrirlo: elige **Aceptar**, no trasladarlo a la Papelera.
  Ve a **Ajustes del Sistema › Privacidad y seguridad**, junto a su nombre elige
  **Abrir igualmente** y escribe tu contraseña. La orden está dentro del programa:
  `/Applications/Fauste Audio Inspector.app/Contents/MacOS/fauste-inspect`.
- **Debian, Ubuntu y similares:** `sudo apt install ./` seguido del nombre del
  `.deb`.
- **Fedora y similares:** `sudo dnf install ./` seguido del nombre del `.rpm`.
- **openSUSE:** `sudo zypper install --allow-unsigned-rpm ./` seguido del nombre
  del `.rpm`.
- **Cualquier otro Linux de 2022 o posterior** (con glibc 2.35 o más reciente): el
  `.AppImage` no se instala: permite su ejecución en sus propiedades y ábrelo. A
  través de un enlace llamado `fauste-inspect`, es la orden.

La ventana necesita un controlador gráfico con OpenGL 2 o posterior. Algunas
máquinas virtuales y escritorios remotos no lo tienen: ahí, usa la orden.

Para quitarlo, usa la lista de programas de tu sistema; en macOS, muévelo a la
Papelera. Tus ajustes, tu lista y los resultados guardados se quedan en tu
carpeta de usuario.

## Cómo se usa

Abre **Fauste Audio Inspector** y suelta encima archivos o una carpeta entera.
El análisis empieza al momento. La lista muestra cada resultado en cuanto
llega; elige una pista para ver su explicación:

- **¿Por qué?** enumera lo que se ha encontrado. **Ver** lo marca en el
  espectrograma.
- **Para escuchar** señala momentos que pueden ser daños: un instante de silencio
  total, una onda que se queda quieta o un chasquido. La música también hace todo
  eso a propósito, así que no cambia el resultado. La mayoría de los chasquidos
  pequeños no se encuentran.
- **¿Cómo está masterizado?** da las cifras habituales y lo que llama la atención.
  Está explicado [más abajo](#cómo-está-masterizado).
- **¿Qué más podría explicarlo?** da los motivos inocentes.
- **¿Qué puedo hacer?** propone el siguiente paso.
- Las palabras subrayadas se explican al señalarlas o al llegar a ellas con el
  tabulador.

Quitar una pista o vaciar la lista solo afecta a la lista: tus archivos se
quedan donde están. Para analizar un archivo cancelado, o que no se pudo abrir,
añádelo otra vez. Si al soltar archivos no pasa nada, como ocurre en escritorios
Linux con Wayland y sin XWayland, usa los botones.

### Encontrar pistas

La casilla de encima de la lista busca pistas por su nombre o el de su carpeta.
El desplegable de debajo muestra solo algunas: las que **requieren atención**
(dañadas, con un origen raro o que no coinciden con el registro de su disco),
las que **merecen una escucha** o las **no evaluadas**.

La lista sigue ahí la próxima vez, y lo que añadas a sus carpetas aparece en
ella. Un archivo con el mismo tamaño y la misma fecha no se vuelve a analizar:
su resultado es el de la última vez que se leyó. Un disco que falla puede dañar
un archivo sin cambiar ninguna de las dos cosas, así que usa **Volver a
analizar**, la flecha redonda de encima de un resultado, para comprobarlo ahora.

### El espectrograma

Dibuja el sonido: el tiempo de izquierda a derecha, la frecuencia de abajo
arriba y, cuanto más claro, más fuerte. Señálalo para leer el tiempo, la
frecuencia y el nivel.

| Para | Con el ratón | Con el teclado |
|---|---|---|
| Ampliar el tiempo | rueda | + y − |
| Ampliar la frecuencia | Ctrl y la rueda | Re Pág y Av Pág |
| Moverse | arrastrar | flechas |
| Verlo todo | el último botón | 0 |

Para usar el teclado, ve antes al espectrograma con el tabulador o con un clic. En un archivo hecho a
partir de un MP3, la parte de arriba suele estar negra desde una frecuencia,
como cortada con tijeras.

### Sonoridad y espectro medio

En el mismo sitio hay otras dos imágenes. **Sonoridad** dibuja lo fuerte que se
percibe cada momento, con una línea para toda la pista. **Espectro medio** muestra
cuánto sonido hay en los graves, los medios y los agudos.

### Guardar un resultado

El disquete de encima de un resultado lo guarda, para conservarlo o enseñárselo
a alguien:

- **Informe de esta pista** o **de su álbum**: un archivo de texto con todo lo
  que dice la ventana, también lo que el resultado no puede descartar.
- **Imagen**: un PNG con el resultado y el espectrograma de toda la pista. Si el
  archivo ha cambiado desde que se analizó, analízalo de nuevo antes.

Tú eliges dónde. Llevan el nombre del archivo o de la carpeta, pero no en qué
lugar de tu ordenador están. Siempre son archivos que acaban en `.txt` o `.png`,
así que no se puede escribir encima del audio.

### Comparar de oído

La oreja que hay junto al nombre de una pista responde a otra pregunta: *¿lo
oiría yo?*

1. Elige dónde empieza el pasaje (dura 20 segundos) y con qué comparar: el MP3 de
   la propia pista, a la tasa que elijas, u otra pista de la lista, como otra
   edición de la misma grabación. El MP3 es para las pistas a
   32, 44,1 o 48 kHz. Las otras pistas que se ofrecen son las de duración parecida
   (30 segundos de diferencia como mucho), y tienen que empezar con menos de dos
   segundos de diferencia e ir a la misma velocidad.
2. **Preparar.** Las dos se alinean en el tiempo y se ponen al mismo volumen: la
   que suena más fuerte parece mejor, aunque no lo sea.
3. Escucha **A** y **B** cuantas veces quieras. Se pasa de una a otra en el mismo
   punto del pasaje.
4. **Empezar la prueba a ciegas.** En cada una de las 16 rondas, X es A o B al azar,
   y tú dices cuál. Solo al final se sabe cómo ha ido: quien lo deja cuando va
   ganando siempre gana.

El resultado dice cuántas has acertado y cada cuánto lo haría igual de bien
alguien que responde al azar. 14 de 16 difícilmente es suerte; 9 de 16 es lo que
da el azar. Habla de ti, de ese pasaje y de tu equipo. No distinguirlas no
demuestra que no haya nada que oír, y distinguirlas no dice cuál es mejor.

Teclas: `A`, `B` y `X` para escucharlas, `Espacio` para parar. Suena en el
dispositivo que usa tu sistema, y no se guarda nada de la prueba.

### Ajustes

La rueda dentada cambia el idioma, cuántos archivos se analizan a la vez, los
niveles que abarcan los colores y si se conserva la lista. También borra los
resultados guardados, que solo sirven para ahorrar tiempo. Todo se queda en tu
ordenador: la lista, con las rutas de lo que has añadido; los resultados, sin
ningún nombre; y un registro de los últimos siete días con las rutas de los archivos que no se han
podido analizar. Nunca se envía nada.

### Idiomas

La ventana, la orden y lo que guardan hablan alemán, catalán, español, euskera,
francés, gallego, inglés, italiano, neerlandés, polaco y portugués. Siguen el
idioma de tu sistema si no eliges otro. Todos menos el español y el inglés los ha
escrito una máquina, y ningún hablante nativo los ha leído todavía. Si un texto
está mal o suena raro,
[avísanos](https://github.com/sanchezfauste/fauste-audio-inspector/issues).

### Como orden

```sh
fauste-inspect "Mi disco"          # una carpeta con todo su contenido, o archivos
fauste-inspect --why cancion.flac  # la explicación completa
fauste-inspect --lang es "Disco"   # en español; por defecto, el idioma del sistema
```

`--jobs 2` analiza dos archivos a la vez, por si quieres el ordenador libre
para otras cosas.

## Qué significa cada resultado

| Resultado | Qué significa |
|---|---|
| **Sin indicios** | Las comprobaciones no han encontrado nada raro. No es un certificado: mira más abajo. |
| **Sospechoso** | Hay algo raro, que también tiene explicaciones inocentes. |
| **Origen con pérdida casi seguro** | Es muy probable que el audio pasara por un MP3, un AAC o un Ogg Vorbis. Coinciden dos tipos de pruebas. |
| **Dañado** | Falta parte del audio, o no es lo que se codificó. |
| **No evaluado** | No se ha podido comprobar. Se dice el motivo. |

**Integridad** dice si el archivo está entero: **Íntegro**, **Dañado** o
**No se puede verificar**. Solo FLAC, WavPack y Monkey's Audio guardan lo
necesario para saber que están íntegros. Que lo esté no dice nada de dónde viene el audio.

## En qué se fija

- **Corte de frecuencia.** Los formatos con pérdida suelen tirar los sonidos
  más agudos. Si se cortan de golpe, siempre en la misma frecuencia, se anota.
  Algunas grabaciones se filtran así a propósito, por lo que esto solo no pasa
  de sospechoso.
- **Huella del códec.** Los formatos con pérdida parten el sonido en bloques
  cortos y redondean cada uno. Eso deja huellas, incluso en un FLAC hecho a
  partir de ellos.
- **Frecuencias altas que se apagan y se encienden**, bloque a bloque.
- **Sobremuestreo.** Si el sonido de un archivo a 96 kHz se corta donde acaba el
  de un CD, puede que se subiera después. De momento nunca pasa de
  sospechoso.
- **DSD hecho desde un CD.** Si el sonido de un archivo DSD (de un SACD) se corta
  donde acaba el de un CD, es probable que se hiciera desde un audio como el de un
  CD. Muchas discográficas lo hicieron, así que solo es sospechoso. Todo DSD
  tiene un ruido propio por encima de lo audible.
- **Bits efectivos.** Un archivo de 24 bits cuyos últimos 8 son siempre cero
  contiene 16.

## Cómo está masterizado

No cambia el resultado: un disco auténtico puede sonar muy fuerte, y uno con mucha
dinámica puede venir de un MP3. Tampoco hay nota, porque cuál suena mejor lo decides tú.

| Cifra | Qué dice |
|---|---|
| **DR** (rango dinámico) | Cuánto sobresalen los picos sobre los pasajes más fuertes. Aquí se llama bajo hasta 7, medio de 8 a 13 y alto desde 14; los límites son nuestros. Se calcula como los valores que se publican para muchos discos, y puede diferir de ellos en uno. |
| **LUFS** (sonoridad) | Lo fuerte que suena. Más cerca de cero es más fuerte: −8 es un disco muy fuerte y −20 uno suave. |
| **LRA** (variación de la sonoridad) | Cuánto cambia la sonoridad a lo largo de la pista. |
| **dBTP** (pico real) | El punto más alto de la onda, también entre muestras. Por encima de 0, algunos equipos distorsionan. |

También avisa, cuando ocurre, de que los picos están recortados, los dos canales son
iguales, uno está en silencio o suena mucho más bajo, se anulan entre sí, o la onda está
descentrada. Si los picos se redondearon en lugar de recortarse, no se nota como
recorte. **Todas las cifras** tiene el resto.

Para comparar dos ediciones de un disco, compara su DR y su sonoridad. No lo hagas entre
un vinilo y un CD: el vinilo puede dar un DR más alto incluso con el mismo máster.

## Las copias de discos y sus registros

Las copias de CD suelen venir con un registro (`.log`, `.accurip`) o una lista de
sumas (`.md5`, `.ffp`, `.sfv`). Añade la carpeta entera y se compararán con el
audio. El resultado está bajo el nombre de la carpeta, y explicado en **Su
álbum**.

| Resultado | Qué significa |
|---|---|
| **Coincide con lo registrado** | El audio es exactamente el de aquella copia. |
| **Coincide en parte** | Lo que se ha podido comparar es igual, pero hay pistas solo en un lado o alguna no se ha podido leer. |
| **No coincide con lo registrado** | Algunas pistas, o todas, no lo son. Pasa con un registro traído de otra copia, y también con un cambio de volumen, un silencio recortado u otra edición. |
| **Archivos cambiados desde entonces** | Los archivos no son los mismos, y para eso basta con editar sus etiquetas. |
| **Nada que comparar** | Por ejemplo, el registro de un CD junto a archivos a 96 kHz, o junto a un disco guardado en un solo archivo. |

Que coincida dice que la copia es exacta, no que el disco tuviera un buen
máster. Un registro se puede escribir a mano, y su firma no se comprueba.

También nombra las pistas cuyo sonido se corta de golpe al final, salvo que la
siguiente continúe, y las que no son como las demás: otro formato, frecuencia de
muestreo o número de bits, u otro resultado sobre un origen con pérdida.

## Lo que no puede saber

- **Los archivos con pérdida de alta calidad, o cuya frecuencia de muestreo se
  cambió después**, pueden pasar desapercibidos. También Opus, salvo por su
  corte de frecuencia.
- **El sobremuestreo de 44,1 a 48 kHz, o hecho con un filtro suave.** En las
  pruebas no se detectó ninguno.
- **Quién lo hizo.** Una discográfica puede publicar un disco auténtico a partir
  de un máster con pérdida. Por eso nunca dice que un archivo sea falso.
- **Qué probabilidad hay de que los tuyos no sean auténticos.** Muestra lo que ha
  medido y cómo salieron grabaciones auténticas en las
  [pruebas](../technical/calibration.md) (en inglés). Todas eran de un mismo
  artista.

## Qué hacer con un archivo sospechoso

Compáralo con otra edición o con una copia extraída del disco. Si lo has
comprado, pregunta a la tienda de dónde viene su máster. Si lo sospechoso es
solo su frecuencia de muestreo o sus bits, el archivo no es peor que uno a la
frecuencia menor o con menos bits: solo ocupa más.

Si está dañado, descárgalo o cópialo otra vez, y conserva el antiguo hasta
comprobar el nuevo.

## En scripts

El código de salida de `fauste-inspect` es 0 si no se ha encontrado nada o no se ha podido evaluar,
1 si algún archivo es sospechoso o está dañado o su audio no es el que consta en un registro, y 2 si alguno no se ha podido
analizar o los argumentos son incorrectos.
