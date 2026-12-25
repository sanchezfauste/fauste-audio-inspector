# Resolução de problemas

## O Windows ou o macOS recusam-se a abri-lo {#windows-or-macos-refuse-to-open-it}

Os programas não estão assinados. Em [Primeiros
passos](getting-started.md#windows) explica-se o que escolher.

## A janela não abre {#the-window-does-not-open}

Precisa de um controlador gráfico com OpenGL 2 ou mais recente. Algumas máquinas
virtuais e ambientes de trabalho remotos não têm nenhum: aí, use [o
comando](command-line.md).

## Largar ficheiros não faz nada {#dropping-files-does-nothing}

Acontece em ambientes Linux com Wayland e sem XWayland. Use **Adicionar
ficheiros** e **Adicionar pasta**.

## Um ficheiro não foi avaliado {#a-file-is-not-assessed}

A razão está na explicação. As habituais são estar em silêncio, ser demasiado
curto ou estar num formato com perdas, onde não há origem com perdas a procurar.
Se não foi possível abri-lo, veja que [formatos](getting-started.md#formats) não
são suportados.

## Uma gravação autêntica é suspeita {#a-genuine-recording-is-suspicious}

Pode acontecer: algumas são filtradas de forma abrupta de propósito. Leia **Que
mais o poderia explicar?** e compare-a com outra edição. É também o aviso mais
útil que existe:
[conte-nos](https://github.com/sanchezfauste/fauste-audio-inspector/issues) o
que o programa mostrou e como sabe de onde vem o ficheiro. Não anexe áudio com
direitos de autor.

## Um ficheiro mudou, mas o seu resultado não {#a-file-has-changed-but-its-result-has-not}

Um resultado é conservado enquanto o tamanho e a data do ficheiro forem os
mesmos. Escolha **Analisar de novo**.

## Comparar de ouvido não tem som {#comparing-by-ear-has-no-sound}

O som sai pelo dispositivo que o seu sistema usa. Escolha outro nas definições
de som do sistema e prepare a passagem de novo.

## Alguns nomes aparecem como quadrados {#some-names-are-shown-as-boxes}

Nenhum tipo de letra do seu sistema tem essas letras. Instale um que as tenha e
abra o programa de novo. Mais nada é afetado.

## Comunicar um problema {#reporting-a-problem}

Os registos estão na pasta `logs`: consulte [Dados e
privacidade](data-and-privacy.md#where). Podem conter caminhos dos seus
ficheiros, por isso veja-os antes de os partilhar.
