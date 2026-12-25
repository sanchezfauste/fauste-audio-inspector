# La ventana

![Pantalla principal](../../images/main-screen.png)

A la izquierda está la lista de pistas, por carpetas. A la derecha, la
explicación de la pista elegida y, debajo, el [espectrograma y las
gráficas](spectrogram.md). Puedes arrastrar las líneas que los separan.

## La lista {#the-list}

La lista muestra cada resultado según llega. La línea bajo el nombre de una
carpeta dice cómo ha ido el álbum en conjunto: consulta [Álbumes y registros de
copia](albums.md).

Quitar una pista, o **Vaciar la lista**, solo afecta a la lista: tus archivos se
quedan donde están. Para analizar un archivo cancelado, o uno que no se pudo
abrir, vuelve a añadirlo.

La lista sigue ahí la próxima vez, y en ella aparece lo que añadas a sus
carpetas. Un archivo con el mismo tamaño y la misma fecha no se analiza otra
vez: su resultado es el de la última vez que se leyó. Un disco que falla puede
dañar un archivo sin cambiar ninguna de las dos cosas, así que usa **Volver a
analizar**, la flecha redonda encima de un resultado, para comprobarlo ahora.

## Encontrar pistas {#finding-tracks}

El cuadro encima de la lista encuentra pistas por su nombre o el de su carpeta.
La opción de debajo muestra solo algunas:

- **Requiere atención:** dañadas, con un origen poco habitual o distintas de lo
  que registra el registro de su álbum.
- **Merece una escucha:** con momentos que pueden ser daños.
- **No evaluado:** las que no se pudieron comprobar.

## La explicación {#the-explanation}

![El resultado de una pista, con sus razones](../../images/guide/result.png)

- **¿Por qué?** enumera lo que se encontró. **Ver** lo marca en el
  espectrograma.
- **Para escuchar** señala momentos que pueden ser daños: un instante de
  silencio completo, una onda que se queda quieta o un chasquido. La música
  también hace todo eso a propósito, así que no cambia el resultado. La mayoría
  de los chasquidos pequeños no se encuentran.
- **¿Cómo está masterizado?** da las cifras habituales y lo que llama la
  atención: consulta [Cómo se masterizó](mastering.md).
- **Su álbum** compara la carpeta con su registro.
- **¿Qué más podría explicarlo?** da las razones inocentes.
- **¿Qué puedo hacer?** sugiere el siguiente paso.
- **Lo que esto no puede descartar** y **¿Cuánto me puedo fiar?** dicen hasta
  dónde fiarse.
- **Todas las cifras** tiene todo lo que se midió.

Las palabras subrayadas se explican al señalarlas o al llegar a ellas con Tab.

Los botones encima del resultado son, de izquierda a derecha: [comparar de
oído](compare-by-ear.md), [guardar](saving.md), volver a analizar y quitar de la
lista.
