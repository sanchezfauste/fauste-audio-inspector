# Álbumes y registros de copia

Las copias de CD suelen venir con un registro (`.log`, `.accurip`) o una lista
de sumas de comprobación (`.md5`, `.ffp`, `.sfv`). Añade la carpeta entera y se
comparan con el audio, en tu propio ordenador. El resultado está bajo el nombre
de la carpeta, y se explica en **Su álbum**.

![Lo que se dice de un álbum](../../images/guide/album.png)

| Resultado | Qué significa |
|---|---|
| **Coincide con lo registrado** | El audio es exactamente el de la copia. |
| **Coincide en parte** | Lo que se pudo comparar es igual, pero hay pistas en un solo lado, o algunas no se pudieron leer. |
| **No coincide con lo registrado** | Algunas pistas, o todas, no lo son. Lo causa un archivo dañado, y también un registro traído de otra copia, un cambio de volumen, un silencio recortado u otra edición. |
| **Archivos cambiados desde entonces** | Los archivos no son los mismos, y para eso basta con editar sus etiquetas. |
| **Nada que comparar** | Por ejemplo, un registro de un CD junto a archivos a 96 kHz, o junto a un disco guardado en un solo archivo. |

Que coincida dice que la copia es exacta, no que el disco tuviera un buen
máster. Un registro se puede escribir a mano, y su firma no se comprueba.

También nombra las pistas cuyo sonido se corta de golpe al final, salvo que la
siguiente continúe, y las que no son como el resto: otro formato, frecuencia de
muestreo o número de bits, u otro resultado sobre el origen con pérdida.
