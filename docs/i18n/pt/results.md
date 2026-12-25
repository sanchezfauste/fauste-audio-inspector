# O que significa cada resultado

| Resultado | O que significa |
|---|---|
| **Sem indícios** | As verificações não encontraram nada de invulgar. Não é um certificado: veja [mais abaixo](#what-it-cannot-tell). |
| **Suspeito** | Algo invulgar, que também tem explicações inocentes. |
| **Origem com perdas quase certa** | É muito provável que o áudio tenha passado por um MP3, um AAC ou um Ogg Vorbis. Dois tipos de indícios coincidem. |
| **Danificado** | Falta parte do áudio, ou não é o que foi codificado. |
| **Não avaliado** | Não foi possível verificar. A razão é indicada. |

Nunca diz qual é a probabilidade de um ficheiro não ser autêntico. Isso depende
de quantos ficheiros assim há na sua coleção, e nenhum programa o pode saber.
Mostra o que mediu e como o mesmo resultado se comportou com gravações de origem
conhecida.

## Integridade {#integrity}

A **integridade** diz se o ficheiro está inteiro: **Íntegro**, **Danificado** ou
**Não se pode verificar**. Só FLAC, WavPack e Monkey's Audio guardam o
necessário para afirmar que estão íntegros. Estar íntegro não diz nada sobre a
origem do áudio.

![Uma faixa danificada: o que falta e onde](../../images/guide/damaged.png)

## O que examina {#what-it-looks-at}

- **Corte.** Os formatos com perdas costumam deitar fora os sons mais agudos. Se
  acabam de repente, sempre na mesma frequência, fica anotado. Algumas gravações
  são filtradas assim de propósito, por isso só por si é apenas suspeito.
- **Alinhamento do codec.** Os formatos com perdas cortam o som em blocos curtos
  e arredondam cada um. Isso deixa vestígios, mesmo num FLAC feito a partir
  deles.
- **Altas frequências que se apagam e acendem**, bloco a bloco.
- **Sobreamostragem.** Um ficheiro a 96 kHz cujo som acaba onde acaba o de um CD
  pode ter sido aumentado. Por agora nunca passa de suspeito.
- **DSD feito a partir de um CD.** Um ficheiro DSD (de um SACD) cujo som acaba
  onde acaba o de um CD foi provavelmente feito com áudio como o de um CD.
  Muitas editoras fizeram-no, por isso é apenas suspeito. Todo o DSD tem ruído
  próprio acima do que se ouve.
- **Bits efetivos.** Um ficheiro de 24 bits cujos últimos 8 bits são sempre zero
  contém 16.

## O que não pode dizer {#what-it-cannot-tell}

![Uma faixa sem indícios](../../images/guide/no-indications.png)

**Sem indícios** significa que nada foi encontrado, não que não houvesse nada
para encontrar.

- **Os ficheiros com perdas de alta qualidade, ou cuja frequência de amostragem
  foi mudada depois**, podem passar despercebidos. Os de Opus também, exceto
  pelo corte.
- **A sobreamostragem de 44,1 para 48 kHz, ou feita com um filtro suave.** Nos
  testes nenhuma foi detetada.
- **Quem o fez.** Uma editora pode publicar uma edição autêntica feita com um
  master com perdas. Por isso nunca diz que um ficheiro é falso.

Foi testado com gravações de um só artista: consulte a
[calibração](https://github.com/sanchezfauste/fauste-audio-inspector/blob/master/docs/technical/calibration.md).

## O que fazer com um ficheiro suspeito {#what-to-do-with-a-suspicious-file}

- Compare-o com outra edição, ou com uma cópia do disco.
- Se o comprou, pergunte à loja de onde vem o master.
- Se o que é suspeito é só a frequência de amostragem ou os bits, o ficheiro não
  é pior do que um com a frequência mais baixa ou com menos bits: apenas ocupa
  mais espaço.
- Se está danificado, transfira-o ou copie-o de novo, e guarde o antigo até ter
  verificado o novo.

Um resultado é um indício, não uma prova. Não se baseie só nele para acusar uma
pessoa ou um vendedor, nem para apagar um ficheiro.
