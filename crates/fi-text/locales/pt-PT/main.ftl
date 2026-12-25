# Fauste Audio Inspector, Português.
# Written by a machine, and not yet read by a native speaker.

decimal-separator = ,

## The one result of a track

headline-damaged = Danificado
headline-lossy = Origem com perdas quase certa
headline-upsampled = Sobreamostragem quase certa
headline-suspicious = Suspeito
headline-not-assessed = Não avaliado
headline-no-indications = Sem indícios

integrity-intact = Íntegro
integrity-damaged = Danificado
integrity-cannot-be-verified = Não se pode verificar

## What was found, in a sentence

summary-damaged = O ficheiro está danificado: falta parte do áudio ou não é o que foi codificado.
summary-lossy-almost-certain = É muito provável que este áudio tenha sido feito a partir de um ficheiro com perdas ({ $codec }).
summary-lossy-suspicious = Algo neste áudio é típico dos ficheiros com perdas, mas também tem explicações inocentes.
summary-lossy-clean = A verificação da origem com perdas não encontrou nada de estranho.
summary-lossy-format = Este ficheiro está num formato com perdas, por isso não há que lhe procurar uma origem com perdas.
summary-upsampled-almost-certain = É muito provável que este áudio tenha sido feito a { $source } kHz e depois elevado a { $rate } kHz.
summary-upsampled-suspicious = Este áudio pode ter sido feito a { $source } kHz e depois elevado a { $rate } kHz.
summary-dsd-from-pcm = Este áudio pode ter sido feito a { $source } kHz e depois convertido para DSD.
summary-padded = Só { $used } dos seus { $stated } bits têm informação.
summary-no-indications = As verificações não encontraram nada de estranho. Isso não prova de onde vem o áudio.
summary-not-assessed-lossy = Não foi possível verificar se tem uma origem com perdas: { $reason }
summary-not-assessed-upsampled = Não foi possível verificar a sobreamostragem: { $reason }

reason-unknown-format = não se sabe se este formato é sem perdas.
reason-too-short = a faixa é demasiado curta.
reason-too-quiet = a faixa está em silêncio ou quase.
reason-no-high-sound = tem muito pouco som nas altas frequências que são examinadas.
reason-repeating = o seu som repete-se com tanta exatidão que o acaso pareceria um indício.
reason-too-damaged = há muito pouco áudio seguido sem danos.
reason-rate-not-covered = a verificação não cobre esta frequência de amostragem.
reason-rate-too-low = não é habitual elevar algo mais baixo a esta frequência de amostragem.

## Evidence

evidence-cutoff = O som acaba abruptamente em { $khz } kHz.
evidence-framing = Há vestígios como os da codificação { $codec }, todos com o mesmo alinhamento.
evidence-framing-certain = Há vestígios de codificação { $codec }, todos com o mesmo alinhamento.
evidence-holes = As altas frequências, a partir de { $khz } kHz, desligam-se e ligam-se por blocos.
evidence-wall-empty = O som termina onde acaba o de uma gravação a { $source } kHz, e acima não há nada.
evidence-wall = O som termina onde acaba o de uma gravação a { $source } kHz, embora acima reste alguma coisa.
evidence-dsd-wall = O som termina onde acaba o de uma gravação a { $source } kHz. Acima há, no máximo, o ruído próprio do DSD.
evidence-padded = { $unused ->
    [one] O bit mais baixo de cada amostra é zero.
   *[other] Os { $unused } bits mais baixos de cada amostra são zero.
}
evidence-gap = Falta áudio entre { $from } e { $to }.
evidence-gap-short = Faltam { $ms } ms de áudio em { $at }.
evidence-corrupt = Há dados danificados em { $at }.
evidence-truncated = O ficheiro acaba antes do tempo: há { $decoded } de { $expected }.
evidence-truncated-short = O ficheiro acaba antes do tempo: faltam os últimos { $ms } ms.
evidence-incomplete = O ficheiro deveria durar { $expected }, mas só foi possível ler { $decoded }.
evidence-incomplete-short = Não foi possível ler os últimos { $ms } ms do ficheiro.
evidence-non-finite = { $count ->
    [one] Uma amostra não é um número válido, em { $at }.
   *[other] { $count } amostras não são números válidos, a primeira em { $at }.
}
evidence-checksum = O áudio não é o que foi codificado: a soma de verificação não coincide.
evidence-more-faults = { $count ->
    [one] Há mais uma falha.
   *[other] Há mais { $count } falhas.
}

share-throughout = Encontrado em { $parts } das { $of } partes analisadas ({ $percent } %), ao longo de toda a faixa.
share-between = Encontrado em { $parts } das { $of } partes analisadas ({ $percent } %), entre { $from } e { $to }.

## What else could explain it

alternative-cutoff = A gravação foi filtrada na masterização, ou vem de uma fonte antiga ou de rádio.
alternative-framing = A própria editora publicou-a a partir de um master com perdas, ou usou uma amostra com perdas na mistura.
alternative-holes = Foi usada uma porta de ruído ou uma forte redução de ruído, ou a música é sintética e muito espaçada.
alternative-wall = Foi gravado ou masterizado à frequência mais baixa, ou não tem som em frequências tão altas.
alternative-dsd-wall = A própria editora fez assim muitos SACD, a partir do seu master digital. Não é um defeito: o disco contém o que o master tinha.
alternative-padded-16 = Um master de 16 bits foi entregue num ficheiro maior. O som é o mesmo.
alternative-padded = Foi gravado ou processado com { $used } bits e guardado em { $stated }. O som é o mesmo.
alternative-damaged = A transferência ou a cópia foi interrompida, ou o disco tem erros.

## What you can do

advice-compare = Compare-o com outra edição, ou com uma extração do disco.
advice-ask = Se o comprou, pergunte à loja de onde vem o seu master.
advice-original-rate = Se for assim, não é preciso substituí-lo: contém o mesmo que um ficheiro à frequência mais baixa, ocupando mais espaço.
advice-again = Volte a transferir ou a copiar o ficheiro, e guarde este até verificar o novo.
advice-nothing = Não é preciso fazer nada.
advice-other-check = A sua origem ainda pode ser verificada de outras formas, como comparando-o com outra edição.

## What the result cannot rule out

limit-high-bitrate-lossy = Os ficheiros com perdas de alta qualidade podem deixar demasiado poucos vestígios para serem notados.
limit-resampled-lossy = Uma mudança de frequência de amostragem apaga a maioria dos vestígios de um ficheiro com perdas.
limit-not-covered-codecs = Não há uma verificação específica para alguns codecs, como o Opus.
limit-framing-not-covered = Acima de 48 kHz não se procuram vestígios de codecs, só um corte.
limit-hidden-padding = Uma mudança de volume ou ruído acrescentado podem esconder que um ficheiro tinha menos bits.
limit-gentle-upsampling = Não se nota a sobreamostragem com um filtro suave, nem a de uma fonte sem altas frequências.
limit-dsd-noise = Todo o DSD tem ruído acima do que se ouve: a partir de uns 25 kHz em DSD64, e mais acima nos outros. Não é um defeito, mas pode esconder o que mais houver.
limit-dsd-source = Não se nota o DSD feito a partir de uma gravação digital de alta frequência de amostragem, ou com um filtro suave.
limit-coverage = Foi possível examinar { $parts } das { $of } partes da faixa.
limit-intact = Íntegro só significa que o ficheiro contém o que nele foi codificado, viesse de onde viesse.
limit-cannot-be-verified = O ficheiro não tem uma soma de verificação do seu áudio, por isso não se pode excluir uma pequena alteração. A maioria dos formatos não a tem.

## How reliable the result is

calibration-lossy = { $count ->
    [0] Em testes com { $tracks } faixas genuínas de { $albums } álbuns, nenhuma deu este resultado.
   *[other] Em testes com { $tracks } faixas genuínas de { $albums } álbuns, este resultado saiu { $count } vezes.
}
calibration-one-artist = Todas eram de um só artista. Não foi testada outra música, que poderia comportar-se de outra forma.
calibration-filtered = Mas, ao aplicar um filtro abrupto em 20 kHz a essas mesmas faixas, todas o deram.
calibration-other-format = Não foram testadas gravações genuínas como esta: todas eram a 44,1 kHz e 16 bits.
calibration-upsampled = A verificação da sobreamostragem não foi testada com gravações genuínas de alta resolução.

## Files that could not be analysed

error-io = Não foi possível ler o ficheiro: { $error }
error-unsupported = O formato não é suportado.
error-stereo-flac-32 = O FLAC estéreo de 32 bits ainda não é suportado.
error-hybrid-wavpack = O WavPack com perdas, ou com ficheiro de correção, não é suportado.
error-multichannel-wavpack = O WavPack com mais de dois canais não é suportado.
error-dsd-wavpack = O DSD dentro de WavPack não é suportado.
error-float-monkeys-audio = Monkey's Audio com amostras em vírgula flutuante não é suportado.
error-compressed-dsd = O DSD comprimido com DST não é suportado.
error-multichannel-opus = O Opus com mais de dois canais não é suportado.
error-no-audio = O ficheiro não tem áudio.
error-malformed = O ficheiro está mal formado: { $error }
error-crashed = Não foi possível analisar o ficheiro devido a um erro da aplicação.
error-changed = O ficheiro mudou desde que foi analisado. Analise-o de novo.
error-no-window =
    Não foi possível abrir a janela: { $error }
    Precisa de um controlador gráfico com OpenGL 2 ou mais recente, que falta em algumas máquinas virtuais e ambientes de trabalho remotos. O comando fauste-inspect funciona sem ele.

## Headings of the explanation

heading-why = Porquê?
heading-alternatives = Que mais o poderia explicar?
heading-advice = O que posso fazer?
heading-limits = O que isto não pode excluir
heading-calibration = Até que ponto é fiável?

## Worth a listen: what may be damage in the sound itself

heading-listen = Vale a pena ouvir
heading-album = O seu álbum
summary-worth-a-listen = Não se encontrou nada de estranho sobre a origem do áudio, mas há algo que vale a pena ouvir.
listen-dropouts = { $count ->
    [one] O som cai em silêncio total por um instante em { $times }. Pode ser um salto de uma má cópia, ou parte da música.
   *[other] O som cai em silêncio total por um instante { $count } vezes: { $times }. Podem ser saltos de uma má cópia, ou parte da música.
}
listen-dropouts-habit = O som cai em silêncio total por um instante { $count } vezes. Tantas costumam ser parte da música.
listen-stuck = { $count ->
    [one] A onda fica parada por um instante em { $times }. Pode ser um erro de uma cópia, ou parte da música.
   *[other] A onda fica parada por um instante { $count } vezes: { $times }. Podem ser erros de uma cópia, ou parte da música.
}
listen-stuck-habit = A onda fica parada por um instante { $count } vezes. Tantas costumam ser parte da música.
listen-clicks = { $count ->
    [one] Pode haver um estalido em { $times }: uma só amostra está fora do lugar.
   *[other] Pode haver { $count } estalidos: { $times }. Em cada um, uma só amostra está fora do lugar.
}
listen-clicks-habit = Há { $count } amostras isoladas fora do lugar. Tantas costumam ser parte da música, ou vir de um disco de vinil.

## How a track was mastered

heading-mastering = Como está masterizado?
mastering-silent = A faixa está em silêncio, por isso não há nada para medir.
mastering-too-short = A faixa é demasiado curta, ou tem muito pouco som, para medir a sua gama dinâmica.
mastering-pushed = Os seus picos sobressaem pouco do resto do som: soa alto, com uma gama dinâmica baixa. É habitual na música forçada para soar alto.
mastering-narrow = Os seus picos sobressaem pouco do resto do som: tem uma gama dinâmica baixa. Também são assim os sons sustentados, como os de um órgão.
mastering-moderate = Os seus picos sobressaem um pouco do resto do som: tem uma gama dinâmica média.
mastering-wide = Os seus picos sobressaem muito do resto do som: tem uma gama dinâmica alta. É habitual quando o volume não foi forçado.
mastering-clipped = { $count ->
    [one] O topo da onda está cortado a direito num sítio, em { $at }. Pode ouvir-se como aspereza, ou ser de propósito.
   *[other] Os topos da onda estão cortados a direito em { $count } sítios, o primeiro em { $at }. Pode ouvir-se como aspereza, ou ser de propósito.
}
mastering-over-limit = Entre as suas amostras, a onda passa o limite em { $db } dB, em { $at }. Alguns equipamentos distorcem aí.
mastering-samples-over-limit = A onda passa o limite em { $db } dB, em { $at }. Alguns equipamentos distorcem aí.
mastering-mono = Os dois canais são idênticos: é mono, guardado como estéreo.
mastering-silent-left = O canal esquerdo está em silêncio do princípio ao fim.
mastering-silent-right = O canal direito está em silêncio do princípio ao fim.
mastering-quieter-left = O canal esquerdo soa, em média, { $db } dB mais baixo do que o direito.
mastering-quieter-right = O canal direito soa, em média, { $db } dB mais baixo do que o esquerdo.
mastering-opposite = Os canais anulam-se em parte: pode soar oco em estéreo e perder muito em mono.
mastering-offset = A onda está descentrada em { $percent } % da escala. Não se ouve, mas deixa menos espaço para os picos.
album-mastering = A gama dinâmica do conjunto é DR { $dr }. As suas faixas vão de { $low } a { $high } LUFS.

## A folder and its papers (rip logs and checksum files)

album-matches = Coincide com o que foi registado
album-matches-note = O áudio não mudou desde essa extração. Isto não diz se a extração era boa, nem como o disco foi feito.
album-matches-line = { $count ->
    [one] { $paper }: o áudio da sua única faixa é exatamente o que regista.
   *[other] { $paper }: o áudio das suas { $count } faixas é exatamente o que regista.
}
album-matches-in-part = Coincide em parte
album-matches-part-line = { $paper }: o áudio de { $count } das suas { $total } faixas é exatamente o que regista.
album-others = Também regista que outras { $count } extrações eram iguais.
album-files-match-line = { $count ->
    [one] { $paper }: o único ficheiro que nomeia é exatamente o que regista.
   *[other] { $paper }: os { $count } ficheiros que nomeia são exatamente os que regista.
}
album-differs = Diferente do que foi registado
album-differs-note = Também o explicam um ficheiro danificado, uma mudança de volume, um silêncio aparado, outra prensagem do disco ou um registo trazido de outra cópia.
album-differs-line = { $paper }: o áudio não é o que regista em: { $tracks }.
album-differs-rest = { $count ->
    [one] Noutra faixa é.
   *[other] Noutras { $count } é.
}
album-other-audio-line = { $paper } fala de outro áudio: nenhuma faixa daqui é o que regista.
album-not-found-line = { $paper }: nenhuma das faixas que foi possível comparar é uma das que regista. Não há tantas como diz, ou algumas não puderam ser lidas, por isso não prova nada.
album-disc-differs-line = { $paper }: só tem uma soma para todo o disco, e não é a destes ficheiros juntos. Bastam umas pausas guardadas de outra forma, por isso não prova nada.
album-files-differ = Ficheiros alterados desde então
album-files-differ-note = Basta editar as etiquetas de um ficheiro para o alterar. Isso não significa que o seu som tenha mudado.
album-files-differ-line = { $paper }: estes ficheiros não são exatamente os que regista: { $tracks }.
album-nothing = Nada para comparar
album-nothing-line = { $paper }: aqui não há nada que se possa comparar com ele. Os registos de extração só falam de áudio com qualidade de CD.
album-nothing-files-line = { $paper }: nenhum dos ficheiros daqui pôde ser comparado com ele.
album-paper-too-large = { $paper } não foi lido: é demasiado grande.
album-paper-unreadable = Não foi possível ler { $paper }.
album-missing = { $count ->
    [one] { $paper } também fala de uma faixa que não está aqui: { $tracks }.
   *[other] { $paper } também fala de { $count } faixas que não estão aqui: { $tracks }.
}
album-missing-files = { $count ->
    [one] { $paper } também nomeia um ficheiro que não está aqui.
   *[other] { $paper } também nomeia { $count } ficheiros que não estão aqui.
}
album-ends-unknown = O AccurateRip deixa de fora os primeiros e os últimos instantes de um disco (um quinze avos de segundo), e { $paper } não os confirma em: { $tracks }.
album-extra = { $paper } não diz nada sobre: { $tracks }.
album-not-compared = Não puderam ser comparadas com { $paper }: { $tracks }.
album-cut = Vale a pena ouvir
album-cut-at-end = O som interrompe-se de repente no fim de: { $tracks }. Podem estar incompletas, ou acabar assim de propósito.
album-not-alike = Nem todas iguais
album-odd-format = Não têm o formato das outras: { $tracks }.
album-odd-rate = Não têm a frequência de amostragem das outras: { $tracks }.
album-odd-bits = Não têm os bits das outras: { $tracks }.
album-odd-lossy = A verificação da origem com perdas não deu o resultado das outras em: { $tracks }.

## Command line

cli-about = Examina ficheiros de áudio e explica o que o seu som mostra. Os ficheiros são apenas lidos, e nada sai deste computador.
cli-paths = Ficheiros, ou pastas com todo o seu conteúdo
cli-why = Explicar cada resultado por completo
cli-lang = Língua dos resultados: { $languages }
cli-jobs = Ficheiros analisados ao mesmo tempo
cli-help = Mostrar esta ajuda
cli-version = Mostrar a versão
cli-exit-codes = Código de saída: 0 se nada foi encontrado ou um ficheiro não pôde ser avaliado, 1 se um ficheiro é suspeito ou está danificado, ou o seu áudio não é o que consta num registo de extração, 2 se algum não pôde ser analisado.
cli-no-audio = Aqui não há ficheiros de áudio.
cli-unknown-language = Não há a língua { $tag }. São estas: { $languages }
cli-folder = Pasta { $name }
cli-not-analysed = Não analisado

## The window

app-add-files = Adicionar ficheiros
app-add-folder = Adicionar pasta
app-cancel = Cancelar
app-clear = Esvaziar a lista
app-again = Analisar de novo
app-remove = Retirar da lista
app-remove-help = O ficheiro em si não é alterado.
app-progress = { $done } de { $all }
app-listing = A ler pastas…
app-empty-title = Largue aqui um álbum ou alguns ficheiros
app-empty-text = São examinados neste computador, e nunca alterados.
app-drop = Largue para adicionar
app-choose = Escolha uma faixa para ver o seu resultado.
app-show = Mostrar
app-show-help = Mostrá-lo no espectrograma
app-waiting = Em espera
app-waiting-text = Este ficheiro está à espera de ser analisado, ou está a ser analisado agora.
app-cancelled = Cancelado
app-cancelled-text = A sua análise foi cancelada. Adicione-o outra vez para o analisar.
app-audio-files = Ficheiros de áudio
app-integrity = Integridade: { $result }
app-integrity-kept = Integridade: { $result }, da última vez que foi lido

app-channels = Canais
app-channel-mean = Todos os canais
app-channel = Canal { $n }
app-zoom-in = Ampliar o tempo
app-zoom-out = Reduzir o tempo
app-zoom-in-hz = Ampliar a frequência
app-zoom-out-hz = Reduzir a frequência
app-zoom-reset = Mostrar tudo
app-spectrogram = Espectrograma
app-spectrogram-help = O tempo da esquerda para a direita, a frequência de baixo para cima; quanto mais claro, mais forte. A roda amplia o tempo, Ctrl e a roda ampliam a frequência, e arrastar move. Com o teclado: + e − para o tempo, Page Up e Page Down para a frequência, as setas para mover e 0 para ver tudo.
app-spectrogram-working = A calcular o espectrograma…
app-spectrogram-closer-failed = O espectrograma não pode ser mostrado mais de perto: { $error }
app-spectrogram-crashed = houve um erro na aplicação.
app-spectrogram-failed = O espectrograma não pode ser mostrado: { $error }
app-readout = { $time } · { $khz } kHz · { $db } dBFS

app-loudness = Sonoridade
app-loudness-picture = Sonoridade ao longo da faixa, entre { $low } e { $high } LUFS
app-spectrum = Espectro médio
app-spectrum-picture = Espectro médio, com mais som à volta de { $hz }
app-picture-nothing = Não há nada para desenhar: a faixa está em silêncio ou é demasiado curta, ou o seu formato não pode ser medido.
app-whole-track = Toda a faixa

app-close = Fechar
app-settings = Definições
app-language = Língua
app-language-system = A do sistema
app-threads = Ficheiros analisados ao mesmo tempo
app-threads-automatic = Automático
app-threads-help = Menos ficheiros ao mesmo tempo deixam o computador mais livre para outras coisas. A mudança vale para os ficheiros que adicionar depois.
app-range-low = Espectrograma, nível mais escuro
app-range-high = Espectrograma, nível mais claro
app-find = Procurar por nome
app-show-what = O que mostrar
app-show-all = Tudo ({ $n })
app-show-attention = Requer atenção ({ $n })
app-show-listen = Vale a pena ouvir ({ $n })
app-show-not-assessed = Não avaliado ({ $n })
app-nothing-found = Nenhuma faixa coincide.
app-keep-list = Guardar a lista para a próxima vez
app-keep-list-help = A lista é guardada neste computador, com os caminhos do que adicionou. As suas pastas são lidas de novo de cada vez.
app-stored = Resultados guardados
app-stored-help = Os resultados são guardados neste computador para não voltar a analisar um ficheiro que não mudou. Não contêm nomes.
app-stored-none = Não há nenhum
app-stored-forget = Esquecê-los ({ $mb } MB)
app-settings-unsaved = As definições não podem ser guardadas, e durarão até fechar a aplicação: { $error }
app-settings-unreadable = Não foi possível ler as definições guardadas, por isso usam-se as habituais.
app-about = Acerca de
app-version = Versão { $version }
app-licence = Licença:
app-disclaimer-evidence = Um resultado é um indício, não uma prova. A aplicação descreve como é um sinal; não pode saber quem fez um ficheiro, nem porquê. Não se baseie só num resultado para acusar uma pessoa ou um vendedor, pedir um reembolso ou deitar fora um ficheiro.
app-disclaimer = Desenvolvido com uma ajuda importante de ferramentas de IA. Pode conter erros e não tem qualquer garantia: use-o por sua conta e risco.
app-notices = Inclui estes componentes e bibliotecas de Rust de código aberto, cada um com a sua licença:
app-notices-open = Licenças das bibliotecas

heading-figures = Todos os números

figure-length = Duração
figure-checksum = Soma de verificação
figure-cutoff = Frequência de corte
figure-framing = Alinhamento do codec
figure-holes = Buracos nas altas frequências
figure-wall = Sobreamostragem
figure-bits = Bits efetivos
figure-framing-parts = Partes examinadas para o alinhamento do codec
figure-cutoff-parts = Partes examinadas para o corte
figure-dr = Gama dinâmica (DR)
figure-loudness = Sonoridade
figure-loudest = Os 3 segundos mais fortes
figure-loudness-range = Gama de sonoridade (LRA)
figure-true-peak = Pico real
figure-sample-peak = Pico das amostras
figure-plr = Da sonoridade ao pico (PLR)
figure-clipping = Picos cortados
figure-correlation = Semelhança dos canais (de −1 a 1)
figure-balance = Canal esquerdo em relação ao direito
figure-offset = Onda descentrada
figure-quietest = Momento mais baixo
figure-thresholds = Versão da calibração
figure-none = não encontrado
figure-not-examined = não examinado

value-checksum-match = coincide
value-checksum-mismatch = não coincide
value-checksum-missing = não pôde ser comparada
value-cutoff = { $khz } kHz, cai { $db } dB
value-framing = { $codec }, pontuação { $score }
value-from = a partir de { $khz } kHz
value-at = { $value }, em { $at }
value-clipping = { $count ->
    [one] 1 sítio, de { $longest } amostras
   *[other] { $count } sítios, até { $longest } amostras
}
value-of = { $parts } de { $of }

format-bits = { $count } bits
format-pcm = PCM
format-float = vírgula flutuante

## Terms explained. The words are separated by bars.

term-lossy = com perdas
term-lossy-help = Os formatos com perdas, como MP3 e AAC, deitam fora parte do som para ocupar menos. Não volta quando o ficheiro é convertido para um formato sem perdas.
term-dsd = DSD
term-dsd-help = A forma como os discos SACD guardam o som: amostras de um só bit, milhões de vezes por segundo. É examinado depois de convertido em amostras normais.
term-upsampling = sobreamostragem|elevado a
term-upsampling-help = Mudar o áudio para uma frequência de amostragem mais alta do que a que tinha. O ficheiro cresce e não se ganha nenhum detalhe.
term-traces = vestígios
term-traces-help = Os codecs arredondam o som de uma forma própria. Esse arredondamento ainda pode ser medido depois de converter o ficheiro para outro formato.
term-alignment = mesmo alinhamento
term-alignment-help = Os codecs cortam o som em blocos iguais. Os seus vestígios só se veem ao ler o ficheiro a partir de onde começam esses blocos, por isso encontrá-los sempre no mesmo sítio dificilmente é um acaso.
term-cutoff = acaba abruptamente|corte
term-cutoff-help = A frequência acima da qual não há som. Os formatos com perdas costumam cortar os sons mais agudos, os mais difíceis de ouvir. Algumas gravações também são filtradas assim.
term-khz = kHz
term-khz-help = Milhares de vibrações por segundo. Quantas mais, mais agudo é o som. Os jovens ouvem até uns 20 kHz, e os adultos menos.
term-checksum = soma de verificação
term-checksum-help = Um número calculado a partir do áudio quando o ficheiro foi feito. Se o áudio mudar, deixa de coincidir.
term-bits = bits
term-bits-help = Com que finura é guardada cada amostra. Um CD usa 16. Ter mais só baixa um ruído que já é muito fraco.
term-master = master|masterizado|masterização
term-master-help = A versão final de uma gravação, a partir da qual se fazem as cópias.
term-dynamics = gama dinâmica
term-dynamics-help = Quanto os picos sobressaem das passagens mais fortes. Uma baixa soa densa e uniforme; uma alta deixa mais espaço à percussão e aos ataques. Nenhuma é melhor por si só.
term-dr = DR
term-dr-help = A gama dinâmica em decibéis, como é publicada para muitos álbuns. Pode ser comparada entre edições do mesmo álbum. Um vinil ou uma cópia filtrada podem dar um número mais alto com o mesmo master.
term-lufs = LUFS
term-lufs-help = A unidade da sonoridade tal como é percebida. Mais perto de zero é mais forte. Os serviços de streaming costumam reproduzir à volta de −14.
term-lra = LRA
term-lra-help = Gama de sonoridade: quanto muda a sonoridade ao longo da faixa, entre as passagens baixas e as fortes.
term-dbtp = dBTP
term-dbtp-help = O ponto mais alto da onda depois de convertida em som, também entre amostras. Acima de 0, alguns equipamentos distorcem.
term-mono = mono
term-mono-help = O mesmo som nas duas colunas. Muitas gravações antigas são assim.

# Below a saved report or picture.
report-signature = Fauste Audio Inspector { $version } · Indícios, não provas

# Saving a result.
app-save = Guardar
app-save-track = Relatório desta faixa
app-save-album = Relatório do seu álbum
app-save-picture = Imagem
app-saving = A guardar…
app-saved = Guardado em { $place }
app-not-saved = Não foi possível guardar: { $error }

## Comparar de ouvido

app-listen = Comparar de ouvido
app-listen-help = Ouça uma passagem desta faixa ao lado de outra versão. Entre as duas só muda o som.
app-listen-start = Passagem desde
app-listen-with = Comparar com
app-listen-mp3 = O seu MP3 a { $kbps } kbps
app-listen-prepare = Preparar
app-listen-preparing = A preparar…
app-listen-free = Ouça-as as vezes que quiser: A é esta faixa e B é { $other }.
app-listen-mp3-name = o seu MP3 a { $kbps } kbps
app-listen-stop = Parar
app-listen-volume = Volume
app-listen-converted = As duas ouvem-se a { $khz } kHz. O que tem outra frequência é convertido.
app-listen-levelled = A de maior volume é baixada até igualar a outra.
app-listen-start-test = Começar o teste cego
app-listen-change = Escolher outra coisa
app-listen-test-help = Em cada ronda, X é A ou B ao acaso. Diga qual das duas. No fim saberá como correu.
app-listen-round = Ronda { $n } de { $rounds }
app-listen-x-is-a = X é A
app-listen-x-is-b = X é B
app-listen-leave = Deixar o teste
app-listen-score = Acertou { $right } de { $rounds }.
app-listen-chance = Quem responde ao acaso faz igual ou melhor em { $percent } % das vezes.
app-listen-told = Distingue-as nesta passagem e com este equipamento.
app-listen-maybe = Provavelmente distingue-as. Outro teste daria mais segurança.
app-listen-not = Isto não mostra que as distinga. Também não demonstra que não haja nada para ouvir.
app-listen-again = Outro teste
app-listen-lost = O dispositivo de som deixou de responder.
listen-error-channels = Só se podem comparar faixas de um ou dois canais.
listen-error-short = A passagem dura menos de um segundo.
listen-error-silence = A passagem está em silêncio. Escolha outra.
listen-error-rate = Só as faixas a 32, 44,1 ou 48 kHz podem ser comparadas com o seu MP3. Compare-a com outra faixa.
listen-error-strange = Um dos ficheiros declara uma frequência de amostragem, ou contém um nível, que nenhum som tem.
listen-error-crashed = Não foi possível preparar os dois sons devido a um erro da aplicação.
listen-error-different = Não parecem a mesma gravação, ou começam com mais de dois segundos de diferença.
listen-error-encoder = Não foi possível fazer o MP3: { $error }
listen-error-no-device = Não há nenhum dispositivo de som.
listen-error-device = O dispositivo de som não funciona: { $error }
