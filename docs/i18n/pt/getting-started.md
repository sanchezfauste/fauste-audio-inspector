# Primeiros passos

## Instalação {#install}

Transfira um pacote para o seu sistema da página de
[versões](https://github.com/sanchezfauste/fauste-audio-inspector/releases) do
projeto, quando houver uma versão. Até lá, pode [compilá-lo a partir do
código-fonte](https://github.com/sanchezfauste/fauste-audio-inspector#build-from-source).

Cada pacote traz a janela, o comando `fauste-inspect` e as licenças. Nenhum se
define como o programa que abre a sua música. Cada ficheiro tem ao lado um
`.sha256`. Para verificar uma transferência, execute `sha256sum -c
<file>.sha256` no Linux ou `shasum -a 256 -c <file>.sha256` no macOS.

Os programas não estão assinados, por isso o Windows e o macOS dizem que não
sabem quem os fez.

### Linux {#linux}

| Pacote | Instalar | Remover |
|---|---|---|
| `.deb` (Debian, Ubuntu) | `sudo apt install ./fauste-audio-inspector-<version>-x86_64.deb` | `sudo apt remove fauste-audio-inspector` |
| `.rpm` (Fedora) | `sudo dnf install ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo dnf remove fauste-audio-inspector` |
| `.rpm` (openSUSE) | `sudo zypper install --allow-unsigned-rpm ./fauste-audio-inspector-<version>-x86_64.rpm` | `sudo zypper remove fauste-audio-inspector` |
| AppImage (qualquer distribuição) | `chmod +x fauste-audio-inspector-<version>-x86_64.AppImage`, e execute-o | apague o ficheiro |
| Arquivo (`.tar.gz`) | extraia-o e execute `fauste-audio-inspector` | apague a pasta |

Para atualizar, instale o pacote novo da mesma forma.

- Para computadores ARM, escolha os ficheiros com `aarch64`.
- Precisam de um sistema de 2022 ou posterior (glibc 2.35 ou mais recente).
- Através de uma ligação chamada `fauste-inspect`, o AppImage é o comando.

### Windows {#windows}

Abra o `.msi`. Instala-se só para si e não pede permissões de administrador. Os
seus ficheiros de áudio e pastas passam então a ter o programa no menu: em
**Abrir com** nos ficheiros, e no menu das pastas (no Windows 11, em **Mostrar
mais opções**).

- **Uma janela azul diz que o Windows protegeu o PC:** escolha **Mais
  informações** e depois **Executar mesmo assim**.
- **O Windows 11 bloqueia-o e não oferece executar mesmo assim:** o **Controlo
  Inteligente de Aplicações** está ligado. Não admite exceções, e não deve
  desligá-lo por um só programa: veja primeiro de que o protege (**Segurança do
  Windows › Controlo de aplicações e do browser**).
- **Atualizar:** abra o `.msi` novo. **Remover:** use a lista de programas
  instalados.

O arquivo `.zip` é uma alternativa portátil: extraia-o e execute
`fauste-audio-inspector.exe`.

### macOS {#macos}

Abra o `.dmg` e arraste o programa para **Aplicações**. Da primeira vez, o macOS
recusa-se a abri-lo:

1. Escolha **OK** (ou **Concluído**), não mover para o Lixo.
2. Vá a **Definições do Sistema › Privacidade e segurança**.
3. Ao lado do nome, escolha **Abrir na mesma** e escreva a sua palavra-passe.

O comando está dentro do programa: `/Applications/Fauste Audio
Inspector.app/Contents/MacOS/fauste-inspect`. Para o remover, mova o programa
para o Lixo.

## A primeira análise {#the-first-analysis}

1. Abra o **Fauste Audio Inspector**.
2. Largue alguns ficheiros ou uma pasta inteira na janela, ou use **Adicionar
   ficheiros** e **Adicionar pasta**. A análise começa logo.
3. Escolha uma faixa da lista para ver o seu resultado, as razões e o
   espectrograma.

![A lista de faixas, cada uma com o seu resultado](../../images/guide/list.png)

A seguir: [a janela](window.md) e [o que significa cada resultado](results.md).

## Formatos {#formats}

FLAC, ALAC, WAV, AIFF, CAF, WavPack, Monkey's Audio e DSD (DSF e DSDIFF). MP3,
AAC (M4A), Ogg Vorbis e Opus também são lidos, para dizer o que são.

Não são suportados: WavPack em modo híbrido ou com mais de dois canais, Opus com
mais de dois canais, Monkey's Audio com amostras de vírgula flutuante, nem DSD
comprimido com DST.
