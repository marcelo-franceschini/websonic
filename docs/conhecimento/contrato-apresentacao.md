# Contrato de apresentação fiel

## Objetivo e limites

O Z7 do [plano geral](../plano-geral.md) define a fronteira entre o renderizador fiel e a apresentação. Este documento registra a saída existente da CPU e as condições para uma futura apresentação em GPU. Não define uma API de GPU implementada. A prova de pronto do Z7 também exige testes de contrato na CPU, fora do escopo desta entrega documental.

A camada de apresentação recebe o resultado do jogo em um único sentido. Ela não altera o estado, a lógica ou o tempo do núcleo. Melhorias visuais são futuras e não podem comprometer o modo fiel. A referência de comparação é a imagem da área ativa de 320 por 224 pontos na cor de 9 bits, antes de qualquer conversão para RGB. A conformidade da GPU com a CPU permanece uma prova futura prevista no plano.

## Dados disponíveis na CPU

Em `crates/video/src/quadro.rs`, `Quadro` guarda pontos em ordem de linhas, com largura consultável e altura fixa de 224. Cada ponto é um `u16` cujo valor de cor ocupa os nove bits baixos, de 0 a 511. A ordem dos canais é `BBBGGGRRR`, três bits por canal, conforme `crates/video/src/cor.rs`. A serialização usada no hash escreve dois bytes por ponto em ordem little-endian. O método de escrita por linha exige que quem escreve forneça valores de 9 bits.

A largura clássica é 320. O código também aceita largura par entre 320 e 640 para imagem estendida. Essa extensão não amplia a área de referência de fidelidade. O consumidor deve usar a largura real e não presumir que todo quadro possui 320 colunas. `Renderizador::quadro()` expõe o quadro e o console oferece `imagem_9bits()`. O fechamento avança o renderizador conforme seu modelo de tempo antes de entregar a imagem.

O renderizador compõe planos, sprites e fundo com prioridade e consulta a paleta para produzir a cor final de cada ponto. Os buffers de planos e sprites são intermediários internos, não um contrato público de camadas. A imagem final não identifica a origem, a prioridade, a linha de paleta ou o índice de cor de cada ponto. Também não entrega uma lista de sprites ou um histórico de alterações da CRAM como metadados de apresentação.

## Preservação e apresentação

A apresentação fiel deve conservar os nove bits de cada ponto até a comparação de fidelidade. O transporte para a GPU deve preservá-los sem perda nem interpretação como RGB já convertido. A conversão para RGB é uma etapa posterior de exibição e não substitui a comparação em 9 bits. O console já possui uma saída RGBA que expande os três bits de cada canal para oito e define alfa opaco. Essa saída é útil para exibição, mas não é a referência da comparação.

Alterações de CRAM podem afetar parte de uma linha. O renderizador recompõe a região afetada e pode produzir pontos de CRAM. Logo, uma paleta única por quadro, ou mesmo um único instantâneo por linha, não descreve necessariamente a imagem. O quadro de cores resolvidas preserva o resultado dessas mudanças sem exigir que o consumidor reconstrua seus eventos.

## Propostas futuras

Os [relatórios de pesquisa visual](../relatorios/deep-research-report.md) e [planejamento de realce](../relatorios/Gemini_Planejamento-de-Realce-Visual-WebSonic_20261128-1843.md) discutem filtros, camadas, eventos, identificação de tiles e sprites e outros metadados. São propostas de investigação, não funcionalidades prometidas nem dados já exportados. Qualquer captura adicional precisará de definição e testes próprios, sem alterar o resultado fiel. Realces devem ser opcionais e operar a jusante da referência fiel.

O segundo relatório descreve um `FaithfulBuffer` de 16 bits com cor de 9 bits, modo de sombra ou realce de 2 bits, linha de paleta de 2 bits e índice de cor de 4 bits. Esses campos somam 17 bits quando coexistem. A alternativa mencionada de índice direto de CRAM não resolve por si só a especificação dos demais campos. Não se adota esse empacotamento. Sombra e realce da VDP estão fora do inventário implementado, conforme [vídeo](video.md), e não há aqui definição de formato para esses metadados.

## Evidência e alcance

O código citado define a representação e a composição atuais. [Vídeo](video.md) registra comparações históricas em 9 bits com o oráculo para os corpus `boot-demos` e `lz-agua`, além de seus limites. Elas não provam todas as cenas nem a conformidade de uma GPU futura. As propostas e estimativas dos relatórios não são evidência de implementação, desempenho ou fidelidade.
