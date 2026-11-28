# Prompt de pesquisa: técnicas de realce visual para o WebSonic

Cole o texto abaixo da linha numa ferramenta de pesquisa profunda.

---

## Papel e objetivo

Você é um pesquisador de computação gráfica especializado em jogos 2D de 16 bits e em renderização para a web. Pesquise, compare e recomende as melhores técnicas para deixar o Sonic the Hedgehog (Mega Drive, 1991) mais bonito, sem mudar nada do jogo. O dono do projeto quer escolher a técnica olhando imagens de comparação. Por isso, além de recomendar, você define como gerar essas imagens no próprio projeto.

Esta é só a pesquisa. A implementação vem muito depois, quando o jogo estiver 100% fiel ao original.

## Contexto do projeto

- O WebSonic é uma recriação 100% determinística do Sonic 1 em Rust, compilada para WebAssembly e jogada no navegador. Ele não é um emulador: o jogo foi reescrito rotina por rotina, e a fidelidade é provada quadro a quadro contra um emulador de referência.
- O jogador fornece a própria ROM. Gráficos, paletas e fases são lidos dela na hora de jogar.
- O renderizador fiel roda na CPU e reproduz o chip de vídeo do Mega Drive (VDP). Ele gera um quadro de 320x224 pontos, em cor de 9 bits (3 bits por canal, 512 cores possíveis), linha por linha, e aplica as mudanças feitas no meio do quadro. Por dentro, ele já monta por linha os dois planos de fundo (A e B) e os sprites, com bit de prioridade, número da paleta e índice da cor.
- Hoje o site envia o quadro de 9 bits para a GPU (WebGL2), que só converte as cores e amplia em escala inteira. O plano é passar a apresentação para Rust, com `wgpu` (WebGPU, com WebGL2 como reserva).
- O que o Sonic 1 usa do Mega Drive:
  - modo de 320x224;
  - dois planos com rolagem por linha (o paralaxe da Green Hill);
  - até 80 sprites, 20 por linha;
  - 4 paletas de 16 cores;
  - troca da paleta inteira no meio da tela, na linha da água da Labyrinth;
  - rotação do special stage calculada pelo próprio jogo, porque o hardware não gira imagem.
- No console real, a conversão de 9 bits para RGB não é linear, e cada emulador a faz de um jeito. Vários jogos de Mega Drive contam com o borrão do vídeo composto para misturar padrões de pontos (dithering) e simular transparência.
- Depois do Sonic 1 vêm, nesta ordem: Sonic 2, Sonic 3 & Knuckles, Sonic CD (Mega-CD) e Knuckles' Chaotix (32X, que também desenha polígonos). Uma técnica que serve a todos vale mais.

## Restrições que não se negociam

1. **O jogo não muda.** O realce atua só na apresentação. Ele nunca escreve no estado do jogo e vem desligado por padrão. O modo fiel continua disponível, e o relatório de fidelidade sempre roda com todo realce desligado.
2. **Nada derivado da ROM sai da máquina do jogador.** O repositório e o site são públicos e não podem conter gráficos do jogo nem nada derivado deles, como sprites ampliados, texturas geradas a partir dos tiles ou modelos treinados com eles. Qualquer arte derivada da ROM é gerada no navegador do jogador, na carga ou durante o jogo, e fica no computador dele. Um pacote de arte feito por terceiros só pode entrar como arquivo que o próprio jogador fornece.
3. **Plataforma:** navegadores atuais de desktop, WebAssembly, Rust com `wgpu`. O site fica no GitHub Pages, que não permite os cabeçalhos COOP e COEP, então não há threads nem memória compartilhada no WebAssembly. Compute shaders do WebGPU podem ser usados, com uma reserva viável em WebGL2 ou a técnica marcada como "só WebGPU".
4. **Desempenho:** o jogo roda a 60 Hz exatos. Vídeo, som e lógica precisam caber em 16,67 ms por quadro. O alvo é 1080p numa GPU integrada comum e 4K numa GPU dedicada de entrada.
5. **Licença:** o código do projeto vai ser 0BSD. Implementações em GPL ou LGPL só servem para entender a técnica, nunca para copiar. Prefira artigos e código com licença permissiva. Informe a licença de cada implementação citada.
6. **Convivência com as fases seguintes:** antes ou junto com o realce virão a imagem acima de 60 fps com interpolação e a tela em qualquer resolução (widescreen e ultrawide). A técnica precisa funcionar com as duas.

## O que pesquisar

Cubra estas famílias. Inclua técnicas que eu não listei, se forem relevantes.

1. **Filtros de ampliação de pixel art em tempo real:** escala inteira com borda nítida, bilinear com nitidez, família xBR (xBR, xBRZ, Super-xBR), ScaleFX, HQx, OmniScale, MMPX, Scale2x e outros. Diga quais tratam bem bordas de 45 graus, gradientes, texto pequeno e dithering.
2. **Substituição de tiles e sprites (pacotes HD):** sistemas que trocam cada tile, identificado pelo desenho e pela paleta, por uma versão em alta resolução, como os HD Packs do Mesen no NES. Cubra o formato, a identificação por hash, os tiles animados por DMA e as trocas de paleta. Veja como isso convive com a restrição 2.
3. **Ampliação por IA feita no navegador do jogador:** modelos de super-resolução para pixel art (por exemplo, os catalogados no OpenModelDB e as variantes do Real-ESRGAN), aplicados aos tiles e sprites na carga, com WebGPU (ONNX Runtime Web ou outro meio). Cubra a qualidade, o tempo de processamento, o tamanho do modelo e a licença dos pesos.
4. **Efeitos de exibição:** simulação de CRT (crt-royale, crt-guest-advanced, CRT-Lottes e outros), sinal NTSC composto, filtros que juntam dithering e falsa transparência (como o mdapt), grade de LCD e bloom.
5. **Re-renderização a partir do estado do jogo:** desenhar em alta resolução o que o jogo calcula, em vez de ampliar a imagem pronta. Exemplos: o HD Mode 7 do bsnes-hd, e o special stage do Sonic 1 girado em alta resolução a partir dos dados da RAM. Cubra o que isso exige do renderizador.
6. **Cores:** curvas de conversão de 9 bits para RGB medidas no hardware, paletas alternativas e correção de cor.
7. **Iluminação e profundidade:** mapas de normais gerados a partir de sprites, profundidade por camada, oclusão e sombras. Marque quando a técnica se afasta do estilo original.
8. **Combinações:** a ordem das etapas quando há várias. Por exemplo: juntar dithering, depois ampliar, depois aplicar o CRT.
9. **Referências de Sonic:** como lidam com o visual os remasters oficiais com o Retro Engine (incluindo o Sonic Origins), o Sonic 3 A.I.R. e outros projetos de fãs bem conhecidos. Verifique as opções de vídeo de cada um em vez de supor.

## Critérios de avaliação

Para cada técnica, avalie:

- **Qualidade em pixel art de 16 bits:** respeito à intenção do artista, bordas, gradientes e dithering.
- **Artefatos nos casos difíceis:** números e letras do HUD, sprites pequenos, bordas entre tiles, transparência por dithering, troca de paleta no meio do quadro e a rotação do special stage.
- **Estabilidade com movimento:** sem cintilar com a rolagem, com tiles animados e com a interpolação acima de 60 fps.
- **Custo:** milissegundos por quadro na GPU, em 1080p e 4K, em GPU integrada e dedicada. Se não houver medição publicada, dê uma estimativa e diga em que ela se baseia.
- **Viabilidade:** em WGSL com `wgpu`, e numa reserva em WebGL2.
- **Entradas necessárias:** só a imagem final, ou camadas separadas, índices de paleta, IDs de tile e de sprite, ou o estado do jogo.
- **Esforço de implementação e maturidade.**
- **Licença** das implementações conhecidas.
- **Serventia para os outros jogos**, incluindo os polígonos do 32X.

## Entregáveis

1. **Resumo executivo:** as 5 técnicas recomendadas e a melhor para cada perfil de visual: "CRT da época", "nítido moderno", "suave em alta definição" e "parece remaster".
2. **Catálogo:** uma tabela com todas as técnicas estudadas e uma coluna para cada critério.
3. **Ficha de cada técnica do top 5:** como funciona, em palavras simples para quem não é da área; por que serve ao Sonic; riscos; custo; licença; implementações; exemplos com imagem.
4. **Galeria:** links para comparações com imagem que já existem, por técnica, de preferência no Sonic ou em outros jogos de Mega Drive. Diga quando a imagem não é de Sonic.
5. **Requisitos de arquitetura para agora:** o que o renderizador fiel deve entregar à camada de realce para que as técnicas recomendadas caibam depois sem mexer no núcleo do jogo. Por exemplo: camadas separadas, índices de paleta em vez de cor final, IDs de tile e sprite por ponto, bits de prioridade, eventos por linha. Inclua um esboço desse contrato entre o renderizador fiel e o realce.
6. **Protocolo de previews no Sonic 1:**
   - Uma lista de 10 a 15 cenas de referência. Por exemplo: logo da SEGA; tela-título; Green Hill no início do ato 1, numa cachoeira e numa ponte; lava da Marble; Spring Yard; Labyrinth com a linha da água visível; Star Light; Scrap Brain; special stage girando; tela de resultados; HUD com números.
   - Como fixar cada cena num quadro exato e reproduzível. O projeto tem demos e entradas gravadas que reproduzem o mesmo quadro sempre.
   - O formato de saída: uma grade lado a lado em PNG, em 1080p e 4K, com recortes ampliados dos trechos difíceis.
   - A ferramenta mínima para gerar tudo.
   - Como manter as imagens só na máquina local, já que elas são derivadas da ROM.
7. **Riscos e perguntas em aberto**, incluindo o que exigiria arte nova feita à mão.
8. **Fontes:** a lista completa, com links, separada em artigos, implementações, documentação de emuladores e comparações com imagem.

## Regras do relatório

- Escreva em português, com frases curtas. Termos técnicos podem ficar em inglês.
- Use tabelas para comparar.
- Separe fato, opinião e incerteza. Todo fato tem fonte com link.
- Não invente medições. Quando estimar, diga que é estimativa e de onde ela vem.
- Prefira fontes primárias: artigos, repositórios e textos dos autores. Para modelos de IA, dê prioridade a trabalhos de 2023 a 2026.
- Não copie código para o relatório. Descreva as técnicas com as suas palavras.

## Fora do escopo

- Áudio realçado.
- Qualquer mudança na lógica do jogo, inclusive correções de bugs.
- Interpolação acima de 60 fps e widescreen em si. Trate só da convivência com eles.
- Distribuir arte derivada do jogo.

## Pontos de partida

Confira e complete esta lista. Ela não é exaustiva.

- Os shaders do libretro (`slang-shaders`): xBR, xBRZ, Super-xBR, ScaleFX, HQx, OmniScale, MMPX, crt-royale, crt-guest-advanced, mdapt e NTSC.
- O artigo "MMPX Style-Preserving Pixel Art Magnification" (McGuire e Gagiu, 2021).
- O artigo "Depixelizing Pixel Art" (Kopf e Lischinski, 2011).
- Os HD Packs do Mesen, o HD Mode 7 do bsnes-hd e as texturas personalizadas do Dolphin.
- O OpenModelDB, o Real-ESRGAN e o ONNX Runtime Web com WebGPU.
- O Sonic 3 A.I.R. e os remasters com o Retro Engine.
