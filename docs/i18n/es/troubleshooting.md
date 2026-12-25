# Solución de problemas

## Windows o macOS se niegan a abrirlo {#windows-or-macos-refuse-to-open-it}

Los programas no están firmados. En [Primeros pasos](getting-started.md#windows)
se dice qué elegir.

## La ventana no se abre {#the-window-does-not-open}

Necesita un controlador gráfico con OpenGL 2 o más nuevo. Algunas máquinas
virtuales y escritorios remotos no lo tienen: ahí, usa [la
orden](command-line.md).

## Arrastrar archivos no hace nada {#dropping-files-does-nothing}

Pasa en escritorios Linux con Wayland y sin XWayland. Usa **Añadir archivos** y
**Añadir carpeta**.

## Un archivo no se ha evaluado {#a-file-is-not-assessed}

La razón está en su explicación. Las habituales son que está en silencio, que es
demasiado corto o que está en un formato con pérdida, donde no hay origen con
pérdida que buscar. Si no se pudo abrir, mira qué
[formatos](getting-started.md#formats) no se admiten.

## Una grabación auténtica es sospechosa {#a-genuine-recording-is-suspicious}

Puede pasar: algunas se filtran de forma abrupta a propósito. Lee **¿Qué más
podría explicarlo?** y compárala con otra edición. Además, es el aviso más útil
que existe:
[cuéntanos](https://github.com/sanchezfauste/fauste-audio-inspector/issues) qué
mostró el programa y cómo sabes de dónde viene el archivo. No adjuntes audio con
derechos de autor.

## Un archivo ha cambiado, pero su resultado no {#a-file-has-changed-but-its-result-has-not}

Un resultado se conserva mientras el tamaño y la fecha del archivo sean los
mismos. Elige **Volver a analizar**.

## Comparar de oído no suena {#comparing-by-ear-has-no-sound}

Suena en el dispositivo que usa tu sistema. Elige otro en los ajustes de sonido
del sistema y vuelve a preparar el pasaje.

## Algunos nombres se ven como cuadrados {#some-names-are-shown-as-boxes}

Ninguna fuente de tu sistema tiene esas letras. Instala una que las tenga y
vuelve a abrir el programa. No afecta a nada más.

## Informar de un problema {#reporting-a-problem}

Los registros están en la carpeta `logs`: consulta [Datos y
privacidad](data-and-privacy.md#where). Pueden contener rutas de tus archivos,
así que míralos antes de compartirlos.
