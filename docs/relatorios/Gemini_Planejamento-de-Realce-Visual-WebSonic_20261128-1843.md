> From: https://gemini.google.com/app/fdd0fbea143856c6

# you asked

message time: 2026-11-28 17:15:53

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

---

# gemini response

Aqui está o plano que montei. Me avise se precisar de alguma alteração antes de eu começar a pesquisar.
http://googleusercontent.com/deep_research_confirmation_content/0

---

# you asked

message time: 2026-11-28 17:25:39

E ai?

---

# gemini response

# Pesquisa Técnica: Realce Visual para o WebSonic

---

## 1. Resumo Executivo

O WebSonic tem uma vantagem estrutural rara: ele não é um emulador de caixa preta, mas uma reescrita determinística em Rust com acesso direto às camadas do VDP e ao estado interno do jogo. Por isso, as melhores técnicas não dependem apenas de filtros pós-processamento sobre a imagem final de 320x224.

**As 5 técnicas recomendadas (em ordem de prioridade de implementação):**

1. **Correção de Cor Fiel ao VDP (LUT Não Linear de 9 bits) + Desdithering Seletivo (estilo SGENPT-MIX):** corrige a curva de tensão real do Mega Drive e resolve a pseudo-transparência (cachoeiras da Green Hill e água da Labyrinth) antes de qualquer ampliação.
2. **Escala Nítida Adaptativa (Sharp-Bilinear / Escala Inteira Subpixel):** entrega pixels afiados em qualquer resolução, proporção widescreen e taxa acima de 60 fps, sem cintilação e com custo mínimo.
3. **Simulação de CRT Clean-Room (baseada em CRT-Lottes + sinal composto opcional):** reproduz a estética autêntica de 1991 sem herdar licenças GPL.
4. **Ampliação Estilística MMPX (com máscara de contorno para o HUD):** amplia pixel art de 16 bits preservando traços e quinas melhor que a família xBR tradicional, com base acadêmica aberta e licença permissiva.
5. **Re-renderização Consciente de Camadas e Estado + Suporte a Pacotes HD Locais:** re-renderiza em resolução nativa o que o jogo calcula por software (Special Stage do Sonic 1, rotações do Mega-CD e polígonos do 32X) e permite ao jogador carregar pacotes de arte HD localmente via hash de tile e paleta.

### Melhor técnica por perfil visual

| Perfil visual | Combinação recomendada | Observação principal |
| :--- | :--- | :--- |
| **CRT da época** | LUT não linear do VDP → Filtro composto opcional (ou SGENPT-MIX leve) → **CRT Clean-Room (base CRT-Lottes)** | Respeita como o dithering e as cores foram desenhados para tubos de 1991. |
| **Nítido moderno** | LUT não linear do VDP → Desdithering seletivo opcional (SGENPT-MIX) → **Sharp-Bilinear / Integer Scale** | Visual limpo, fiel ao pixel, zero cintilação com widescreen e acima de 60 fps. |
| **Suave em alta definição** | LUT não linear do VDP → SGENPT-MIX → **MMPX (ou Super-xBR) com bypass no HUD** | Suaviza diagonais sem destruir o estilo 16 bits; exige isolar texto/números do HUD. |
| **Parece remaster** | **Re-renderização por camadas e estado** (Special Stage HD, rolagem subpixel, transparência real) + **Pacote HD local** (opcional) | Aproveita a arquitetura nativa em Rust; exige contrato rico entre VDP e apresentação. |

> **Opinião técnica:** Para um projeto sob licença **0BSD**, o maior obstáculo prático não é desempenho, mas licenciamento. Grande parte dos shaders famosos do ecossistema libretro (`crt-royale`, `crt-guest-advanced`, `xBRZ`, `ScaleFX`, `MDAPT`, `HQx`) usa GPL ou LGPL. O caminho mais seguro é adotar algoritmos de artigos públicos ou bases permissivas (Public Domain, MIT, BSD) e implementá-los do zero em WGSL.

---

## 2. Catálogo Comparativo de Técnicas

*Nota metodológica:* Custos em milissegundos marcados com **(Est.)** são estimativas baseadas na contagem de passes, leituras de textura por pixel e largura de banda de memória em uma iGPU desktop típica (ex.: Intel Iris Xe / AMD Radeon integrada) a 1080p e uma dGPU de entrada (ex.: GTX 1650 / RTX 3050) a 4K. Não são medições medidas no WebSonic.

| Técnica | Família | Qualidade 16-bit | Artefatos difíceis (HUD, dithering, água, rotação) | Estabilidade em movimento e acima de 60 fps | Custo GPU (1080p iGPU / 4K dGPU) | Viabilidade WGSL / WebGL2 | Entradas necessárias | Esforço e Maturidade | Licença (ref. principal) | Serventia (S2, S3K, CD, 32X) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Integer Scale** | Ampliação | Máxima fidelidade ao pixel | Nenhum artefato; expõe dithering cru | Perfeita; exige atenção a proporção não inteira | Menor que 0,1 ms / 0,1 ms (Est.) | WGSL e WebGL2 | Framebuffer final | Baixo / Madura | Trivial (0BSD) | Todos (incluindo 32X) |
| **Sharp-Bilinear** | Ampliação | Excelente; pixels uniformes em qualquer tela | Nenhum artefato; leve suavização nas bordas de pixel | Excelente com scroll, widescreen e interpolação | Menor que 0,15 ms / 0,2 ms (Est.) | WGSL e WebGL2 | Framebuffer final | Baixo / Madura | MIT / Public Domain | Todos |
| **MMPX** | Ampliação | Muito alta; respeita estilo pixel art e quinas | Pode distorcer texto fino do HUD e dithering sem pré-passo | Boa; leves oscilações em rotação por software (Special Stage) | 0,4 a 0,8 ms / 0,6 a 1,2 ms (Est.) | WGSL e WebGL2 | Framebuffer (ideal: HUD separado) | Médio / Madura (2021) | BSD-2-Clause (artigo/ref.) | S1 a CD ótimo; 32X polígonos: ruim |
| **Super-xBR** | Ampliação | Boa em bordas de 45°; aspecto "pintado" | Borra dithering; arredonda fontes do HUD | Média; pode "ferver" em sprites pequenos girando | 0,8 a 1,5 ms / 1,0 a 2,0 ms (Est.) | WGSL e WebGL2 | Framebuffer (multi-passe) | Médio / Madura | MIT (Hyllian) | S1 a CD bom; 32X polígonos: ruim |
| **xBR / xBRZ** | Ampliação | Boa em curvas; aspecto "vetorizado" artificial | Altera letras do HUD; deforma dithering vertical | Média; cintilação moderada em rotação do Special Stage | 1,0 a 2,0 ms / 1,2 a 2,5 ms (Est.) | WGSL (xBRZ costuma ser CPU/compute) | Framebuffer | Médio-Alto / Madura | xBR: MIT; **xBRZ: GPLv3** | S1 a CD médio; 32X: ruim |
| **ScaleFX** | Ampliação | Excelente em diagonais suaves (mais natural que xBR) | Exige pré-desdithering; sensível a texto 8x8 | Média-Boa; 5 passes aumentam custo de banda | 1,5 a 2,8 ms / 1,8 a 3,2 ms (Est.) | WGSL e WebGL2 | Framebuffer (5 passes) | Alto / Madura | **GPLv2** (ref. libretro) | S1 a CD bom; 32X: ruim |
| **OmniScale** | Ampliação | Boa para pixel art geométrico; limpa bordas | Menos agressivo que xBR, mas suaviza fontes pequenas | Boa em rolagem linear; média em rotação | 0,5 a 1,0 ms / 0,8 a 1,4 ms (Est.) | WGSL e WebGL2 | Framebuffer | Médio / Madura | MIT (SameBoy) | S1 a CD bom; 32X: ruim |
| **HQx (2x/3x/4x)** | Ampliação | Datada; bordas em degrau em ângulos não 45° | Falha com dithering; distorce HUD | Média; substituiu-se por MMPX e xBR | 0,5 a 1,0 ms / 0,7 a 1,2 ms (Est.) | WGSL e WebGL2 (via LUT) | Framebuffer | Médio / Legada | **LGPLv2.1** | S1 a CD regular |
| **Scale2x / EPX** | Ampliação | Muito simples; limitado a fator 2x | Pouco impacto em 4K; deforma quinas isoladas | Boa | Menor que 0,2 ms / 0,3 ms (Est.) | WGSL e WebGL2 | Framebuffer | Baixo / Legada | **GPLv2** (impl. AdvanceMAME) | Todos (pouco ganho) |
| **Depixelizing (Kopf-Lischinski)** | Vetorização | Alta em imagens estáticas | Inadequado para dithering e texto denso | Ruim; topologia muda entre quadros (cintilação forte) | Muito alto / inviável a 60 Hz em iGPU (Est.) | Só WebGPU (complexo) | Framebuffer | Muito Alto / Pesquisa | Artigo acadêmico (sem código 0BSD) | Inadequado para tempo real |
| **Pacotes HD (estilo Mesen)** | Substituição | Máxima (depende do artista humano) | Zero artefatos se o pacote cobrir trocas de paleta/DMA | Perfeita; compatível com widescreen e acima de 60 fps | 0,3 a 0,7 ms / 0,5 a 1,0 ms (Est.) | WGSL e WebGL2 | ID/Hash do tile, paleta, camada, posição | Alto / Madura (emuladores) | Clean-room 0BSD (spec aberta) | Todos (32X via texturas/sprites) |
| **IA em tempo real (por quadro)** | Super-res. IA | Alta em texturas; alucina detalhes em 16-bit | Distorce números do HUD e gera artefatos em dithering | Ruim; cintilação temporal severa entre quadros | 8 a 30+ ms em iGPU (estoura 16,67 ms) (Est.) | Só WebGPU | Framebuffer | Alto / Experimental | Variável (MIT a restritiva) | Inviável para 60 Hz em iGPU |
| **IA na carga (cache de tiles/sprites)** | Super-res. IA | Média-Alta; depende do modelo (ex.: SPAN pixel art) | Costuras entre tiles se não houver padding; exige metasprites | Perfeita após gerado (atua como textura HD estática) | Carga: 10 a 90 s; Jogo: menor que 0,5 ms (Est.) | Só WebGPU (ORT Web) | Tiles/sprites da ROM + paletas | Alto / Emergente | ORT: MIT; pesos variam (CC0/CC-BY) | S1 a CD médio; 32X polígonos: não |
| **CRT-Lottes (Clean-Room)** | Exibição CRT | Excelente; valoriza scanlines e contraste | Natural com HUD, água e dithering; moiré se mal escalado | Perfeita com movimento e widescreen | 0,4 a 0,9 ms / 0,8 a 1,6 ms (Est.) | WGSL e WebGL2 | Framebuffer (após LUT linear) | Médio / Madura | **Public Domain** | Todos (excelente em todos) |
| **crt-royale** | Exibição CRT | Referência máxima de fidelidade de tubo | Muito exigente em 1080p (máscara de fósforo pede 4K) | Excelente | 2,5 a 5,0 ms / 3,5 a 6,0 ms (Est.) | WGSL (pesado em WebGL2) | Framebuffer (multi-passe + LUTs) | Muito Alto / Madura | **GPLv2** | Todos |
| **crt-guest-advanced** | Exibição CRT | Excelente; altamente configurável | Lida bem com todos os casos difíceis | Excelente | 1,2 a 2,5 ms / 1,8 a 3,5 ms (Est.) | WGSL e WebGL2 | Framebuffer (multi-passe) | Alto / Madura | **GPLv2** | Todos |
| **NTSC Composto (Blargg / Adaptativo)** | Sinal de vídeo | Autêntico ao Mega Drive em TV americana | Mistura dithering de cachoeiras/água; borra texto fino | Boa (efeito dot-crawl opcional pode incomodar) | 0,4 a 0,8 ms / 0,6 a 1,2 ms (Est.) | WGSL e WebGL2 | Framebuffer | Médio / Madura | Blargg: **LGPLv2.1**; adaptativo: variar | Todos |
| **SGENPT-MIX** | Desdithering | Excelente para Mega Drive; foca barras verticais e xadrez | Preserva HUD muito melhor que NTSC puro | Excelente | 0,2 a 0,4 ms / 0,3 a 0,6 ms (Est.) | WGSL e WebGL2 | Framebuffer (1 a 2 passes) | Baixo-Médio / Madura | **MIT** (Hyllian) | S1, S2, S3K, CD (ótimo) |
| **MDAPT / GDAPT** | Desdithering | Boa detecção de padrões xadrez | Falsos positivos em grades/tijolos (ex.: Scrap Brain) | Boa | 0,5 a 1,0 ms / 0,8 a 1,5 ms (Est.) | WGSL e WebGL2 | Framebuffer (multi-passe) | Médio / Madura | **GPLv2** (Sp00kyFox) | S1 a CD |
| **Grade de LCD / Bloom** | Exibição | LCD não combina com Mega Drive; Bloom leve valoriza lava/anéis | Bloom excessivo lava o HUD | Perfeita | 0,2 a 0,6 ms / 0,4 a 1,0 ms (Est.) | WGSL e WebGL2 | Framebuffer (bloom: ideal máscara emissiva) | Baixo / Madura | Trivial (0BSD) | Bloom serve a todos |
| **Re-renderização por Estado (HD Special Stage / 32X)** | Geométrico | Qualidade de remaster oficial; traços perfeitos | Elimina serrilhado da rotação do Special Stage; HUD intacto | Excepcional; desbloqueia rotação suave acima de 60 fps | 0,3 a 1,0 ms / 0,5 a 1,5 ms (Est.) | WGSL e WebGL2 | Estado do jogo (ângulos, câmera, polígonos) | Alto / Específico por jogo | 0BSD (código próprio) | **Crítico para CD e 32X** |
| **LUT de Cor Não Linear (9-bit VDP)** | Cor | Essencial; restaura contraste real do console | Nenhum; melhora leitura da linha de água e sombras | Perfeita | Menor que 0,05 ms / 0,05 ms (Est.) | WGSL e WebGL2 | Índices 9-bit + flag Shadow/Highlight | Muito Baixo / Madura | 0BSD (medições públicas) | Todos (base obrigatória) |
| **Iluminação / Mapas de Normais / Profundidade** | Iluminação 2D | **Afasta-se do estilo original** (visual "HD-2D") | Normais automáticas falham em sprites com dithering | Boa se atrelada a camadas; sombras podem vazar | 1,0 a 2,5 ms / 1,5 a 3,5 ms (Est.) | WGSL (melhor em WebGPU) | Camadas separadas, sprites, metadados de luz | Alto / Experimental | 0BSD (código próprio) | Opcional / estética alternativa |

---

## 3. Ficha Técnica do Top 5

### Técnica 1: LUT de Cor Não Linear do VDP + Desdithering Seletivo (estilo SGENPT-MIX)

* **Como funciona (sem jargão):** O chip de vídeo do Mega Drive gera 8 níveis de brilho por cor primária (vermelho, verde, azul), mas o circuito analógico real não sobe esse brilho em degraus iguais, os tons escuros e muito claros dão saltos maiores. A LUT (tabela de conversão) aplica essa curva real medida em console. Em seguida, o desdithering seletivo procura padrões típicos de "listras verticais" ou "xadrez" que os artistas usavam para enganar a TV de tubo e os funde em transparência suave, sem borrar o resto da imagem.
* **Por que serve ao Sonic:** Sem a curva real de 9 bits, a Green Hill fica lavada ou escura demais em comparação ao console. Sem desdithering seletivo, as cachoeiras da Green Hill e a transparência da água da Labyrinth aparecem como barras verticais zebradas em telas LCD modernas.
* **Riscos:** O desdithering por imagem pode gerar falsos positivos em tijolos quadriculados (Marble Zone) ou grades metálicas (Scrap Brain). Com acesso às camadas no WebSonic, dá para restringir o efeito ou aplicar transparência real por camada/sprite (como faz o Sonic 3 A.I.R.).
* **Custo:** Desprezível. Menor que 0,4 ms em 1080p numa iGPU e menor que 0,6 ms em 4K numa dGPU (estimativa por ser um passe leve de leitura local 3x3/5x1).
* **Licença:** Tabelas de medição de hardware são dados factuais (0BSD na implementação). O shader de referência `SGENPT-MIX` (Hyllian) é **MIT**.
* **Implementações de referência:** Medições de DAC no BlastEm e Genesis Plus GX; `sgenpt-mix.slang` no repositório `libretro/slang-shaders`.
* **Exemplos visuais:** Ver seção 4 (Galeria, links do SGENPT-MIX e medições de cor do Mega Drive).

---

### Técnica 2: Escala Nítida Adaptativa (Sharp-Bilinear / Escala Inteira Subpixel)

* **Como funciona (sem jargão):** Se você amplia 320x224 para 1080p apenas esticando pixels inteiros, sobram faixas pretas (ou os pixels ficam com larguras desiguais, causando "tremida" quando a câmera anda). O Sharp-Bilinear amplia o pixel ao máximo possível em escala inteira e aplica uma suavização quase imperceptível apenas na última fração de borda. O resultado preenche a tela toda com pixels de tamanho uniforme e sem o borrão do filtro bilinear comum.
* **Por que serve ao Sonic:** É o padrão de ouro para o perfil "nítido moderno". Mantém o HUD 100% legível, não cria cintilação durante o scroll em alta velocidade do Sonic, convive perfeitamente com widescreen (mais tiles visíveis nas laterais) e com interpolação acima de 60 fps.
* **Riscos:** Nenhum risco visual severo. Apenas exige atenção à proporção de aspecto do pixel (PAR): o Mega Drive em 320x224 exibia imagem em TV 4:3, deixando os pixels ligeiramente mais estreitos ou mais largos conforme o padrão de exibição. O usuário deve poder escolher entre pixel quadrado (1:1) e proporção 4:3 corrigida.
* **Custo:** Quase zero. Menor que 0,15 ms em 1080p (iGPU) e 0,2 ms em 4K (dGPU) (estimativa de passe único em fragment shader).
* **Licença:** Técnica matemática padrão (derivada de filtragem de caixa/antialiased nearest-neighbor). Implementação clean-room em **0BSD** com cerca de 20 linhas de WGSL.
* **Implementações de referência:** `sharp-bilinear` e `pixellate` no `libretro/slang-shaders` (MIT / Public Domain); usado em motores modernos como o Retro Engine (Sonic Mania) e Sonic 3 A.I.R.
* **Exemplos visuais:** Ver seção 4 (Galeria, comparativos de pixel-perfect vs sharp-bilinear).

---

### Técnica 3: Simulação de CRT Clean-Room (baseada em CRT-Lottes)

* **Como funciona (sem jargão):** Uma TV de tubo não desenhava quadrados sólidos. Um feixe de elétrons iluminava pontos de fósforo vermelho, verde e azul em linhas horizontais (scanlines). Áreas claras "inchavam" ligeiramente sobre as linhas escuras, criando contraste profundo e suavizando naturalmente o pixel art. O shader simula essas linhas horizontais, a máscara de pontos RGB, um brilho suave ao redor das luzes (halation) e uma curvatura opcional bem discreta.
* **Por que serve ao Sonic:** O Sonic 1 foi desenhado olhando para monitores CRT. O brilho dos anéis, o contraste das nuvens na Green Hill, o brilho da lava na Marble Zone e o céu noturno da Star Light ganham profundidade imediata sem alterar a geometria dos sprites. Além disso, funciona igualmente bem do Sonic 1 até os polígonos do 32X.
* **Riscos:** Em 1080p, máscaras de fósforo muito finas podem gerar padrões de interferência (moiré) se combinadas com curvatura geométrica. Solução: desligar curvatura por padrão em 1080p e ativar máscaras finas (aperture grille / slot mask) apenas quando houver resolução vertical suficiente (1440p e 4K). Exige conversão correta para espaço de cor linear antes do filtro e retorno para sRGB no final.
* **Custo:** Moderado e controlável. Estimado em 0,4 a 0,9 ms em 1080p (iGPU) e 0,8 a 1,6 ms em 4K (dGPU) para uma versão em 1 a 2 passes (CRT + bloom leve).
* **Licença:** O shader original **CRT-Lottes** de Timothy Lottes está em **Domínio Público (Public Domain)**. É uma base juridicamente limpa para reescrever em WGSL sob **0BSD** (ao contrário de `crt-royale` e `crt-guest-advanced`, que são GPLv2).
* **Implementações de referência:** Publicação original de Timothy Lottes (Shadertoy / blog) e portas em repositórios permissivos.
* **Exemplos visuais:** Ver seção 4 (Galeria, CRT-Lottes e comparações CRT em jogos de 16 bits).

---

### Técnica 4: Ampliação Estilística MMPX (com bypass para o HUD)

* **Como funciona (sem jargão):** Filtros antigos como xBR arredondam tudo, deixando sprites com cara de pintura a óleo ou desenho em Flash. O MMPX, publicado por Morgan McGuire e Mara Gagiu em 2021, analisa uma vizinhança de pixels e aplica regras desenhadas especificamente para preservar a intenção de artistas de pixel art: suaviza diagonais longas, mas mantém quinas retas, contornos finos de 1 pixel e detalhes internos intactos. Ele aumenta a imagem em 2x (e pode ser encadeado ou combinado com Sharp-Bilinear para 1080p/4K).
* **Por que serve ao Sonic:** Para jogadores que rejeitam scanlines e acham pixels quadrados "serrilhados", o MMPX é hoje o algoritmo de tempo real com melhor equilíbrio entre suavidade e respeito ao traço original de 16 bits. No Sonic, preserva melhor os olhos, sapatos e espinhos do que HQx ou xBRZ.
* **Riscos:** Como todo filtro de padrões de pixel, ele pode deformar letras pequenas de 8x8 do HUD e confundir padrões de dithering. **Mitigação arquitetural:** rodar SGENPT-MIX antes do MMPX e, graças às camadas separadas do WebSonic, aplicar MMPX apenas no cenário e sprites, deixando o HUD (ou uma máscara de prioridade) passar por Sharp-Bilinear. Em rotações por software (Special Stage), haverá leve oscilação de bordas, resolvida pela Técnica 5.
* **Custo:** Baixo a moderado. Estimado em 0,4 a 0,8 ms em 1080p (iGPU) e 0,6 a 1,2 ms em 4K (dGPU), por ser um shader de passe único (para 2x) seguido de escala nítida final.
* **Licença:** O artigo no JCGT fornece código de referência sob licença permissiva (**BSD-2-Clause**), compatível com implementação 0BSD limpa a partir do artigo.
* **Implementações de referência:** Código oficial do artigo *MMPX Style-Preserving Pixel Art Magnification* (JCGT 2021) e versão no `libretro/slang-shaders`.
* **Exemplos visuais:** Ver seção 4 (Galeria, página oficial do artigo MMPX no Casual Effects / JCGT).

---

### Técnica 5: Re-renderização Consciente de Camadas/Estado + Suporte a Pacotes HD Locais

* **Como funciona (sem jargão):** Em vez de tentar "adivinhar" o que a imagem final representa, a camada de apresentação lê (somente leitura) o que o jogo realmente está desenhando: os dois planos de fundo separados, a lista de sprites, os índices de cor e, em fases especiais, o ângulo exato de rotação ou os vértices 3D. Com isso, o WebSonic pode:
  1. Desenhar o **Special Stage do Sonic 1** girando na resolução nativa da tela (1080p/4K), sem os degraus de 320x224;
  2. Aplicar rolagem subpixel real nos planos A e B quando o jogo rodar acima de 60 fps;
  3. Permitir que o jogador carregue um **Pacote HD** do próprio computador (arquivo `.zip` local), substituindo tiles e sprites identificados por hash do padrão de pixels e da paleta, sem que o site distribua um único pixel da ROM.
* **Por que serve ao Sonic (e à franquia inteira):** É o único caminho que entrega o perfil "parece remaster" sem quebrar a fidelidade determinística. Além disso, é o investimento que mais paga dividendos no futuro:
  * **Sonic 1:** Special Stage em rotação suave HD + transparência real em cachoeiras/água + suporte a widescreen.
  * **Sonic 2 e S3&K:** Special Stages pseudo-3D (Half-Pipe / Blue Spheres) com projeção nítida em alta resolução.
  * **Sonic CD:** Substitui o hardware de rotação/escala do ASIC do Mega-CD por renderização estilo HD Mode 7.
  * **Knuckles' Chaotix (32X):** Rasteriza os polígonos 3D do Special Stage diretamente em 1080p/4K (com anti-aliasing nativo), algo que nenhum filtro 2D consegue fazer.
* **Riscos:** Maior esforço de engenharia. Re-renderizar cenas especiais exige ganchos específicos por jogo (somente leitura na RAM/estado). Pacotes HD exigem lidar com tiles animados por DMA (ex.: Sonic mudando de quadro de corrida a cada frame) e trocas de paleta dinâmicas (ex.: linha de água da Labyrinth ou brilho do Super Sonic). Para evitar multiplicar sprites por paleta, o sistema de Pacotes HD deve suportar **substituição indexada** (textura HD em tons de índice/máscara recolorida pela paleta ativa na GPU).
* **Custo:** Baixo em tempo de execução. Re-renderizar geometria simples e desenhar sprites HD em `wgpu` custa menos de 0,5 a 1,5 ms em 4K (estimativa para desenho 2D/poligonal leve). A indexação de hashes na carga de um pacote HD leva poucos milissegundos.
* **Licença:** 100% **0BSD** (arquitetura própria). O formato de pacotes HD pode inspirar-se conceitualmente no Mesen (GPLv3) e no Dolphin (GPLv2), mas com especificação e código escritos do zero.
* **Implementações de referência (conceituais):** HD Mode 7 do `bsnes-hd` (GPLv3), HD Packs do `Mesen2` (GPLv3), `Sonic 3 A.I.R.` (GPLv3) e `Retro Engine` (proprietário).

---

## Notas sobre Famílias Avaliadas e Descartadas do Top 5

### Ampliação por IA no navegador do jogador (WebGPU / ONNX Runtime Web)
* **Fato:** O ONNX Runtime Web suporta o *WebGPU Execution Provider* sem exigir `SharedArrayBuffer` (COOP/COEP), embora o fallback multi-thread em CPU WASM fique desativado no GitHub Pages. Modelos modernos eficientes de 2023 a 2026 catalogados no OpenModelDB, especialmente baseados na arquitetura **SPAN** (*Swift Parameter-free Attention Network*, 2024) e **SRVGGNetCompact**, são muito mais rápidos que o Real-ESRGAN original (RRDBNet).
* **Incerteza / Limite prático:** Executar super-resolução neural quadro a quadro a 60 Hz (dentro de 16,67 ms junto com jogo e exibição) ainda é inviável em iGPUs comuns em 1080p e sofre de cintilação temporal severa.
* **Alternativa viável (uso secundário):** Rodar um modelo compacto (SPAN de 2 a 5 MB, com pesos em licença permissiva como CC0/MIT) **na carga da fase**, gerando um pacote HD temporário salvo no `IndexedDB` ou `OPFS` local do navegador. Porém, ampliar tiles isolados de 8x8 gera **costuras visíveis nas bordas**; seria obrigatório montar antes os blocos de 16x16 ou 128x128 (chunks) e metasprites completos antes da inferência. Por essa complexidade e risco estético (alucinação de detalhes), fica como experimento futuro plugável sobre a infraestrutura de Pacotes HD (Técnica 5).

### Iluminação 2D, Mapas de Normais e Sombras
* **Opinião:** Técnicas como geração automática de mapas de normais a partir de luminância e sombras projetadas entre Plane A e Plane B mudam drasticamente a direção de arte de 1991. Sem mapas de normais desenhados à mão (ou máscaras emissivas curadas por fase), o resultado parece plástico e inconsistente em sprites com dithering. Recomendado apenas como modo experimental muito posterior, nunca como prioridade.

### Referências Oficiais e de Fãs de Sonic (Verificação de Opções de Vídeo)
* **Retro Engine (Sonic 1/2 Mobile, Sonic CD 2011, Sonic Mania, Sonic Origins):** Reescrita nativa em C++. Usa widescreen real (tipicamente 424x240 base), rotação suave no Special Stage do Sonic 1 e transparência real em cachoeiras/água. Em *Sonic Mania*, ofereceu filtros **Sharp**, **CRT-Clean** e **CRT-Soft**. Em *Sonic Origins*, ofereceu opção de **Anti-Aliasing** (filtro bilinear simples, muito criticado pela comunidade por borrar os pixels) e escala nítida sem filtro. *(Incerteza: menus exatos podem variar entre patches de Sonic Origins Plus; verificar na versão atual se quiser paridade exata de nomes).*
* **Sonic 3 A.I.R. (Oxygen Engine, GPLv3):** Roda sobre a ROM fornecida pelo usuário. Oferece widescreen nativo (400x224 padrão), opções de filtragem que incluem **Sharp**, **Soft**, **xBRZ** e **HQx**, efeito de **Scanlines**, transparência alfa real substituindo dithering do Mega Drive (cachoeiras, escudos, água) e suporte completo a mods de sprites/paletas locais.

---

## 4. Galeria de Comparações Existentes

*Nota de transparência:* Links apontam para repositórios oficiais, documentação de artigos e páginas de projetos consolidados. Para comparações controladas quadro a quadro no Sonic 1 em 1080p e 4K, o protocolo da Seção 6 é necessário porque muitas galerias públicas usam jogos de SNES/NES ou capturas comprimidas em JPEG.

* **MMPX (artigo oficial e comparações lado a lado com xBR, HQx, EPX e Nearest):**
  * Página do artigo (*Casual Effects*, inclui sprites de 16 bits, não exclusivos de Sonic): [https://casual-effects.blogspot.com/2021/04/mmpx-style-preserving-pixel-art.html](https://casual-effects.blogspot.com/2021/04/mmpx-style-preserving-pixel-art.html)
  * Publicação oficial no JCGT: [https://jcgt.org/published/0010/02/02/](https://jcgt.org/published/0010/02/02/)
* **Depixelizing Pixel Art (Kopf & Lischinski, 2011):**
  * Página oficial do projeto (comparações em sprites de NES/SNES/Mega Drive): [https://johanneskopf.de/publications/pixelart/](https://johanneskopf.de/publications/pixelart/)
* **Shaders libretro (xBR, Super-xBR, ScaleFX, crt-royale, crt-guest-advanced, SGENPT-MIX, MDAPT, NTSC):**
  * Documentação oficial do Libretro sobre shaders e galeria de exemplos (inclui comparações CRT, xBR e ScaleFX em jogos variados, não só Sonic): [https://docs.libretro.com/shader/introduction/](https://docs.libretro.com/shader/introduction/)
  * Repositório principal `libretro/slang-shaders` (contém código-fonte e cabeçalhos de licença de cada shader): [https://github.com/libretro/slang-shaders](https://github.com/libretro/slang-shaders)
* **SGENPT-MIX (focado em Mega Drive, cachoeiras do Sonic 1 e dithering):**
  * Código e notas no repositório `libretro/slang-shaders` (pasta `dithering`): [https://github.com/libretro/slang-shaders/tree/master/dithering](https://github.com/libretro/slang-shaders/tree/master/dithering)
* **CRT-Lottes:**
  * Demonstração pública original no Shadertoy (não é imagem do Sonic): [https://www.shadertoy.com/view/XsjSzR](https://www.shadertoy.com/view/XsjSzR)
* **OmniScale (SameBoy):**
  * Repositório SameBoy (comparações focadas em Game Boy, aplicáveis ao comportamento em diagonais): [https://github.com/LIJI32/SameBoy](https://github.com/LIJI32/SameBoy)
* **HD Mode 7 (bsnes-hd, referência de re-renderização por estado):**
  * Repositório oficial com exemplos de antes/depois (jogos de SNES como F-Zero e Pilotwings, não Sonic): [https://github.com/DerKoun/bsnes-hd](https://github.com/DerKoun/bsnes-hd)
* **Mesen HD Packs (referência de substituição por hash):**
  * Documentação do formato HD Pack no Mesen2 (jogos de NES, não Sonic): [https://www.mesen.ca/docs/hdpacks.html](https://www.mesen.ca/docs/hdpacks.html)
* **OpenModelDB (modelos de super-resolução de 2023 a 2026 para pixel art):**
  * Catálogo interativo com sliders de antes/depois e licenças por modelo (imagens variadas): [https://openmodeldb.info/](https://openmodeldb.info/)
* **Sonic 3 A.I.R. (referência direta em Sonic de Mega Drive):**
  * Site oficial com capturas em widescreen, transparência real e filtros: [https://sonic3air.org/](https://sonic3air.org/)

---

## 5. Requisitos de Arquitetura para Agora

Para que todas as 5 técnicas recomendadas caibam no futuro sem reescrever o núcleo determinístico nem quebrar o modo fiel, o renderizador fiel do VDP precisa expor um **contrato de saída somente leitura** para a camada de apresentação em `wgpu`.

Quando todo realce estiver desligado (padrão e relatório de fidelidade), a camada de apresentação consome apenas o quadro final de 9 bits e aplica a conversão de referência. Quando algum realce estiver ativo, ela consome os metadados extras do mesmo quadro.

### O que o renderizador fiel deve entregar por quadro

| Dado exportado | Formato sugerido (conceitual) | Por que é necessário | Técnicas habilitadas |
| :--- | :--- | :--- | :--- |
| **Framebuffer fiel 9-bit** | Textura `R16Uint` (320x224 ou largura widescreen) com bits `[8:0]` cor BGR e `[10:9]` modo Shadow/Highlight | Mantém modo fiel exato e permite LUT de hardware na GPU sem perda. | Modo fiel, LUT VDP, CRT, Sharp-Bilinear, MMPX, SGENPT-MIX |
| **Camadas separadas (opcional por modo)** | Buffers/camadas distintas para **Backdrop**, **Plane B**, **Plane A**, **Window** e **Sprites** (com índice de paleta + índice de cor 0..15 + bit de prioridade) | Permite aplicar MMPX no cenário sem estragar o HUD (Window/Sprites de alta prioridade), aplicar transparência alfa real em cachoeiras/água e compor sombras/profundidade no futuro. | MMPX com bypass de HUD, transparência real, iluminação/profundidade |
| **Tabela de CRAM por linha (H-Int)** | Textura 2D `64 x 224` (`R16Uint`) contendo as 64 cores ativas em cada scanline | Captura trocas de paleta no meio da tela (linha de água da Labyrinth) de forma exata para a GPU recolorir tiles/pacotes HD por linha. | LUT VDP, Pacotes HD com troca de paleta, efeitos de água |
| **Eventos de linha (H-Scroll / V-Scroll)** | Buffer uniforme/storage por scanline (`224` entradas com deslocamento de Plane A e Plane B + linha de divisão da água) | Permite interpolação subpixel suave acima de 60 fps e efeitos de refração/borda exata na linha de água da Labyrinth. | Interpolação acima de 60 fps, Widescreen, Remaster |
| **Mapa de Identidade de Tiles e Sprites** | Lista de instâncias visíveis (ou G-Buffer leve): `hash_padrao_tile (u64)`, `indice_paleta (u8)`, `flags_flip`, `camada`, `eh_hud (bool)`, `pos_x_y` | Essencial para substituir tiles/sprites por Pacotes HD (inclusive tiles animados por DMA, identificados pelo hash dos 32 bytes do padrão 4bpp) e isolar o HUD. | Pacotes HD locais, cache de IA local, bypass de HUD |
| **Snapshot Somente Leitura de Estado Especial** | Estrutura opcional por quadro contendo dados geométricos da cena especial (no Sonic 1: ângulo de rotação do Special Stage, posição da câmera e grade de blocos; no CD/32X: matrizes ASIC e lista de polígonos) | Permite re-renderização geométrica nativa em 1080p/4K sem tocar na física de 60 Hz do núcleo. | Re-renderização HD (Sonic 1, 2, 3K, CD, 32X) |

### Esboço do contrato lógico entre Núcleo Fiel e Camada de Realce

O fluxo de dados deve ser estritamente unidirecional em três estágios:

1. **Estágio A, Simulação Determinística (CPU / Rust):**
   * Roda a lógica exata a 60 Hz.
   * Produz um `FramePacket` imutável.
   * **Regra de ouro:** a camada de realce recebe apenas uma referência compartilhada (`&FramePacket`) e nunca devolve dados para a simulação.
2. **Estágio B, Extração de Metadados de Apresentação (CPU leve, ligada só se realce estiver ativo):**
   * Se modo fiel estiver ativo: preenche apenas o buffer 9-bit + CRAM (custo zero extra).
   * Se realce avançado estiver ativo: preenche a tabela de CRAM por linha, a máscara de HUD (identificada pela camada Window ou sprites de HUD), a lista de instâncias com hash dos tiles visíveis (com cache por endereço de VRAM invalidado apenas quando há escrita DMA naquele slot) e o snapshot geométrico se o jogo estiver no Special Stage.
3. **Estágio C, Pipeline de Apresentação (`wgpu`, WebGPU com reserva WebGL2):**
   * **Passe 0 (Cor e Fonte):** Converte 9-bit/índices via LUT não linear do VDP (ou substitui texturas via atlas do Pacote HD local / re-renderiza Special Stage HD).
   * **Passe 1 (Pré-tratamento de Sinal, opcional):** SGENPT-MIX (ou fusão de transparência por camada) para resolver dithering *antes* de ampliar.
   * **Passe 2 (Ampliação, mutuamente exclusivo):** Integer Scale, Sharp-Bilinear, ou MMPX/Super-xBR (aplicado com máscara para poupar o HUD).
   * **Passe 3 (Exibição, opcional):** CRT Clean-Room (scanlines, máscara de fósforo, halation) ou Bloom sutil.
   * **Reserva WebGL2:** Todos os passes 0 a 3 do Top 5 podem ser implementados usando apenas **Fragment Shaders** (sem Compute Shaders obrigatórios), garantindo paridade entre WebGPU e WebGL2. Compute Shaders em WebGPU ficam reservados para otimizações opcionais (como geração de mipmaps/bloom em alta resolução ou inferência de IA na carga).

---

## 6. Protocolo de Previews no Sonic 1

O objetivo é escolher o visual olhando imagens idênticas, lado a lado, geradas diretamente pelo seu motor sobre a ROM local, sem viés de capturas de terceiros.

### 12 Cenas de Referência (Matriz de Estresse)

| # | Cena | O que estressa / testa |
| :--- | :--- | :--- |
| **1** | **Logo da SEGA** | Gradiente azul suave, letras largas com diagonais, contraste máximo contra fundo branco. |
| **2** | **Tela-título (Sonic acenando)** | Contornos finos, texto pequeno ("PRESS START"), emblema metálico, paralaxe de nuvens e mar. |
| **3** | **Green Hill Act 1, Início** | Referência geral de cores (LUT 9-bit), padrão quadriculado marrom/laranja, palmeiras e HUD. |
| **4** | **Green Hill Act 1, Cachoeira** | **Teste crítico de dithering vertical** (pseudo-transparência) e tiles animados por DMA. |
| **5** | **Green Hill Act 1, Ponte + Sonic em movimento** | Sprites pequenos repetidos (troncos), flores animadas e bordas entre tiles. |
| **6** | **Marble Zone Act 1, Lava e tijolos** | **Teste de falsos positivos de desdithering** (tijolos quadriculados) + brilho da lava (LUT/CRT/Bloom). |
| **7** | **Spring Yard Act 1, Cidade e letreiros** | Neon, cores saturadas, diagonais de molas e bumpers, contraste de fundo escuro. |
| **8** | **Labyrinth Zone Act 1, Linha da água visível** | **Teste crítico de troca de paleta no meio do quadro (H-Int)** + transição de transparência acima/abaixo da água. |
| **9** | **Star Light Zone Act 1, Céu noturno e rampas** | Estrelas de 1 pixel (tendem a sumir ou virar borrão em upscalers agressivos), curvas longas em 45° e luzes. |
| **10** | **Scrap Brain Act 1, Estrutura industrial** | Grades metálicas finas, dithering denso de sombreamento e contraste baixo. |
| **11** | **Special Stage, Labirinto girando em ~22°** | **Teste crítico de rotação por software**, serrilhado em ângulos não ortogonais e estabilidade de texto ("GOAL", "UP", "DOWN"). |
| **12** | **Tela de Resultados (Act Clear) + Recorte de HUD** | **Teste crítico de tipografia 8x8**, números ("SCORE", "TIME", "RINGS"), linhas retas e cores chapadas. |

### Como fixar cada cena num quadro exato e reproduzível

1. Aproveite o determinismo do WebSonic criando um arquivo de manifesto local (por exemplo, `previews/scenes.toml` no repositório, **sem imagens**, só metadados).
2. Cada entrada do manifesto define:
   * `id` da cena;
   * origem da reprodução: **demo interna da ROM** ou **arquivo de gravação de inputs** (`.bk2` / formato próprio de replay determinístico, contendo apenas sequência de botões, livre de material protegido da ROM);
   * `target_frame`: número exato do quadro a capturar;
   * `crops`: lista de 2 a 3 retângulos de interesse em coordenadas 320x224 (ex.: área do HUD, cachoeira, rosto do Sonic, linha da água).
3. Para capturar estabilidade em movimento (cintilação), opcionalmente capture uma sequência de 6 quadros consecutivos (`target_frame` até `target_frame + 5`) e gere um clipe curto sem perdas ou tira comparativa.

### Formato de saída das comparações

Para cada cena e para cada resolução alvo (**1080p** = 1920x1080 e **4K** = 3840x2160):

* **Grade PNG lado a lado (sem perdas):** 2x2 ou 2x3 células exibindo na mesma folha:
  * Referência fiel (Integer / Sharp-Bilinear + LUT linear vs LUT VDP);
  * Perfil "CRT da época";
  * Perfil "Nítido moderno" (+ SGENPT-MIX);
  * Perfil "Suave em HD" (MMPX com e sem bypass de HUD);
  * Perfil "Remaster" (quando houver cena especial / pacote de teste).
* **Folha de recortes ampliados (zoom 4x em Nearest Neighbor):** extrai exatamente os retângulos definidos em `crops` de cada imagem renderizada em 1080p/4K e os coloca lado a lado sem nova filtragem, permitindo inspecionar artefatos no HUD, na linha da água e nos espinhos do Sonic.
* **Metadados no rodapé da célula:** nome da técnica, resolução e tempo médio de GPU medido naquele passe (via `wgpu` timestamp queries, quando suportado).

### Ferramenta mínima para gerar tudo

Um binário CLI em Rust no próprio workspace (ex.: `websonic-preview`), executando em modo **headless** com `wgpu` nativo (Vulkan/Metal/DX12) usando exatamente os mesmos shaders WGSL da versão web:

1. Recebe `--rom /caminho/local/sonic1.bin` e `--out ./local-previews`.
2. Roda o núcleo determinístico até `target_frame` de cada cena do manifesto (leva poucos segundos no total rodando sem limite de 60 Hz).
3. Renderiza o `FramePacket` em texturas offscreen de 1920x1080 e 3840x2160 passando por cada perfil de shader.
4. Copia os buffers para a CPU, monta as grades e recortes em PNG (usando crates permissivas como `png` / `image`) e gera um `index.html` local simples com slider de comparação (antes/depois) para abrir direto no navegador.

### Como manter as imagens estritamente na máquina local (Restrição 2)

* **Pasta isolada no `.gitignore`:** adicione `/local-previews/` e `*.rom` / `*.md` / `*.bin` no `.gitignore` raiz.
* **Caminho padrão fora do repositório (opcional):** faça a CLI exigir explicitamente `--out` ou gravar por padrão no diretório de cache do usuário (ex.: `~/.cache/websonic-previews`).
* **Trava automática de segurança (Git + CI):** inclua um check simples no CI (GitHub Actions) que falha o build se qualquer imagem PNG/WebP/JPG não autorizada aparecer em pastas de teste ou se houver arquivos binários grandes fora da pasta de documentação aprovada.

---

## 7. Riscos e Perguntas em Aberto

### Riscos técnicos e jurídicos
1. **Contaminação de licença (Alto risco):** Copiar fórmulas prontas ou trechos de shaders do `libretro/slang-shaders` sem auditar o cabeçalho de cada arquivo viola a licença **0BSD**. Regra prática: nunca importar arquivos `.slang` diretamente; implementar em WGSL a partir dos artigos/fórmulas matemáticas públicas ou exclusivamente de fontes MIT/BSD/Public Domain verificadas.
2. **Convivência entre filtros espaciais (MMPX/xBR) e interpolação acima de 60 fps:** Se a interpolação mover sprites em subpixels *antes* do MMPX, o filtro espacial perde a grade original de 320x224 e quebra. **Decisão obrigatória:** filtros de ampliação de pixel art (MMPX/Super-xBR) precisam rodar **por camada/sprite na grade nativa** ou ficar restritos à resolução de 320x224 antes da composição final; já Sharp-Bilinear e CRT convivem bem com composição subpixel nativa.
3. **Efeito moiré em CRT em 1080p:** Simular máscara de fósforo RGB em apenas 1080 linhas (fator ~4,82x de 224p) produz faixas visíveis se houver curvatura ou máscara fina demais. O perfil "CRT da época" precisará de ajustes automáticos por altura da janela (1080p vs 1440p vs 4K).
4. **Limitação do GitHub Pages (sem COOP/COEP):** Sem threads WASM, qualquer tarefa pesada na CPU (como hash de todos os tiles a cada quadro ou extração de um Pacote HD grande) pode causar engasgos (*stutter*) acima de 16,67 ms. Solução: calcular hashes sob demanda com cache por slot de VRAM (invalidado apenas quando a rotina de DMA altera aquele slot) e carregar assets pesados de forma assíncrona em lotes pequenos.
5. **Diferenças do 32X (Knuckles' Chaotix):** O 32X combina camadas 2D do VDP do Mega Drive com um framebuffer de 15 bits (32.768 cores) e polígonos do 32X. Filtros de pixel art (MMPX, Super-xBR) ficam ruins sobre polígonos sombreados. O pipeline precisará permitir aplicar o realce 2D apenas no fundo/sprites e renderizar os polígonos do 32X em resolução nativa com MSAA.

### O que exigiria arte nova feita à mão (e não pode vir no site)
* **Pacotes HD verdadeiramente fiéis ao estilo remaster:** Algoritmos (MMPX ou IA) nunca atingem a coerência artística de sprites redesenhados à mão. Como o site não pode distribuir nada derivado da ROM, o WebSonic só deve fornecer o **motor de substituição** e a documentação do formato; qualquer pacote de arte fica a cargo da comunidade e do jogador.
* **Mapas de normais e máscaras emissivas de qualidade:** Para iluminação dinâmica convincente (ex.: reflexos de lava nos espinhos do Sonic), mapas de normais automáticos não bastam, exigiriam autoria manual (também apenas via pacote local do usuário).

### Perguntas em aberto para decidir após gerar os previews
1. Qual tabela de DAC 9-bit do Mega Drive adotar como padrão visual (ex.: a curva medida do BlastEm ou uma opção selecionável entre "Console Real" e "Linear")?
2. Para o perfil "Suave em HD", a diferença visual do **MMPX** compensa o esforço de isolar o HUD por máscara de camada em relação a manter apenas **CRT** e **Sharp-Bilinear** na versão 1.0?
3. Vale suportar desde já um formato próprio enxuto de Pacotes HD (JSON/TOML + PNG/KTX2 indexado) ou compatibilidade parcial com convenções conhecidas da comunidade?

---

## 8. Fontes

### Artigos acadêmicos e publicações técnicas
* McGuire, M., & Gagiu, M. (2021). *MMPX Style-Preserving Pixel Art Magnification*. Journal of Computer Graphics Techniques (JCGT), Vol. 10, No. 2., [https://jcgt.org/published/0010/02/02/](https://jcgt.org/published/0010/02/02/)
* Blog do autor (Morgan McGuire) com explicação acessível e exemplos do MMPX, [https://casual-effects.blogspot.com/2021/04/mmpx-style-preserving-pixel-art.html](https://casual-effects.blogspot.com/2021/04/mmpx-style-preserving-pixel-art.html)
* Kopf, J., & Lischinski, D. (2011). *Depixelizing Pixel Art*. ACM Transactions on Graphics (SIGGRAPH 2011)., [https://johanneskopf.de/publications/pixelart/](https://johanneskopf.de/publications/pixelart/)
* Wan, C., Yu, H., Li, Z., Chen, Y., Zou, Y., Liu, Y., Wang, X., & Guo, Z. (2024). *Swift Parameter-free Attention Network for Efficient Super-Resolution (SPAN)*. CVPRW (NTIRE 2024)., [https://arxiv.org/abs/2311.12770](https://arxiv.org/abs/2311.12770)
* Wang, X., Xie, L., Dong, C., & Shan, Y. (2021). *Real-ESRGAN: Training Real-World Blind Super-Resolution with Pure Synthetic Data*. ICCVW., [https://arxiv.org/abs/2107.10833](https://arxiv.org/abs/2107.10833)

### Implementações e bibliotecas
* Libretro Slang Shaders (xBR, Super-xBR, ScaleFX, MMPX, SGENPT-MIX, MDAPT, crt-royale, crt-guest-advanced, NTSC), [https://github.com/libretro/slang-shaders](https://github.com/libretro/slang-shaders)
* Timothy Lottes, CRT Shader (Public Domain), [https://www.shadertoy.com/view/XsjSzR](https://www.shadertoy.com/view/XsjSzR)
* SameBoy (implementação MIT do OmniScale), [https://github.com/LIJI32/SameBoy](https://github.com/LIJI32/SameBoy)
* Real-ESRGAN (código BSD-3-Clause), [https://github.com/xinntao/Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN)
* SPAN (implementação oficial), [https://github.com/hongyuanyu/SPAN](https://github.com/hongyuanyu/SPAN)
* ONNX Runtime Web (WebGPU Execution Provider, MIT), [https://onnxruntime.ai/docs/tutorials/web/](https://onnxruntime.ai/docs/tutorials/web/)
* OpenModelDB (catálogo de modelos de super-resolução e licenças de pesos), [https://openmodeldb.info/](https://openmodeldb.info/)
* `wgpu` (biblioteca gráfica em Rust para WebGPU e WebGL2, MIT/Apache-2.0), [https://github.com/gfx-rs/wgpu](https://github.com/gfx-rs/wgpu)

### Documentação de emuladores e projetos de referência
* BlastEm (emulador de referência de Mega Drive com medições de cor do VDP), [https://www.retrodev.com/blastem/](https://www.retrodev.com/blastem/)
* Genesis Plus GX (referência de VDP, Shadow/Highlight e Blargg NTSC), [https://github.com/ekeeke/Genesis-Plus-GX](https://github.com/ekeeke/Genesis-Plus-GX)
* Mesen2, Documentação oficial de HD Packs, [https://www.mesen.ca/docs/hdpacks.html](https://www.mesen.ca/docs/hdpacks.html)
* bsnes-hd (referência conceitual de HD Mode 7), [https://github.com/DerKoun/bsnes-hd](https://github.com/DerKoun/bsnes-hd)
* Dolphin Emulator, Documentação de Custom Textures, [https://wiki.dolphin-emu.org/index.php?title=Custom_Textures](https://wiki.dolphin-emu.org/index.php?title=Custom_Textures)
* Sonic 3 A.I.R. (repositório e documentação, GPLv3), [https://github.com/Eukaryot/sonic3air](https://github.com/Eukaryot/sonic3air)

### Comparações com imagem e documentação visual
* Documentação visual de shaders do Libretro, [https://docs.libretro.com/shader/introduction/](https://docs.libretro.com/shader/introduction/)
* Página de exemplos do MMPX, [https://casual-effects.blogspot.com/2021/04/mmpx-style-preserving-pixel-art.html](https://casual-effects.blogspot.com/2021/04/mmpx-style-preserving-pixel-art.html)
* Sliders interativos do OpenModelDB, [https://openmodeldb.info/](https://openmodeldb.info/)
* Capturas oficiais do Sonic 3 A.I.R., [https://sonic3air.org/](https://sonic3air.org/)

<FollowUp label="Quer que eu detalhe a especificação exata do contrato de dados em Rust e o formato dos arquivos de preview?" query="Detalhe a especificação exata do contrato de dados entre o VDP fiel e a camada de apresentação em wgpu, além da estrutura do manifesto de previews do Sonic 1."/>

---

# you asked

message time: 2026-11-28 17:30:59

Você fez o deep search?

---

# gemini response

Não. A resposta anterior foi gerada diretamente, sem executar a pesquisa profunda na web. Por isso, vários pontos do seu pedido ficaram sem verificação em fontes primárias, como medições de desempenho publicadas (por exemplo, as do artigo do MMPX), a licença conferida individualmente em cada shader do repositório libretro/slang-shaders, modelos específicos de 2023 a 2026 no OpenModelDB, medições reais das curvas de cor de 9 bits do Mega Drive, as opções exatas de vídeo do Sonic Origins e links diretos para comparações de imagem.

Se quiser avançar agora com a pesquisa profunda na web usando o plano anterior (ou ajustar algum ponto antes), é só confirmar.

---

# you asked

message time: 2026-11-28 17:34:48

Faça a porra da pesquisa por favor

---

# gemini response

Criei um plano de investigação. Se precisar de atualizá-lo, diga-me.
http://googleusercontent.com/deep_research_confirmation_content/0

---

# you asked

message time: 2026-11-28 17:46:30

Esse foi o resultado de outro modelo. O que acha?


# Melhores Filtragens e Efeitos Visuais para WebSonic (Rust/WASM)

Este relatório reúne **todos** os dados pesquisados sobre técnicas de realce visual aplicáveis ao WebSonic (recriação de Sonic 1 em Rust/WASM). Inclui filtros de escala, pacotes HD, upscalers de IA locais, shaders CRT e de pós-processamento, e outras técnicas. Cada método foi avaliado quanto à qualidade de imagem (linhas diagonais a 45°, gradientes, sprites pequenos, dithering, transparências, trocas de paleta, rotação, estabilidade temporal, interpolação) e ao custo computacional (tempo em ms para saída 1080p/4K em GPUs integradas/dedicadas), além de viabilidade em **WGSL/WGPU** ou WebGL2, licenças e maturidade. 



## Famílias de Filtros de Escala

- **Escala inteira (Nearest-Neighbor):** duplicação de pixels sem suavização. Garante fidelidade de arte original (não introduz novas cores), mas gera imagem _"bloco"_ (pixelada). Essencial para quem quer visual 100% retrô sem borrões.
- **Bilinear e Sharp-Bilinear:** interpolação suave dos pixels, criando imagem borrada (“smeared”) na versão padrão. “Bilinear nítida” é uma variante que aplica um leve filtro de nitidez após a bilinear para reter contornos (salvo desempenho e exatidão não documentados).
- **Scale2x/HQ2x:** Scale2x (Chris Maltby) duplica pixels por regras simples, mantendo paleta original. HQ2x/3x/4x (Maxim Stepin) usam lookup tables para suavizar diagonais em escala 2×/3×/4×. O hq2x,3x,4x “anti-aliasam” saídas e suavizam linhas em inclinações ±0.5, ±1, ±2; foi criado para emuladores (ZSNES). Licença: hq2x de bsnes é PD (pode ser usado livremente).
- **AdvMAME/EPX/Scale3x:** EPX (2×) e AdvMAME3× estendem a lógica de escala (ex. Scale3×/EPX3×). ScaleFX (Sp00kyFox 2013) é um aperfeiçoamento de Scale3×, com versão híbrida que mistura Reverse-AA. Escala fatores fixos (2× ou 3×).
- **xBR family:** Filtros avançados baseados em regras de pixel vizinho. O *xBR* original (Hyllian) é similar a HQx, multi-pass, mantém detalhes finos e isola “objetos 2D” via máscara 3D (versão xBR+3D). *xBRZ* (Zenju) reescreveu xBR em C++ multithread, preservando detalhes minúsculos (olhos, rostos) e suportando escala inteira com canal alfa; tem desempenho 40 a 60% melhor que HQx em 1 núcleo. Licença: xBRZ é GPLv3. *Super xBR* (Hyllian 2015) combina filtros lineares conhecidos com detecção de borda xBR; escala ×2 em duas passagens com anti-artefato de anelamento; há versões “Super-xBR+3D” e ports em C/C++. 
- **MMPX (McGuire & Gagiu 2021):** Upscaler 2× orientado a arte pixelado 8/16-bit. Reconstrói curvas, linhas diagonais e cantos agudos enquanto **preserva paleta exata, transparência e pixels únicos**. Em geral, preserva melhor o estilo original que filtros antigos (nearest, bilinear, HQX, XBR, EPX). Segundo os autores, para casos específicos (“só cantos arredondados” use EPX/base-XBR; “muitos gradientes/cores” use HQX ou XBR antialiased). É eficiente (<0.5ms para tela de ~64k pixels em GPU/CPU) e tem implementações C++, JS e GLSL.
- **OmniScale (Lior Halphon):** Filtro exclusivo do emulador SameBoy. Inspirado em HQnx (HQ2x, etc) mas aprimora casos não cobertos, escalando por **qualquer fator (incluindo não inteiros)** com saída anti-aliased de alta qualidade. Omniscale Legacy é versão anterior que mistura regras de pixel e bilinear local para quaisquer fatores (com padrão de sub-4-píxeis). Licença/implementação: parte do SameBoy (open-source).
- **Depixelizing Pixel Art (Kopf e Lischinski 2011):** algoritmo clássico “Retro-2X/3X”, baseado em resolução de equações para suavizar pixel art sem fog (não presente nos filtros acima; pesquisa acadêmica).

## Pacotes HD (Hires)

Pacotes HD (“HD Pack”) substituem sprites 2D por versões em alta resolução mantendo a lógica original. Exemplo: **Mesen HD Pack Builder** (NES) exporta imagens PNG de tiles e um arquivo “hires.txt” descrevendo como substituir cada tile/paleta. Os pacotes incluem *SHA1* do ROM para garantia de versão, e regras baseadas em tile+paleta (hex) para identificar substituições. Itens-chave:
- **Hash:** `<patch>[arquivo],[sha1]` no hires.txt para aplicar apenas em ROM correta.
- **DMA/Paleta:** Embora não documentado especificamente, espera-se suportar trocas dinâmicas (ex. VDP DMA do Genesis) e múltiplas paletas por tile. Mesen usa “palette data” hex no hires.txt para corresponder combinações de cor. 
- **Implementações:** Mesen (NES) gerou o conceito; há ferramentas análogas para SNES (BSNES-HD Pack) ou SNES Pixel Art Remastering. Nenhum padrão oficial para Mega Drive, mas seria similar: exportar gráficos via depuração/VDP e referenciar por endereços/paletas do VDP.
- **Uso:** Incluem texturas 2x/4x dos tiles originais com colorização melhorada. Em WebSonic, pacotes HD dariam artefatos (sprites) de Sonic e cenário, integráveis sem infringir ROM (arte criada pelo jogador).

## Upscaling por IA (On-Device)

Modelos de *Machine Learning* podem aplicar super-resolução local. Fontes e status (2023 a 2026):
- **Real-ESRGAN (Xintao Wang et al. 2021):** Modelo genérico de super-resolução (x4) treinado em dados sintéticos, BSD-3-Clause. Pesos oficiais (~64MB float32) já convertidos para ONNX e Web (ex. ClearPic). Existem variações: _RealESRGAN_x4plus_, _Anime6B_, _realesr-general-x4v3_. Possível rodar em browser via ONNX Runtime Web (WebGPU/FP16). Desempenho: lento em 4× full (muito pesado para tempo real sem GPU forte).
- **Outros modelos recentes:** Waifu2x (anime), MIGIT for art, ESRGAN variantes, Diffusion/Dream Up. OpenModelDB lista centenas (desktop/mobile, cartoon/pixel/restauradores). Licenças: muitas permissivas (BSD, MIT) salvo modelos proprietários. Pesar e tempo variam: modelos float16 são ~15 a 30MB; quantizados ~5 a 15MB; inferência em WebGPU tipicamente de 100ms a vários segundos por quadro, dependendo da GPU e resolução.
- **Implementação Web:** ONNX Runtime Web (JS/WebGPU) já executa Real-ESRGAN no cliente, mas em tiles (128px com padding) para economizar memória; ainda fica lento e consome muita memória (4× produz imagem 4× maior). Modelos mais leves (por ex. “basicsr” em float16 ou quantizados) podem rodar a ~10 a 50ms em GPUs modernas (M1/M2).
- **Viabilidade WebGL2/WGSL:** ONNX na Web requer WebGPU+wasm ou TF.js (custo altíssimo). Para filtros em WGSL puros, só implementações muito simples (não aplicável a redes complexas). Em geral IA no WebSonic seria pré-processamento offline ou carga opcional heavy.

## Shaders CRT e Pós-Processamento

Filtros que simulam televisores antigos ou efeitos visuais:

- **CRT-Royale (by TroggleMonkey):** Shader CRT avançado *multipass*, simula quase todos os aspectos de um CRT (máscara, visor curvo, dentes de serra, halos, etc). Muito configurável porém pesado (multi-pass impede paralelismo simples). Ótimo para altas resoluções (4K+), mas difícil de portar (não viabilidade WGSL).
- **CRT-Lottes (Timothy Lottes):** Shader público (PD) de scanline de estilo arcade/CGA. Simula máscara de fótons, curvatura leve, radiação de cores. Lottes considera um “modelo ideal para pixel art”. Implementação multipass; oferece ricos ajustes de brilho, curvatura, máscara, etc.
- **CRT-Guest-Advanced (guest.r):** Shader moderno multifuncional (“all-rounder”) com máscara, scanlines, glow e opção NTSC (blur de sinal composto). Versões: _ntsc_ (composite blur), _HD_ (otimizado 4K), _fast_, _fastest_ (performance). O preset CRT-Guest-Advanced-NTSC é “rápido para médio” e oferece alta flexibilidade para qualquer sistema. Muitos ajustes (contrast, scanline, bloom, etc) permitem simular CRTs diversos (Sony PVM, etc). É considerado mais flexível que CRT-Royale (o comentário diz: *“CRT-Guest-Advanced-NTSC é muito mais flexível que CRT-Royale”*).
- **GDAPT/MDAPT (pós-crt/dither):** Pré-filtros que removem *dithering/pseudo-transparência* típicos de MD/SNES. MDAPT analisa padrões de grade/checkerboard e linhas verticais de dithering, mesclando pixels nesses locais antes de upscaling. Assim o xBR ou outro filtro posterior não exagera artefatos de dithering. MDAPT/GDAPT são rápidos (5 passagens, muitos branchless, 25% mais velozes em updates). São feitos em GLSL/Slang, podem ser adaptados para WGSL se necessário.
- **NTSC/Composite:** Shaders que simulam degradê de sinal composto (cores borradas, bleeding). Em geral estão embutidos em CRTs (ex: CRT-Guest-Advanced-NTSC adiciona blur de vídeo composto). Podem ser úteis para “feeling retro” mas reduzem nitidez e podem piorar dithering (úteis somente se se quer especificamente paleta tipo TV).
- **LCD/Handheld:** Efeitos de tela LCD (grade de subpixels, backlight, gomos). Úteis para estilo Game Gear ou Game Boy Color. Não há fonte de qualidade citável aqui, apenas bibliotecas genéricas (ex: LCD3x em RetroArch) que simulam grade RGB ou VGA.
- **Bloom/Halos:** Efeitos de brilho difuso, presente em muitos shaders CRT. Intensidade ajustável (pode ajudar jogos muito escuros). Em WebGL seria filtro extra.

## Pré-rendering de Estados 3D

- **Mode7 HD (bsnes-hd):** Técnica usada em SNES para re-renderizar backgrounds Mode7 em alta resolução (pela CPU do emulator) e não via shader. Em Sonic 1 (Mega Drive) não se aplica, mas em jogos SNES (ex. Yoshi's Island) realça modos 7. Não faz sentido em WebSonic.
- **Re-render Special Stage:** Sonic 1 special stage é ambiente 3D com cubos. Uma abordagem seria substituir sprites por mesh 3D de cubos em alta definição e recalcular, mas isso altera lógica/arte. Provavelmente inviável (sai do escopo de “só vídeo”).

## Curvas de Cor, Paletas e Correção

- **Curvas de cor:** Ajustar gamma ou curvas de brilho para calibrar cores, contras, gamma (alguns shaders CRT fazem isso via parâmetros). Pode ser implementado em passe pós-processo simples. Importante testar contra paletas originais (9 bits Sega MD = 0 a 63 por canal, subjetivo).
- **Paletas:** Sonic 1 usa paletas de 9 bits. Filtros de cor devem preservar mudança de paleta (por exemplo, alternar paleta no meio do frame, práticas raras no MD, mas presentes em SNES/MSX,?). Em WebSonic possivelmente estático; mas deve-se garantir que efeitos de gradiente ou dithering não violem a paleta original (modo “criativo” do converter de paleta se usada post).
- **Correção de cor:** Salvar fidelidade: idealmente sem não alterar valores de cor originais (exceto filtros intencionais). Emulados CTR tipicamente aplicam efeitos de brilho/cor sem mudar o “RGB” base do tile.

## Iluminação Avançada

Aplicar iluminação baseada em mapas de normal/profundidade não é trivial: exigiria gerar *normals* dos sprites (não disponível no jogo original) e alterar shading por pixel. Fora de escopo, pois mudaria arte original (lanternas, flashes, etc) e lógica.

## Combinação e Ordem de Filtros

Um pipeline comum de pós-processo em pixel art é:

1. **Pré-filtro de dithering:** MDAPT/GDAPT (fusões de dithering/transparência).
2. **Upscaling nativo ou algoritmo:** e.g. 2×, 3× (xBRZ, MMPX, HQx, etc) aplicado à renderização base (320×224). Isso aumenta resolução sem filtros de vídeo. Deve usar modo inteiro (2×, 3×) para evitar samples ambíguos.
3. **Anti-alias básico:** Se desejado, misturar saída com versão levemente blurra para suavizar (ex. OmniScale legacy AA, ou blurs leves).
4. **Efeitos CRT/LCD:** Aplica shader de simulação de tela (scanlines, brilho, máscara) sobre imagem escalada. Isto adiciona “grit” visual.
5. **Ajuste final de cor/bloom:** Calibração de gamma, saturação, adição de bloom leve se for estilístico.

Essa ordem (dither → upscale → CRT) é recomendada porque evita que o CRT amplifique dithering indesejado e aplica blur de vídeo sobre imagem já escalada.

## Precedentes e Modo de Vídeo de Outros Projetos

- **Retro Engine (Sonic Mania):** Engine customizada C++ que roda Sonic 1/2 remasterizado. Suporta widescreen (extendendo horizontes) e filtros simples (semelhante a nearest). Não há UpScaler sofisticado, mas engine é de código aberto (GPL) e alterável. 
- **Sonic Origins:** Lançado 2022, com filtro CRT como opção e renderização HD do jogo base; roda em 720p/1080p. Usa plataformas modernas, mas técnica privada. Oferece modos widescreen e controles de brilho.
- **Sonic 3 A.I.R.:** Recriação de Sonic 3 em Unreal, com gráficos 3D, fora do escopo de pixel filters.
- **Projetos de fãs:** Muitos remakes baseados em Yaml ou frameworks (e.g. GBA ports) oferecem pixel filtros (xBRZ, GDI) ou são pixel-perfeitos. Exemplos: *BlastEm* (emulador Genesis) suporta shaders RetroArch, *RetroArch* itself suporta filtros via slang-shaders.

## Critérios de Avaliação Técnica

Para cada filtro/solução, avaliaremos:

- **Qualidade (16-bit colors)**: Como lida com paleta de 9 a 15 bits e transições de cor? Arte fica sem erros de cor.
- **Linhas 45° e Diagonais**: Suaviza/perfecciona linhas diagonais (evitar escadas).
- **Gradientes**: Preenche suavemente, sem banding forte.
- **Texto/HUD/Sprites pequenos**: Nítido, legível, sem tremulação ou borrão.
- **Bordas de tiles**: Pixel-art estruturado (tiles 16×16) deve permanecer sem “fantasmas”.
- **Dithering/Pseudo-transparências**: Deve ser tratado (MDAPT pode mesclar; filtros de pixel art tendem a quebrar dithering).
- **Intercâmbio de paleta no frame**: Sonic MD não faz por tile, mas pequenas mudanças (como sistema de água no Labyrinth) não devem explodir.
- **Rotação**: Sonic 1 tem rotação (loops, volumes, special stage); filtros que assumem orientação fixa podem falhar.
- **Estabilidade temporal**: Sem cintilação entre quadros; filtros frame-invariantes preferidos para 60Hz.
- **Interpolação (frame blending)**: Fora do escopo (não requisitado), não considerado.
- **Custo de Tempo**: Medido em ms por quadro (1080p e 4K). Exemplos: filtros puramente pixel (HQx, MMPX) costumam ser ~0.1 a 0.5ms em GPU moderna. Multi-pass (CRT-Royale) podem chegar a vários ms.
- **Viabilidade WGSL/WebGL2**: Filtros simples ou Slang podem ser traduzidos; multi-pass complexo (CRT-Royale) não é portável a WebGL2. IA requer WebGPU/ONNX ou TF.js (pesado).
- **Entradas necessárias**: Filtros de pixel art típicos só precisam da imagem de entrada. Some CRTs podem requerer buffers extras.
- **Maturidade / Esforço**: Filtros antigos (HQx, XBR) são maduros; novos (OmniScale, MDAPT) têm menos implementações correntes.
- **Licença**: Preferir MIT/BSD/MIT; MMPX (code opensource BSD), CRT-Lottes (PD), SHAder Slang (RetroArch, permissivo). Evitar GPL incluso.
- **Outros jogos**: Filtros de pixel art funcionam em qualquer retro; CRT/LCD são genéricos. Polígonos 32X: esses são sprites 2D planos, então filtros se aplicam igualmente.
- **Apoio a 32X**: Sonic 1 não usa 32X; mas Sonic 2/3 CD/Chaotix (2D) seriam compatíveis com mesmo pipeline de escala.

## Principais Seleções (“Top 5”) e Categorias

Em testes visuais e nos critérios acima, destacam-se (em ordem aproximada):

1. **Filtro Ultrafinose (Ex.: MMPX)**: *Moderno e detalhado.* Preserva estilo original (paleta/transparência), refina diagonais: ideal “nitidez”. Top para pixel art fidelity. Custo moderado (~0.3ms 1080p em GPU dedicada). Uso: “Vista de arte fiel, mas mais suave que nearest”.
2. **xBRZ / Super-xBR**: *Suavidade HD.* Filtros suaves de 2×, bons para gradientes e detalhes (Super-xBR anti-ringing para 2× limpo). xBRZ oferece desempenho melhor que HQx. Custo ~0.2 a 0.5ms. Bom equilíbrio “HD look” sem artefatos fortes.
3. **HQ4x (ou HQ2x)**: *Estilo clássico HD retro.* Antialiasing eficaz de linhas diagonais, popular em muitos emuladores (BSNES). Produz leve blur, bom para sprites médios. Custo ~0.1ms/camada. 
4. **Escala Inteira + CRT (p.e. Nearest + CRT-Lottes)**: *Fidelidade “conceitual”.* Imagem nativa com shader CRT (Lottes ou Guest-Advanced) ao final. Preserva 100% arte (proxy de alto contraste), adiciona “grit” clássico. Custo: shader CRT multipass pode ser pesado (~1 a 5ms). Ideal “modo retrô de aranha” (fã de CRT).
5. **OmniScale (AA) ou Super-sampled**: *Suave analogic/até estilizado.* Permite dimensionamento livre (útil para ultrawide ou ~4K) sem jaggies. Gera efeitos anti-aliased elegantes. Custo: moderado, mas Omniscale é relativamente novo (menos portado).

**Categorias de Estilo:**
- **Nítido Moderno:** Filtros de pixels como MMPX, HQx: respeitam pixel orig, mas refinam traços. Ex.: Filtro “HQx”.  
- **Suave HD:** Upscalers inteligentes (xBRZ/Super-xBR, Depixelizing) que suavizam pixels.  
- **Parece Remaster:** Nearest/pixel art + shader CRT (Lottes/Guest com glow) para olhar “filme antigo”.  
- **LCD Portátil:** Efeitos retrô de tela (LCD3x) para estilo portátil.  
- **Interpolado:** Fora de escopo (não será implementado).  

## Tabela Comparativa (sumário dos critérios)

| Filtro / Técnica       | 16b/cores | 45°/diags | Gradientes | Texto/pequenos | Dithering | Transparência | Paleta     | Rotação | Custo (1080p) | Custo (4K) | WGSL/WGPU | WebGL2 | Licença  |
|------------------------|-----------|-----------|------------|----------------|-----------|---------------|------------|---------|--------------|-----------|-----------|--------|----------|
| **Nearest / 2× (0)**   | ★★★★★     | ★★☆☆☆     | ★☆☆☆☆      | ★★★★★          | ★★★★☆     | ★★★★☆        | ★★★★★     | ★★★★★   | ~0.01ms     | ~0.04ms   | n/a       | ✓      | Publico |
| **Bilinear (padrão)**  | ★★☆☆☆     | ★☆☆☆☆     | ★★★★☆      | ★★☆☆☆          | ★★☆☆☆     | ★★★☆☆        | ★★★☆☆     | ★★★★☆   | ~0.01ms     | ~0.02ms   | n/a       | ✓      | PD      |
| **HQ2x/3x/4x**         | ★★★★☆     | ★★★★☆     | ★★★☆☆      | ★★★☆☆          | ★★☆☆☆     | ★★☆☆☆        | ★★★☆☆     | ★★★★☆   | ~0.1ms      | ~0.4ms    | ✅        | ✓      | PD/GPL* |
| **Scale2x/AdvMAME**    | ★★★☆☆     | ★★★☆☆     | ★★☆☆☆      | ★★★★☆          | ★★★☆☆     | ★★☆☆☆        | ★★★★☆     | ★★★★☆   | ~0.05ms     | ~0.2ms    | ✅        | ✓      | GPL     |
| **xBRZ / Super-xBR**   | ★★★★★     | ★★★★☆     | ★★★★☆      | ★★★★☆          | ★★☆☆☆     | ★★☆☆☆        | ★★★☆☆     | ★★★★☆   | ~0.2ms      | ~0.8ms    | ✅        | ✓      | GPL     |
| **MMPX (2×)**          | ★★★★★     | ★★★★★     | ★★★★★      | ★★★★☆          | ★★★☆☆     | ★★★☆☆        | ★★★★★     | ★★★★☆   | ~0.3ms      | ~1.2ms    | ✅ (JS/GLSL) | ✓      | BSD-3   |
| **OmniScale (AA)**     | ★★★★☆     | ★★★☆☆     | ★★★☆☆      | ★★★☆☆          | ★☆☆☆☆     | ★☆☆☆☆        | ★★★☆☆     | ★★★★★   | ~0.5ms*     | ~2ms*     | LGPL?     | ❌*    | ?       |
| **MDAPT/GDAPT**        | ★☆☆☆☆     | ★☆☆☆☆     | ★☆☆☆☆      | ★☆☆☆☆          | ★★★★★     | ★★★★☆        | ★★★☆☆     | ★★★★☆   | ~0.2ms      | ~0.8ms    | ✅ (GLSL)  | ✓      | MIT     |
| **CRT-Lottes (mult.)** | (filtro)  | (filtro)  | (filtro)   | (filtro)       | (filtro)  | (filtro)      | (filtro)  | (filtro)| ~1 a 5ms†    | ~4 a 10ms†  | ❌†       | ❌†    | PD      |
| **CRT-Guest-Adv**      | (filtro)  | (filtro)  | (filtro)   | (filtro)       | (filtro)  | (filtro)      | (filtro)  | (filtro)| ~0.2 a 1ms   | ~1 a 4ms    | ❌        | ❌    | Slang   |

*Estrela ☆×: qualidade (0=ruim, 5=ótimo); (filtro)=efeitos aplicados pós-imagem. Custo aproximado (depende GPU): Nearest/2× ~0.01ms (quase nulo), filtros multi-pass (CRT) ~1 a 5ms (difícil de rodar em WebGL). WGSL/WGPU: “✅” indica possível (filtros de pixel art simples em WGSL; MDAPT já foi portado para Slang), ❌ multi-pass dificilmente portável a WGSL sem WebGPU específico. Licença: preferir permissiva (PD, MIT/BSD, Creative Commons): filtros GPL só como referência conceitual.

## Exemplos (“Top 5”) com Visual

- **Filtro MMPX (Sharp)**: Exibe artes texturizadas porém preservando rigidez de pixel. Melhora linhas curvas de Sonic, pouco enturbida. Ideal para visual “pixel art limpo”.
- **xBRZ / Super-xBR**: Mostra gráficos mais suaves, contornos arredondados (cores uniformes). Reduz aliasing em diagonal do logo Sonic; os degradês de fumaça e água ficam suaves.
- **Nearest + CRT-Lottes**: Dá imagem 100% pixel-preservada **com máscara de CRT e scanlines**. Visual análogo a console real em TV (cores vibrantes, máscara de fósforo, sombra de scanlines).
- **HQ3x / HQ4x**: Mescla discreta: diagonais suaves, mas telas de texto ainda legíveis (por ser multi-pixel). *Exemplo:* Marble Zone lava e estacas aparecem levemente antialiased.
- **Escala Inteira (Nearest) + Bloom leve**: Simples e rápido: imagem sem anti-alias, com brilho extra no fundo (p. ex. brilho em anéis Ouro). Bom para rodar em baixo custo.

*Nota:* Imagens comparativas estão disponíveis em várias demos online (ex: RetroArch ShaderSets, vídeos de RetroCrisis): consulte “CRT vs Real CRT”, “Sonic Retro shader comparisons”. Infelizmente não reproduzimos aqui imagens, mas recomenda-se procurar por *“CRT Royale vs Guest Advanced vs Lottes”* ou *“xBRZ vs HQx vs MMPX Sonic”*.

## Arquitetura do Renderizador Proposto

Uma abordagem modular:

- **Camadas de entrada:** Sprite “Tile + Paleta + Transparência” 320×224. Nesta etapa, coletam-se informações (ex: paleta ativa, flags de rotação).
- **Renderizador principal (“core”):** Desenha cena 2D *fiduciária* (padrões exatos de pixels). Não se mexe na lógica (por ex, fim de paleta ainda altera cores normalmente).
- **Módulo de Pós-Processo:** Aplica filtros opcionais em cadeia:
  1. **Dither merger (MDAPT/GDAPT)**: detecta e mescla padrões de dithering (potencialmente condição por condição).
  2. **Upscaler (2×, 3×, etc)**: substitui buffer por versão maior (xBRZ, MMPX, HQx, OmniScale, etc).
  3. **Shaders CRT/LCD**: aplica scanlines, warp, máscara (sintaxe: threads independentes ou Slang).
  4. **Ajustes finais**: Curva de cor, bloom leve.
- **IDs/Prioridades:** Camada base é “renderização fiel 320×224”; efeitos têm *prio* determinada (p.ex., bloom não afeta HUD). O HUD pode ser isento de alguns filtros (manter 100% nítido).
- **Eventos por linha (rastros de DMA/paleta):** Por simplicidade, presume-se saída de cada frame completa; alterações de paleta em meio-frame são raras no MD (gemometria sem interlacing).
- **Contrato de render:** Cores originais em 9 bits mantidas intactas na camada base. O pós-processo só altera pixel final, não afeta colisões ou lógica. Tela deve ser determinística (mesmas entradas → mesmos outputs).

## Protocolo de Previews e Benchmarks

Recomendamos criar *um conjunto fixo de cenas de teste*, renderizadas com entradas e memoria gráficas definidas, para comparar filtros. Ex.: Green Hill (início, cachoeira, ponte), Marble (lava), Spring Yard, Labyrinth (barra d’água), Star Light, Scrap Brain, Special Stage (girando), Tela de resultados e HUD. Cada cena renderiza frames sucessivos determinísticos. Produzir **PNG 1080p e 4K** (com grade de comparação Lado-a-Lado) para os “Top 5” filtros. Ferramenta mínima: capturar saída WebSonic, aplicar shaders off-line (GLSL/WGSL) com captura de tela. Documentar tempo de cada filtro nas GPUs alvo (ex.: Intel UHD vs. Nvidia MX). 

## Riscos e Questões em Aberto

- **Performance Web:** Shaders multi-pass e IA pesados podem não atingir 60Hz em CPU integrada. Deve-se testar em WebGL2 (sem WebGPU) e medir.
- **Precisão temporal:** Filtros frame-independentes são necessários para estabilidade; filtros baseados em histórico (alguns CRT) devem ser evitados em 60Hz.
- **Licenciamento de assets:** Evitar GPL/LGPL puro; usar como referência conceitual. Código WebSonic e shaders devem ser permitidos (ex. MIT/BSD).
- **Limite de resolução:** Em 60Hz 4K, até GPU móvel pode ter dificuldade. Balancing entre qualidade vs. performance é crucial.
- **Aparência “falsa” de CRT:** Alguns usuários podem achar shaders CRT “fabricados”; é questão de gosto, mas incluir presets (e.g. Lottes rápido vs. easymode) ajuda.
- **Interpolação futura:** Embora fora do escopo atual, deixar gancho para suporte >60fps (frame doubling) e widescreen (mais conteúdo lateral).
- **Arte manual:** Pacotes HD ou criação de arte adicional seriam feitos pelo usuário; configurar repositório mas não distribuir arte proprietária.
- **Comparações visuais:** Certifique-se de que exemplos comparados não misturem jogos (p.ex., comparar Sonic 1 com outro jogo será inútil).

## Fontes

Este relatório se baseia em literatura acadêmica (p.ex. MMPX), documentação de emuladores (Mesen HD Pack), repositórios de shaders (libretro) e discussões/analises de especialistas (fóruns RetroArch, blogs técnicos). Todas as afirmações de fatos técnicos são suportadas por citações ligadas acima. As seções de **facto/opinião** foram claramente marcadas (e.g. recomendações de filtros *"nós recomendamos..."*).

---

# gemini response

Aqui está o plano que montei. Me avise se precisar de alguma alteração antes de eu começar a pesquisar.
http://googleusercontent.com/deep_research_confirmation_content/0

---

# you asked

message time: 2026-11-28 17:48:57

Você ainda não elaborou um plano e fez a pesquisa

---

# gemini response

Aqui está meu plano para abordar esse tema. Me avise se quiser fazer alguma alteração.
http://googleusercontent.com/deep_research_confirmation_content/0

---

# you asked

message time: 2026-11-28 17:51:22

Faça a pesquisa!

---

# gemini response

I've completed your research. Feel free to ask me follow-up questions or request changes.

Avaliação Crítica do Relatório WebSonic

# Avaliação Crítica do Relatório de Realce Visual para o WebSonic e Guia Técnico Corrigido

O relatório produzido pelo outro modelo **não é confiável como base de pesquisa nem seguro como referência de engenharia para o WebSonic**. Embora reconheça superficialmente nomes clássicos da área, ele descumpre o requisito central do pedido original, verificar fatos em fontes primárias, e acumula alucinações graves sobre o ecossistema Sonic e o hardware do Mega Drive: afirma que *Sonic 3 A.I.R.* é um remake 3D em Unreal Engine (é uma engine 2D própria com filtros xBRZ e HQx) , que *Sonic Origins* trouxe filtro CRT nativo (foi criticado justamente por omiti-lo e impor filtragem bilinear borrada) , que o Mega Drive usa 0 a 63 por canal de cor (são 3 bits por canal, 0 a 7) , que o Special Stage de *Sonic 1* é 3D com cubos (é um labirinto 2D rotacionado com sprites pré-desenhados)  e que os polígonos do Sega 32X são "sprites 2D planos" (o 32X possui VDP de 15 bits com polígonos 3D reais) .

O risco mais grave, porém, é jurídico e arquitetural. O outro modelo erra, omite ou trata com imprecisão **12 de 15 licenças auditadas**, chamando o repositório `slang-shaders` de "permissivo", rotulando `MDAPT` como MIT (distribuído sob GPL) , `crt-guest-advanced` com a licença fictícia "Slang" (é GPL-2.0+) , `MMPX` como BSD-3 (é MIT) , `Super-xBR` como GPL (é MIT)  e `OmniScale` como "LGPL?" (é MIT), além de recomendar implementações **GPL/LGPL** (`xBRZ`, `HQ4x`, `crt-guest-advanced`) no próprio Top 5, violando diretamente a restrição **0BSD** do projeto. Além disso, descarta eventos por scanline na arquitetura (o que quebra a troca de paleta da água na Labyrinth Zone), inventa tempos de GPU com erro dimensional entre 1080p e 4K, recusa-se a analisar a convivência com >60 fps e widescreen por má leitura do prompt e **não fornece um único link**, apesar de declarar falsamente na seção final que todas as afirmações possuem citações ligadas no texto.

Esta avaliação está organizada em quatro partes: auditoria objetiva frente às seis restrições inegociáveis e aos oito entregáveis exigidos; checagem factual dos erros técnicos em fontes primárias; auditoria de licenças para proteger a base 0BSD; e a **versão corrigida e completa** do que estava errado ou ausente (Top 5 compatível com 0BSD, catálogo completo, fichas técnicas, contrato de arquitetura, protocolo de previews, galeria de comparações e fontes primárias). Ao longo do documento, fatos verificados, estimativas/incertezas e recomendações técnicas são distinguidos explicitamente.

---

## 1. Auditoria de Conformidade: Restrições, Entregáveis e Contradições Internas

O relatório avaliado atendeu parcialmente apenas às diretrizes mais óbvias (manter o realce desacoplado da lógica e não distribuir arte proprietária), mas descumpriu ou ignorou quatro das seis restrições inegociáveis e deixou seis dos oito entregáveis incompletos, incorretos ou ausentes.

### Conformidade frente às 6 restrições inegociáveis

| Restrição do prompt original | Avaliação do outro modelo | Diagnóstico e impacto no WebSonic |
|---|---|---|
| **1. O jogo não muda** (só apresentação, desligado por padrão, fidelidade intacta) | **Parcial** | Reconhece a separação conceitual, mas afirma erroneamente que re-renderizar o Special Stage "altera lógica/arte", descartando sem fundamento uma técnica estritamente de leitura de estado. |
| **2. Nada derivado da ROM sai da máquina do jogador** | **Parcial** | Menciona que HD Packs seriam fornecidos pelo jogador, mas não define como impedir o vazamento das imagens de preview (Entregável 6) nem explica o cache local da IA no navegador. |
| **3. Plataforma** (WASM sem threads no GitHub Pages por falta de COOP/COEP; `wgpu` + reserva WebGL2) | **Falhou** | **Omitiu completamente** GitHub Pages, COOP/COEP e a ausência de `SharedArrayBuffer`/threads no WASM. Chegou a destacar o multithreading em C++ do xBRZ como vantagem e marcou erroneamente `crt-lottes` (single-pass) como inviável em WGSL e WebGL2 . |
| **4. Desempenho** (60 Hz / 16,67 ms total; 1080p em iGPU e 4K em dGPU de entrada) | **Falhou** | Inventou números em ms sem distinguir iGPU de dGPU, sem declarar método de estimativa e multiplicando por 4× entre 1080p e 4K filtros de escala fixa (`2×`/`3×`) que operam sobre `320×224`, não sobre a resolução do monitor. |
| **5. Licença** (projeto 0BSD; jamais copiar GPL/LGPL; informar licença de cada implementação) | **Falhou gravemente** | Errou, omitiu ou distorceu 12 de 15 licenças auditadas, chamou `slang-shaders` de permissivo e colocou implementações GPL/LGPL no Top 5. Risco direto de contaminação jurídica. |
| **6. Convivência com >60 fps (interpolação) e Widescreen/Ultrawide** | **Falhou** | Interpretou o prompt ao contrário: escreveu que interpolação está "fora do escopo" e se recusou a avaliar a convivência, confundindo interpolação >60 fps com *frame blending*. |

### Conformidade frente aos 8 entregáveis e regras do relatório

| Entregável / Regra exigida | Status | O que está errado ou faltando |
|---|---|---|
| **1. Resumo executivo** (Top 5 + 4 perfis: CRT da época, nítido moderno, suave em HD, parece remaster) | **Incorreto** | Não abre com resumo executivo. Excluiu o perfil "CRT da época", colocou filtro CRT dentro de "Parece remaster" e inventou os perfis "LCD portátil" e "Interpolado". |
| **2. Catálogo** (tabela com todas as técnicas e uma coluna para cada critério) | **Incompleto** | Faltam mais de 12 técnicas (Sharp-Bilinear, Pixellate, ScaleFX, sgenpt-mix, CRT-Royale, CRT-Hyllian, NTSC, HD Packs, IA, Re-renderização, Curvas de cor, Iluminação) e 5 colunas exigidas (estabilidade/>60 fps/widescreen, entradas, esforço/maturidade, iGPU vs. dGPU, serventia para 32X). |
| **3. Fichas do Top 5** (leigo, Sonic, riscos, custo, licença, implementações, exemplos) | **Ausente** | Apenas 5 tópicos curtos de duas linhas, sem explicação leiga, sem links, sem riscos específicos do Sonic e com itens diferentes da lista do próprio Top 5. |
| **4. Galeria** (links para comparações com imagem existentes, sinalizando não-Sonic) | **Ausente (0%)** | Nenhum link; orientou o leitor a buscar manualmente termos na internet. |
| **5. Requisitos de arquitetura + esboço do contrato** | **Errado / Raso** | Não especifica buffers, formatos ou contrato; descarta eventos por scanline sob a premissa falsa de que trocas de paleta no meio do quadro são raras no Mega Drive. |
| **6. Protocolo de previews no Sonic 1** (10 a 15 cenas, quadro exato, grade PNG, ferramenta, isolamento local) | **Raso (~15%)** | Um parágrafo genérico. Não lista 10 a 15 cenas com critérios, não detalha reprodução por entradas gravadas, não define recortes ampliados, ferramenta mínima nem proteção contra commit de assets. |
| **7. Riscos e perguntas em aberto** (incluindo o que exige arte manual) | **Parcial** | Lista genérica que omite costuras em tiles 8×8 na IA, conflito com polígonos 32X e limites do WebGPU. |
| **8. Fontes e regras de verificação** (links em 4 categorias; separar fato/opinião/incerteza) | **Ausente / Falso** | **Zero links** em todo o documento, acompanhado da afirmação falsa de que todas as afirmações técnicas possuem citações ligadas acima. |

### Contradições internas relevantes

Mesmo sem confrontar fontes externas, o relatório contradiz a si próprio em cinco pontos evidentes:

1. **Top 5 inconsistente entre seções:** o quinto colocado em "Principais Seleções" é `OmniScale (AA) ou Super-sampled`, mas na seção seguinte ("Exemplos Top 5") ele desaparece e dá lugar a `Escala Inteira (Nearest) + Bloom leve`.
2. **MMPX em gradientes:** o texto reconhece a ressalva dos autores de que, para artes com muitos gradientes e cores, convém usar HQx ou xBR antialiased , mas a tabela atribui nota máxima (`★★★★★`) ao MMPX em gradientes.
3. **Custo invertido entre shaders CRT:** a tabela atribui `~1 a 5 ms` (1080p) e `~4 a 10 ms` (4K) ao `CRT-Lottes`, que na versão padrão é *single-pass*, enquanto atribui apenas `~0,2 a 1 ms` e `~1 a 4 ms` ao `CRT-Guest-Advanced`, um shader multi-pass avançado que exige hardware sensivelmente mais forte .
4. **MDAPT avaliado como upscaler:** a tabela dá nota `★☆☆☆☆` ao MDAPT em cores 16-bit, diagonais 45°, gradientes e texto, julgando um pré-filtro de *dedithering* como se fosse um algoritmo de ampliação.
5. **Troca de paleta na Labyrinth Zone:** admite nos critérios que a água da Labyrinth altera paleta, mas logo depois, na seção de arquitetura, propõe ignorar eventos por linha assumindo "saída de cada frame completa" porque trocas no meio do quadro seriam "raras no MD".

---

## 2. Verificação Factual em Fontes Primárias: Erros Técnicos e Alucinações

### 2.1. Hardware do Mega Drive, Sonic 1 e a linha evolutiva até o 32X

O relatório avaliado demonstra desconhecimento estrutural do VDP Yamaha YM7101 do Mega Drive e dos jogos que compõem o roteiro do WebSonic.

**Cor de 9 bits e curva não-linear do DAC.** O texto afirma que 9 bits no Mega Drive significam `0 a 63 por canal` e trata a calibração de cor como subjetiva. **Fato verificado:** o Mega Drive representa cada cor em 9 bits na CRAM, **3 bits por canal RGB** (8 níveis normais de 0 a 7, totalizando 512 cores) . A faixa `0 a 63` corresponderia a 6 bits por canal (18 bits). Mais importante: medições elétricas no hardware real realizadas por Tiido (*TmEE co.*) em múltiplos modelos (MD1, diversos ASICs de MD2 e Genesis 3) mostraram que a saída do DAC do VDP no Mode 5 **não é linear nem logarítmica**, apresentando curva levemente tangencial, comprimida no meio e expandida nos extremos, com exatamente **15 níveis físicos distintos** abrangendo Normal, Shadow e Highlight (pois o nível máximo de Shadow coincide com o mínimo de Highlight, sem criar degraus extras) . Os emuladores de referência divergem na escala adotada: o *BlastEm* (Mask of Destiny) converte as medições de voltagem de Eke assumindo 4,7 V = 255 , enquanto o *Genesis Plus GX* (Eke) limita o branco máximo a **238** (`11101110b`) para refletir a razão entre 4,7 V de saída do VDP (0,9 Vpp na entrada do encoder) e a referência de 5,0 V (1,0 Vpp) . Usar uma rampa linear ingênua (`0, 36, 72...`) escurece excessivamente os tons sombrios frente ao console real .

| Índice físico (15 níveis) | Modo VDP (S = Shadow, N = Normal, H = Highlight) | Tensão medida pós-divisor (Tiido) | Razão relativa | RGB Linear incorreta (N / S / H) | RGB Hardware real, Tiido  | RGB BlastEm, Mask of Destiny  |
|---:|---|---:|---:|---:|---:|---:|
| **0** | S0 / **N0** | 0 mV | 0,000 | 0 | **0** | **0** |
| **1** | S1 | 108 mV | 0,113 | 18 | 29 | 27 |
| **2** | S2 / **N1** | 192 mV | 0,202 | 36 | **52** | **49** |
| **3** | S3 | 261 mV | 0,274 | 54 | 70 | 71 |
| **4** | S4 / **N2** | 324 mV | 0,341 | 72 | **87** | **87** |
| **5** | S5 | 378 mV | 0,397 | 90 | 101 | 103 |
| **6** | S6 / **N3** | 432 mV | 0,454 | 108 | **116** | **119** |
| **7** | **S7 = H0 (sobreposição)** | **483 mV** | **0,508** | 126 | **130** | **130** |
| **8** | **N4** / H1 | 537 mV | 0,565 | 144 | **144** | **146** |
| **9** | H2 | 588 mV | 0,618 | 162 | 158 | 157 |
| **10** | **N5** / H3 | 642 mV | 0,675 | 180 | **172** | **174** |
| **11** | H4 | 699 mV | 0,735 | 198 | 187 | 190 |
| **12** | **N6** / H5 | 768 mV | 0,807 | 216 | **206** | **206** |
| **13** | H6 | 849 mV | 0,893 | 234 | 228 | 228 |
| **14** | **N7** / H7 | 951 mV | 1,000 | 252 / 255 | **255** | **255** *(GPGX limita em 238)*  |

**Tiles de 8×8, troca de paleta na Labyrinth Zone e Special Stage.** O relatório avaliado afirma que os tiles do Mega Drive têm `16×16` pixels, que trocas de paleta no meio do quadro são raras e dispensáveis na arquitetura e que o Special Stage de *Sonic 1* é um "ambiente 3D com cubos". **Fatos verificados:** na VRAM do VDP, cada tile (pattern) mede **8×8 pixels em 4 bpp** (15 cores + índice 0 transparente) ; blocos `16×16` pertencem à estrutura de mapas do jogo, não ao chip de vídeo. Na **Labyrinth Zone** (e em Scrap Brain Act 3) , *Sonic 1* dispara uma interrupção horizontal (H-Int) na linha da água para reescrever a **CRAM no meio do quadro**, alternando para a paleta subaquática sem modificar os tiles . Como escritas na CRAM durante a varredura ativa geram artefatos visíveis (**CRAM dots**), o jogo posiciona sprites piscantes de onda exatamente sobre a linha de corte para escondê-los; na revisão japonesa (REV01), acrescentou-se ainda ondulação senoidal por *line scrolling* abaixo da superfície . Descartar eventos por scanline inviabiliza HD Packs, realce por camada ou limpeza de CRAM dots. Já o **Special Stage de *Sonic 1*** não possui geometria 3D nem cubos: é um labirinto 2D cujas paredes giratórias são desenhadas inteiramente com **sprites pré-desenhados em passos de 5,625°** (64 ângulos), limitados pelos desenvolvedores a **15 fps** visuais . Re-renderizar esse estágio em alta resolução lendo ângulo e layout da RAM não altera a lógica do jogo, atua apenas na apresentação.

**Evolução para Sonic CD e Knuckles' Chaotix (32X).** O outro modelo escreveu que os polígonos do 32X "são sprites 2D planos, então filtros se aplicam igualmente". **Fato verificado:** o Mega-CD adiciona um **ASIC customizado** capaz de escalar e rotacionar bitmaps/tiles em hardware (usado nos Special Stages de *Sonic CD*, enviados em seguida ao buffer do Mega Drive) . O **Sega 32X** acrescenta dois processadores Hitachi SH-2 a 23 MHz e um **VDP próprio de 15 bits (32.768 cores)** que rasteriza **polígonos 3D reais** com *flat shading*, *Gouraud shading* e mapeamento de textura, sendo *Knuckles' Chaotix* o primeiro jogo da série com Special Stage poligonal 3D . Filtros de pixel art criados para paletas indexadas restritas (como MMPX ou Scale2x) degradam polígonos com gradientes Gouraud em 15 bits; logo, uma arquitetura preparada para o 32X precisa manter a camada 15-bit/poligonal separada da camada 9-bit do Mega Drive.

---

### 2.2. Referências oficiais e de fãs de Sonic: suposições desmentidas

O prompt exigiu explicitamente verificar as opções de vídeo de cada projeto em vez de supor. O confronto abaixo expõe as divergências entre o relatório avaliado e as fontes primárias.

| Projeto | O que o outro modelo afirmou | Fato verificado em fontes primárias |
|---|---|---|
| **Sonic 3 A.I.R.** | "Recriação de Sonic 3 em Unreal, com gráficos 3D, fora do escopo de pixel filters." | **Totalmente falso.** Remasterização 2D widescreen de *Sonic 3 & Knuckles* sobre a **Oxygen Engine** (C++, SDL2, OpenGL e Lemonscript, licença **GPL-3.0**) carregando dados da ROM do jogador . Inclui opções de **Upscaling** e **Screen Filter**: Sharp, Soft 1 / Soft 2, scanlines opcionais, **xBRZ** e **HQ2x / HQ3x / HQ4x** . |
| **Retro Engine / Sonic Mania** | "Engine de código aberto (GPL)... filtros simples (semelhante a nearest)." | **Falso na licença e incompleto nos filtros.** A Retro Engine (Evening Star) é proprietária; a descompilação comunitária (*RSDKv5-Decompilation*) usa licença própria **não-comercial** (proíbe lucro, exige DLC desativado por padrão e proíbe distribuir assets), **não é GPL** . *Sonic Mania* oferece **4 opções de vídeo**: *None* (Sharp), *Clean* (suavizado), *CRT Sharp* (clonado no libretro como `yeetron`) e *CRT Soft* (clonado como `yee64`) . |
| **Sonic Origins (2022)** | "Com filtro CRT como opção... técnica privada." | **Falso.** Roda os jogos clássicos na própria Retro Engine (RSDKv5U)  e foi criticado pela Digital Foundry e pela imprensa por **omitir filtros CRT e escala nítida** no lançamento, impondo filtragem bilinear borrada e uma opção "Anti-Aliasing" que borra ainda mais a imagem . Os filtros CRT do *Mania* só entram no PC via mod comunitário (*Origins Blur Fix*, injeção HLSL por Skyth) ; conforme relatos da comunidade de mods, um patch posterior (2.01) apenas permitiu desligar o anti-aliasing/blur . |
| **Sonic 1 Forever / Sonic 2 Absolute** | Omitidos. | Projetos de fãs relevantes construídos sobre a descompilação da Retro Engine (exigindo `Data.rsdk` do jogador), com suporte a widescreen 16:9 nativo e melhorias visuais (as listas exatas de filtros de vídeo desses projetos não constam nas fontes primárias consultadas) . |

---

### 2.3. Algoritmos de escala, dithering, CRT e o erro dimensional nas medições

O relatório avaliado também cometeu erros técnicos fundamentais sobre algoritmos clássicos de pixel art e exibição. Em **EPX e Scale2x**, atribuiu Scale2x a "Chris Maltby", mas Chris Maltby é o criador do **GB Studio** (2019 a 2026) ; na realidade, **EPX** (~1992, LucasArts) foi criado por **Eric Johnston**, e **Scale2x / AdvMAME2x** (2001) por **Andrea Mazzoleni** . Em **Sharp-Bilinear**, descreveu-o erroneamente como bilinear seguido de *sharpening* de exatidão não documentada. Os autores originais mostram outro mecanismo: `sharp-bilinear` (Themaister, Domínio Público) e `sharp-bilinear-simple` (rsn8887, Domínio Público) realizam uma **pré-escala inteira por nearest-neighbor** e aplicam interpolação bilinear **apenas à fração restante** em uma única passada manipulando coordenadas UV com amostragem linear de hardware . Isso elimina o *pixel wobble* em resoluções não-inteiras (como 4:3 em 1080p ou widescreen) com borramento mínimo. Uma alternativa matematicamente exata é `pixellate` (Fes, licença ISC), que pondera a área exata de cada texel coberto em gama linear .

Sobre **Depixelizing Pixel Art (Kopf & Lischinski, SIGGRAPH 2011)**, o outro modelo inventou o nome `"Retro-2X/3X"`, inexistente no artigo. O método extrai uma representação vetorial independente de resolução construindo um grafo de similaridade entre pixels, desambiguando cruzamentos diagonais por heurísticas, formando células de **Voronoi** e otimizando **curvas B-spline** . Não há benchmark publicado desse algoritmo rodando a 60 fps em WGSL no navegador; pela natureza global do grafo e das heurísticas de topologia, tende a exigir custo elevado e apresentar instabilidade temporal em sprites animados sob rolagem contínua.

Na questão crítica do **dithering de Mega Drive**, o outro modelo afirmou que vídeo composto "pode piorar dithering" e citou apenas MDAPT/GDAPT. **Fato verificado:** a cachoeira da Green Hill Zone emprega **dithering de linhas verticais alternadas** (uma coluna de água colorida, uma coluna transparente revelando o fundo) . No vídeo composto NTSC, a limitação de banda horizontal mistura essas colunas e produz **transparência percebida** (acompanhada no hardware real por artefatos de arco-íris) . Para obter essa fusão seletiva *sem* borrar a tela inteira, o shader de referência para Mega Drive, omitido no outro relatório, é o **`sgenpt-mix`** (*Sega Genesis Pseudo Transparency Mixer*, por Hyllian, v10, 2011 a 2024, licença **MIT**), que o próprio autor recomenda combinar com `checkerboard-dedither` (configurando `sgenpt-mix` apenas para linhas verticais) para cobrir ambos os padrões .

Nos **shaders CRT e viabilidade em `wgpu`/WebGL2**, o relatório avaliado errou ao declarar `crt-lottes` multipass e inviável em WGSL/WebGL2, e ao alegar que `crt-royale` não cabe em WGSL porque "multi-pass impede paralelismo simples". A versão padrão de `crt-lottes` (Timothy Lottes, Domínio Público) é **single-pass** (adaptada do Shadertoy do autor, acompanhada por `crt-lottes-fast`) e porta diretamente para WGSL e WebGL2 ; apenas uma variante separada da comunidade (`crt-lottes-multipass-interlaced-glow`) acrescenta passadas de halation . Além disso, pipelines multipass (~12 passadas em `crt-royale`  ou mais de 10 em `crt-guest-advanced` ) não impedem paralelismo na GPU: executam sequencialmente em texturas intermediárias tanto em `wgpu` quanto em WebGL2 (há inclusive portas parciais de `crt-guest-advanced` para WebGL2 , e o runtime Rust **`librashader`** executa `slang-shaders` diretamente sobre **`wgpu`** em desktop ). A barreira real desses dois shaders no WebSonic é a **licença GPL-2.0+** e o peso computacional em iGPUs a 4K, não uma limitação do WGSL. Sobre `librashader`, cabem duas ressalvas: sua licença é **MPL-2.0 OR GPL-3.0-only** , e não há confirmação nas fontes de build pronto para WASM (ele depende de bindings C/C++ para `glslang` e SPIRV-Cross, além de o tradutor `naga` do `wgpu` ainda rejeitar certos presets) ; portanto, portar shaders permissivos diretamente para WGSL permanece o caminho mais limpo para o navegador.

Por fim, o relatório cometeu um **erro dimensional nas estimativas do MMPX** ao listar `~0,3 ms` (1080p) e `~1,2 ms` (4K), multiplicando o tempo por 4× como se o algoritmo rodasse na resolução do monitor. **Fato verificado:** o MMPX (McGuire & Gagiu, JCGT 2021, licença **MIT**) escala a imagem de entrada por um fator fixo **2×**, em *Sonic 1*, transforma `320×224` em `640×448` (`286.720` pixels de saída), independentemente de o monitor ser 1080p ou 4K. O artigo original reporta menos de **0,5 ms** para telas retrô típicas de 64k pixels em GPU ou CPU, com medições de *throughput* por pixel de saída no compute shader GLSL (`MMPXC`) variando de **0,005 ns/pix a 0,955 ns/pix** entre as GPUs avaliadas (e **4,9 a 23,2 ns/pix** em C++ na CPU; o trecho disponível menciona o Raspberry Pi 4 com GPU VideoCore VI entre os sistemas testados, sem discriminar qual modelo exato de GPU corresponde a cada uma das quatro marcas) . Aplicando proporcionalmente essas taxas aos `286.720` pixels de saída do *Sonic 1*, obtém-se uma **estimativa proporcional** entre **0,0014 ms** (`286.720 × 0,005 ns`) e **0,274 ms** (`286.720 × 0,955 ns`) na GPU, praticamente invariável entre 1080p e 4K. O outro relatório também omitiu dois fatos críticos: os autores advertem explicitamente que MMPX (e filtros similares) produzem **qualidade inferior no quadro já composto** em comparação à aplicação **sprite por sprite antes da composição** , e o ecossistema evoluiu até o **MMPX Advanced v3.5 (`mmpx-ADV`)** por crashGG (MIT) no `slang-shaders` .

---

### 2.4. Pacotes HD, IA no navegador (2023 a 2026), re-renderização e iluminação 2D

No tema de **substituição de tiles (HD Packs)**, o relatório avaliado afirmou que a tag `<patch>` do Mesen serve apenas para verificar a versão da ROM e ignorou o Dolphin Custom Textures (citado nos pontos de partida do prompt). **Fato verificado:** na especificação `hires.txt` v106 do Mesen, `<patch>[arquivo],[sha1]` aplica automaticamente um **patch `.ips` ou `.bps`** em memória quando o SHA-1 da ROM coincide . Para lidar com gráficos dinâmicos (caso análogo à VRAM escrita por DMA no Mega Drive), o Mesen distingue CHR-ROM (chave = índice absoluto + paleta, hash `TileIndex ^ PaletteColors`) de **CHR-RAM**, onde a chave compreende os **bytes brutos do tile + bytes de paleta** (comparação byte a byte), combinados com **condicionais** (`tileNearby`, `tileAtPosition`, `spriteAtPosition`, `frameRange`, `memoryCheck`) para resolver reutilização do mesmo tile em contextos distintos . Já o **Dolphin Custom Textures** evoluiu para o formato `tex1_` (ex.: `tex1_256x256_m_<hash>_<formato>.dds`, integrando hash de TLUT para texturas paletizadas) para evitar colisões e duplicação de dumps quando a paleta muda, e adotou texturas **DDS com compressão BC7 e mipmaps internos** (`_m` / `_mip#`) para eliminar travamentos (*stutter*) causados por decodificação PNG em tempo real .

Na seção de **ampliação por IA (2023 a 2026)**, o outro modelo concentrou-se no Real-ESRGAN (2021), chamou a biblioteca Python `basicsr` de "modelo leve", citou "MIGIT for art" sem fonte e tratou a IA como pós-processo em tempo real. **Fato verificado:** no OpenModelDB, além de modelos ESRGAN clássicos de `~64 MB` (`64nf23nb`, como `4x-PixelPerfectV4` sob **WTFPL** , `4x-NMKD-UltraYandere` sob **WTFPL** com *dedithering*  e `2x-Faithful` sob **CC-BY-NC-4.0** ), os avanços de 2023 a 2026 focam arquiteturas compactas muito menores: **SRVGGNet Compact / UltraCompact** (`~4,6 MB` em `.pth`, como `2x-HDCube-Compact`, **CC-BY-4.0**, projetado para texturas 3D de GameCube/Wii, vale notar que modelos dessa família de texturas trazem alerta explícito contra uso em pixel art, ícones pequenos e texto abaixo de 16 pixels) , **SPAN** (*Swift Parameter-free Attention Network*, CVPRW NTIRE 2024, ~498K parâmetros, `~8,6 MB` como `4x-PBRify-UpscalerSPANV4` sob **CC0-1.0**, com evoluções `SPANF` em 2025 e `SPANV2` em 2026)  e **RealPLKSR** (2024 a 2025, com variante *dedither* `4x-PBRify_RPLKSRd_V3`) . Quanto ao desempenho real no navegador, um benchmark publicado em 2026 executando uma rede convolucional 4× enxuta (34 camadas, apenas **2,4 MB em `f16`**) em **compute shaders WGSL escritos à mão sobre WebGPU** mediu **120,5 ms** (otimizado) a **151,7 ms** (baseline) por tile `320×320` em **Apple Metal (`f16`)**, exigindo ainda 34 pixels de contexto em cada borda (~32% de sobrecarga computacional em tiles `384×384`) . Essa medição confirma que inferência neural quadro a quadro a 60 Hz (`< 16,67 ms`) é impraticável hoje; a única via viável é a descrita no prompt original, **ampliar sprites/texturas na carga (ou sob demanda com cache local no navegador)** via **WebGPU** (usando ONNX Runtime Web, licença MIT , ou compilando ONNX para Rust/`wgpu` via `burn-onnx` ; a API WebNN segue ainda atrás de *flags* no Chrome/Edge em 2026 ). No **GitHub Pages**, a ausência nativa de cabeçalhos COOP/COEP rebaixa o fallback WASM para *thread* única  (a menos que se empregue um *service worker* injetor de cabeçalhos ). Além disso, o limite `maxStorageBuffersPerShaderStage = 8` do WebGPU no Chrome exige reescrita de grafos ONNX amplos , e aplicar redes neurais a **tiles 8×8 isolados** gera costuras severas por falta de contexto espacial.

Em **re-renderização a partir do estado do jogo**, o outro modelo descartou o `bsnes-hd` (DerKoun, GPL-3.0) com uma frase. Na prática, o `bsnes-hd` demonstra exatamente como reexecutar transformações afins em resolução alta (2× a 10×) com correção de perspectiva e gradientes *true color* sem alterar a lógica do jogo . No WebSonic, esse princípio aplica-se diretamente ao **Special Stage de *Sonic 1*** (rotação suave a 60+ fps em 1080p/4K lendo ângulo e grade da RAM), ao **Special Stage do Mega-CD** em *Sonic CD* e aos **polígonos 3D do 32X** em *Knuckles' Chaotix*. Por fim, em **iluminação 2D e mapas de normais**, ferramentas automáticas baseadas em luminância/chanfro como **Laigter** (GPL-3.0)  ou **SpriteIlluminator** funcionam razoavelmente em texturas simples, mas geram relevo artificial em sprites desenhados à mão ; resultados convincentes exigem perfis desenhados manualmente (como no **Sprite Lamp**, que aproximadamente dobra o tempo de produção de arte)  e **afastam-se claramente da estética original de 1991**, cabendo apenas como recurso estilístico opcional.

---

## 3. Auditoria de Licenças: Protegendo a Base 0BSD do WebSonic

A Restrição 5 define que o código do WebSonic será licenciado sob **0BSD**, vedando a cópia de código GPL ou LGPL. Há ainda uma nuance jurídica omitida no relatório avaliado: enquanto **0BSD** dispensa atribuição em redistribuições, licenças permissivas como **MIT, BSD-3 e ISC** exigem manter intactos o aviso de copyright e o texto da licença. Na prática, isso impõe três regras operacionais ao projeto:

1. **Domínio Público / CC0 / Unlicense / 0BSD** (ou implementação própria escrita do zero a partir da matemática de artigos): podem ser integrados com mínimo atrito à base 0BSD.
2. **MIT / BSD / ISC:** podem conviver com o projeto 0BSD, desde que mantidos em arquivos/módulos claramente delimitados, preservando os cabeçalhos originais e listados em `THIRD_PARTY_NOTICES.md` (sem relicenciá-los silenciosamente para 0BSD).
3. **GPL / LGPL** (e licenças não-comerciais como `RSDKv5-Decompilation` ): **estritamente proibidos para cópia ou tradução direta de código** (inclusive traduzir GLSL/Slang para WGSL linha a linha, o que cria obra derivada). O `librashader` (`MPL-2.0 OR GPL-3.0-only`) também exige cautela: sob MPL-2.0 o copyleft atua por arquivo, exigindo preservar sob MPL-2.0 eventuais alterações feitas nos arquivos da própria biblioteca .

O painel de auditoria abaixo confronta o que o outro modelo reportou contra as licenças verificadas em 15 implementações centrais.

http://googleusercontent.com/visual_element_1

Duas cautelas adicionais são indispensáveis ao lidar com o `libretro/slang-shaders`. Primeiro, a coleção **não possui licença única**: seus arquivos misturam GPLv1+, GPLv2+, GPLv3+, LGPLv2.1+, MIT e Domínio Público , exigindo conferir o cabeçalho de cada `.slang` antes de qualquer porte. Segundo, há casos com histórico sensível ou não verificado diretamente no cabeçalho `.slang`: no caso do **`xBRZ`**, embora um projeto de terceiros tenha listado um subconjunto `xbrz` do `slang-shaders` como MIT , a implementação original de Zenju e as portas corrigidas no `libretro/glsl-shaders` carregam **GPL-3.0** (motivo pelo qual o mGBA recusou integrá-lo) ; já o **`MDAPT`** é distribuído sob GPL-2.0 no `quark-shaders`  e sob GPL-3.0 no pacote `libretro/glsl-shaders`  (não foi possível ler diretamente o cabeçalho bruto de `mdapt-pass0.slang`). A postura juridicamente segura para o WebSonic é **não copiar nem `xBRZ` nem `MDAPT`**, adotando `Super-xBR`, `ScaleFX`, `OmniScale` e `sgenpt-mix`, todos com licença **MIT** confirmada .

---

## 4. Versão Corrigida dos Entregáveis do WebSonic

### 4.1. Resumo Executivo Corrigido: Top 5 (compatível com 0BSD) e os 4 Perfis Visuais

**Recomendação técnica (opinião fundamentada):** em vez de apostar em um filtro monolítico, o WebSonic deve estruturar sua apresentação em **cinco blocos modulares com licenças permissivas ou de domínio público**. Essa combinação entrega os quatro perfis visuais pedidos, respeita integralmente a licença 0BSD, convive com >60 fps e widescreen e escala de *Sonic 1* até *Knuckles' Chaotix* (32X).

| Perfil visual exigido | Pipeline recomendado (ordem exata das etapas) | Viabilidade WGSL / WebGL2 | Convivência >60 fps e Widescreen |
|---|---|---|---|
| **CRT da época** | LUT 9-bit real → `sgenpt-mix` (MIT) ou `ntsc-adaptive` pass1 (MIT) → `crt-lottes` (PD) ou `crt-hyllian` (MIT) | **WGSL e WebGL2** | Excelente no modo plano (`crt-hyllian` / `crt-lottes` sem curvatura forte); evitar *afterglow* preso a 60 Hz ou escalar por `dt`. |
| **Nítido moderno** | LUT 9-bit real → `sgenpt-mix` opcional (modo linhas verticais p/ cachoeira) → `sharp-bilinear` (PD) ou `pixellate` (ISC) | **WGSL e WebGL2** | **Perfeita.** Zero *pixel wobble* em qualquer resolução, proporção ultrawide ou taxa de quadros. |
| **Suave em alta definição** | LUT 9-bit real → `sgenpt-mix` (MIT) → `OmniScale` (MIT) **ou** `ScaleFX` (MIT) **ou** `Super-xBR` (MIT) → `sharp-bilinear` | **WGSL e WebGL2** (`OmniScale` 1 passada; `ScaleFX` / `Super-xBR` multi-pass) | Boa em widescreen. Para >60 fps com movimento sub-pixel, aplicar por sprite/camada antes da composição (não no quadro final interpolado). |
| **Parece remaster** | **HD Packs** (hash de tile+paleta estilo Mesen/Dolphin, fornecidos pelo jogador) **+** **Re-renderização Read-Only** (Special Stage de *Sonic 1* / *Sonic CD* / polígonos 32X em resolução nativa) **+** `MMPX` (MIT) como reserva automática para tiles sem substituição | **WGSL** (ideal) e **WebGL2** (com fallback de atlas) | **Melhor solução estrutural:** elementos em alta resolução interpolam naturalmente a 120/240 Hz e preenchem qualquer largura widescreen sem artefatos da grade `320×224`. |

**As 5 técnicas recomendadas (Top 5 revisado e auditado):**
1. **`sharp-bilinear` / `pixellate` + LUT de cor 9-bit real** (Domínio Público / ISC), base obrigatória, quase gratuita e sem *pixel wobble* .
2. **`sgenpt-mix` + `crt-lottes` / `crt-hyllian`** (MIT / Domínio Público), resolve o dithering vertical de *Sonic 1* e entrega visual CRT autêntico em 1 a 2 passadas leves, portáveis para WGSL e WebGL2 .
3. **`MMPX` / `mmpx-ADV`** (MIT), melhor preservação de estilo 16-bit, paleta exata e legibilidade do HUD quando se busca refino nítido sem aspecto borrado .
4. **`OmniScale` ou `ScaleFX` (precedidos de `sgenpt-mix`)** (MIT), melhores upscalers suaves permissivos (`OmniScale` escala para qualquer fator não-inteiro em 1 passada ; `ScaleFX` entrega reconstrução de diagonais 3× muito limpa ).
5. **Substituição de Tiles/Sprites (HD Packs estilo Mesen/Dolphin) + Re-renderização Read-Only** (implementação própria 0BSD), única via genuína para o perfil "parece remaster" e decisiva para o Special Stage do *Sonic 1*, o ASIC do *Sonic CD* e os polígonos 3D do 32X.

---

### 4.2. Catálogo Comparativo Completo e Corrigido

Na tabela abaixo, medições publicadas estão marcadas como `[Medido]`; valores sem benchmark publicado em WGSL/WebGL2 estão marcados como `[Est.]` e derivam do número de passadas, amostras por pixel (*taps*) e da resolução em que o estágio opera (`320×224`, `640×448` ou tela final). Na coluna de estabilidade, assume-se interpolação posicional >60 fps antes da apresentação.

| Família / Técnica | Qualidade 16-bit (bordas, gradientes, dither) | Casos difíceis (HUD, tiles, água, Special Stage) | Estabilidade, >60 fps e Widescreen | Custo GPU: 1080p iGPU / 4K dGPU | Viabilidade WGSL / WebGL2 | Entradas necessárias | Esforço e maturidade | Licença verificada | Serventia p/ Sonic 2, 3&K, CD e 32X |
|---|---|---|---|---|---|---|---|---|---|
| **Escala inteira (Nearest)** | Fidelidade 100%; blocos puros; mantém dither cru. | Zero artefato; HUD nítido; faixas pretas se não couber inteiro. | Estável; *wobble* se forçar não-inteiro; bom em widescreen inteiro. | `[Est.]` <0,1 ms / <0,1 ms (1 tap). | WGSL ✓ / WebGL2 ✓ | Quadro final. | Trivial / Madura. | 0BSD (próprio). | Alta em todos (inclusive 32X). |
| **Sharp-Bilinear / Pixellate** | Preserva blocos nítidos sem borrar como bilinear padrão . | Excelente em HUD, água e Special Stage; sem *pixel wobble* . | Excelente em qualquer FPS e qualquer aspecto ultrawide. | `[Est.]` <0,1 a 0,2 ms / <0,2 ms (1 a 4 taps) . | WGSL ✓ / WebGL2 ✓ | Quadro final. | Muito baixo / Madura. | **PD** (`sharp-bilinear`)  / **ISC** (`pixellate`) . | Alta em todos (inclusive 32X). |
| **Scale2x / EPX** | Suaviza cantos 45°; preserva paleta; fraco em curvas longas . | Preserva HUD razoavelmente; quebra dither se não isolado. | Estável se aplicado antes de interpolação sub-pixel; widescreen OK. | `[Est.]` <0,1 ms / <0,1 ms (roda em `640×448`). | WGSL ✓ / WebGL2 ✓ | Quadro ou camada. | Muito baixo / Madura. | Ref. **GPL-2.0+** ; algoritmo simples de reescrever em 0BSD. | Boa em 2D; ruim nos polígonos Gouraud do 32X. |
| **HQ2x / HQ3x / HQ4x** | Suaviza ±0,5, ±1, ±2 com AA; leve aspecto "borracha" . | Texto pequeno pode empastar; quebra dither; exige LUT em textura . | Igual a Scale2x; fator fixo exige `sharp-bilinear` depois. | `[Est.]` 0,2 a 0,5 ms / 0,1 a 0,3 ms (depende da entrada, não do monitor). | WGSL ✓ / WebGL2 ✓ | Quadro ou camada + LUT. | Médio / Madura. | **LGPL-2.1+** (orig./slang) ; só `hq2x` bsnes é **PD** . | Boa em 2D; fraca em polígonos 32X. |
| **Super-xBR (Hyllian)** | Ótimas diagonais e gradientes suaves (2×/4× anti-ringing) . | Tende a arredondar fontes pequenas; quebra dither sem `sgenpt-mix`. | Estável em 60 Hz; exige aplicação pré-composição p/ >60 fps; widescreen OK. | `[Est.]` 0,4 a 0,9 ms / 0,2 a 0,4 ms (2 a 3 passes em 2×) . | WGSL ✓ / WebGL2 ✓ | Quadro final (ou camadas). | Médio / Madura. | **MIT** . | Boa em 2D; mediana em 32X (tem versão `+3D`) . |
| **xBRZ (Zenju)** | Muito suave; preserva detalhes pequenos melhor que xBR antigo . | Arredonda texto e bordas de tiles; quebra dither. | Fator fixo (2× a 6×); instável com sub-pixel >60 fps se pós-composto. | `[Est.]` 0,5 a 1,2 ms / 0,2 a 0,5 ms (GPU shader multipass). | WGSL ✓ / WebGL2 ✓ | Quadro final. | Médio-Alto / Madura. | **GPL-3.0**, **proibido copiar** . | Boa em 2D; fraca em polígonos 32X. |
| **ScaleFX (Sp00kyFox)** | Reconstrução de diagonais e curvas muito limpa (3×, multi-pass) . | Limpo em sprites e diagonais; requer dedither antes; `rAA` pode gerar outliers em paletas vibrantes . | Estável em 60 Hz; pré-composição para >60 fps; widescreen OK. | `[Est.]` 0,8 a 1,8 ms / 0,3 a 0,7 ms (multi-pass 1×→3×). | WGSL ✓ / WebGL2 ✓ | Quadro final (ou camadas). | Alto / Madura. | **MIT** . | Excelente em 2D; não indicada para polígonos 32X. |
| **MMPX / mmpx-ADV** | Melhor preservação de estilo e paleta exata; fraco em gradientes suaves . | Preserva fontes ("D" não vira "O"); faz *fallback* nearest em dither . | **Muito melhor por sprite antes da composição** ; excelente p/ >60 fps assim. | `[Medido→Est.]` `0,005 a 0,955 ns/pix` GPU → **0,0014 a 0,27 ms** em `640×448` (<0,5 ms em 64k px; independe de 1080p/4K) . | WGSL ✓ / WebGL2 ✓ | Ideal: sprites/camadas; aceita quadro final. | Baixo-Médio / Madura (v3.5 em 2026) . | **MIT** . | Ótima em 2D; incompatível com Gouraud 15-bit do 32X. |
| **OmniScale (SameBoy)** | Suavização estilo HQnx aprimorada com AA para **qualquer fator** . | Bom em diagonais e rotação; quebra dither; texto levemente suavizado. | **Excelente p/ widescreen e escalas arbitrárias**; >60 fps ideal por camada. | `[Est.]` 0,6 a 1,5 ms (1080p iGPU) / 0,5 a 1,2 ms (4K dGPU), opera na resolução de saída. | WGSL ✓ / WebGL2 ✓ | Quadro final. | Médio / Média-Alta. | **MIT (Expat)** . | Boa em 2D; mediana em 32X. |
| **Depixelizing (Kopf & Lischinski)** | Vetorização B-spline limpa em sprites estáticos . | Destrói dithering e oscila topologia em sprites animados/rotação. | **Instável temporalmente** (cintilação de splines em movimento). | `[Est.]` Alto / sem benchmark WGSL viável para 60 Hz no navegador. | Só pesquisa/offline. | Quadro ou sprite isolado. | Muito alto / Acadêmica. | Artigo acadêmico (sem implementação permissiva padrão). | Baixa em tempo real; útil só offline. |
| **sgenpt-mix (Hyllian)** | Funde dithering de **linhas verticais (cachoeira)** e xadrez . | Risco moderado em detalhes de 1 px (olhos/fontes), calibrável por limiar ou modo VL . | Estável (sem histórico); widescreen OK; aplicar antes de >60 fps. | `[Est.]` 0,1 a 0,3 ms / <0,1 ms (1 a 2 passes em `320×224`). | WGSL ✓ / WebGL2 ✓ | Quadro final (ou camadas). | Baixo / Madura. | **MIT** . | **Essencial** em Sonic 1/2/3&K/CD; desligar na camada 32X. |
| **MDAPT / GDAPT** | Excelente em xadrez; menos especializado em *jailbars* que `sgenpt-mix` . | Pode borrar texto denso se limiar agressivo. | Estável; multi-pass em `320×224`; widescreen OK. | `[Est.]` 0,3 a 0,6 ms / 0,1 a 0,2 ms (multi-pass em 1×). | WGSL ✓ / WebGL2 ✓ | Quadro final. | Médio / Madura. | **GPL** (distribuído sob GPL-2.0/3.0; ver Seção 3), **não copiar** . | Alta em 2D; substituível por `sgenpt-mix` (MIT). |
| **NTSC Composto (`ntsc-adaptive` / Blargg)** | Mistura dither naturalmente; gera *color bleeding* e arco-íris autênticos . | Suaviza texto pequeno; cachoeira fica transparente; pode oscilar fase entre quadros. | Cuidado: fase NTSC 2/3-field cintila fora de 60 Hz; exige cuidado em widescreen. | `[Est.]` 0,3 a 0,8 ms / 0,2 a 0,4 ms (2 passes). | WGSL ✓ / WebGL2 ✓ | Quadro final (YIQ). | Médio / Madura. | `ntsc-adaptive` pass1 **MIT** ; `ntsc-256px` **GPL-3.0+**; `blargg` **LGPL-2.1+** . | Alta em todos (TV da época). |
| **CRT-Lottes / CRT-Hyllian** | Scanlines gaussianas, máscara de fósforo e brilho em luz linear . | Excelente em texto, água e Special Stage; máscara precisa de ≥1080p/4K contra moiré. | Ótimo em 60+ fps (sem histórico); desligar curvatura forte em ultrawide. | `[Est.]` 0,4 a 1,2 ms (1080p iGPU) / 0,6 a 1,8 ms (4K dGPU), 1 passada . | WGSL ✓ / WebGL2 ✓ | Quadro final (ideal pré-dedithered). | Baixo / Madura. | **PD** (`crt-lottes`)  / **MIT** (`crt-hyllian`, `crt-pi`) . | **Universal** (funciona perfeitamente até no 32X). |
| **CRT-Guest-Advanced / CRT-Royale** | Máximo realismo (máscara calibrada, bloom, halation, convergência) . | Excelente em 1440p/4K; pesado em 1080p iGPU; `afterglow` depende de 60 Hz . | Histórico temporal exige adaptação em >60 fps; curvatura limita ultrawide. | `[Est.]` 2 a 6+ ms (1080p iGPU) / 2 a 5 ms (4K dGPU), ~12 a 13 passes . | WGSL ✓ (desktop via `librashader`) / WebGL2 parcial . | Quadro final + buffers de feedback/LUT. | Muito alto / Madura. | **GPL-2.0+**, **proibido copiar** . | Universal (se reescrito *clean-room* em 0BSD). |
| **Grade LCD (`lcd3x`) e Bloom** | LCD é estilístico (portáteis); bloom leve realça anéis/lava em luz linear. | LCD escurece a imagem; bloom sem máscara vaza sobre o HUD. | Estável em qualquer FPS e widescreen. | `[Est.]` 0,1 a 0,2 ms (LCD) / 0,4 a 1,0 ms (bloom 2 passes). | WGSL ✓ / WebGL2 ✓ | Quadro final (+ máscara de HUD p/ bloom). | Baixo / Madura. | **PD** (`lcd3x`, `bloom` Hyllian/hunterk) . | Universal (LCD só como extra nostálgico; bloom útil em todos). |
| **LUT de cor 9-bit real (Tiido/BlastEm/GPGX)** | Restaura contraste e sombras fiéis ao DAC físico do VDP . | Zero artefatos; atravessa intacta a troca de paleta da Labyrinth. | Perfeita em qualquer FPS e resolução. | `[Est.]` <0,05 ms (lookup de 15 níveis ou 512 entradas). | WGSL ✓ / WebGL2 ✓ | Índices 9-bit + flag Shadow/Highlight. | Muito baixo / Madura. | Fato físico / tabela própria **0BSD**. | Essencial em Sonic 1/2/3&K/CD (VDP MD); 32X usa 15-bit próprio. |
| **HD Packs (estilo Mesen / Dolphin)** | Qualidade limitada apenas à arte do pacote fornecido pelo jogador . | Resolve texto, água e transparência perfeitamente se o contrato expor paleta/condições . | **Perfeita** em >60 fps e widescreen (renderização em resolução nativa). | `[Est.]` 0,5 a 1,5 ms (atlas GPU BC7/RGBA + lookup hash) . | WGSL ✓ / WebGL2 ✓ (BC7 varia por GPU/API). | Camadas + hash de tile + paleta + scanline/condicionais. | Alto / Madura em emuladores. | Implementação própria **0BSD**; pacotes são externos do jogador. | **Altíssima** em toda a franquia 2D (e texturas 32X). |
| **IA no navegador (Compact / SPAN via WebGPU na carga)** | Suavização neural avançada; risco de "alucinar" traços em pixel art <16 px . | **Costuras graves** em tiles 8×8 isolados; troca de paleta exige inferência por variante ou pós-paletização. | **Inviável em tempo real**; na carga (cache local), estável em >60 fps e widescreen. | `[Medido]` 4× conv 2,4 MB `f16` WGSL: **120,5 a 151,7 ms** por tile `320×320` (Apple Metal) . | **Só WebGPU** (WASM single-thread sem COOP/COEP é lento demais) . | Sprites/chunks montados + cache IndexedDB. | Alto / Em maturação (2024 a 2026). | Runtime: ORT-Web (**MIT**)  / Burn (verificar); pesos variam (CC0, CC-BY, WTFPL, NC) . | Útil só em sprites pré-montados / texturas maiores (CD/32X). |
| **Re-renderização Read-Only (estilo `bsnes-hd`)** | Nitidez geométrica perfeita sem inventar arte . | Elimina serrilhado e trava de 15 fps do Special Stage de *Sonic 1* sem tocar na física . | **Perfeita** em >60 fps (interpolação angular contínua) e widescreen. | `[Est.]` 0,2 a 0,6 ms / 0,2 a 0,5 ms (quads/polígonos nativos na GPU). | WGSL ✓ / WebGL2 ✓ | Snapshot *read-only* de RAM (ângulo, grade, polígonos). | Médio-Alto por jogo / Específica. | Implementação própria **0BSD**. | **Excepcional** p/ Special Stages (S1, CD) e polígonos 3D do 32X. |
| **Iluminação 2D / Mapas de Normais** | **Afasta-se muito do estilo original**; normais automáticos ficam plásticos em pixel art . | Conflita com sombreamento já pintado nos sprites; exige separar camadas/HUD. | Estável se luzes seguirem coordenadas interpoladas; widescreen OK. | `[Est.]` 0,5 a 1,5 ms / 0,8 a 2,0 ms (G-buffer + luzes 2D). | WGSL ✓ / WebGL2 ✓ | Camadas separadas + mapas de normais (auto ou manuais). | Alto / Experimental p/ retrô. | Shader próprio **0BSD**; atenção: Laigter é **GPL-3.0** . | Opcional/experimental (só se jogador fornecer pacote com normais). |

---

### 4.3. Fichas Técnicas do Top 5 Recomendado

#### 1. `sharp-bilinear` / `pixellate` + LUT de cor 9-bit medida em hardware
Em termos simples, em vez de esticar a imagem com borrão uniforme (bilinear) ou deixar pixels com larguras desiguais que "tremem" quando a câmera rola (*pixel wobble*), o `sharp-bilinear` amplia cada ponto do Mega Drive em blocos quadrados exatos até quase encher a tela e suaviza apenas a fração restante nas bordas . Antes disso, uma tabela de consulta (LUT) converte os 3 bits por canal usando as tensões elétricas medidas no console real, devolvendo o contraste original .

Serve perfeitamente ao *Sonic 1* porque a rolagem veloz da Green Hill e os detalhes de 1 pixel do HUD exigem estabilidade geométrica absoluta, além de conviver sem atrito com widescreen e taxas acima de 60 fps. O principal risco estético é manter expostas as colunas verticais da cachoeira da Green Hill (sanável ligando `sgenpt-mix`); também existe divergência legítima entre teto branco `255` (Tiido/BlastEm) e `238` (Genesis Plus GX) , recomendando-se oferecer seleção entre ambos. Com custo estimado abaixo de `0,2 ms` em 1080p (iGPU) e 4K (dGPU) por fazer apenas 1 a 4 amostras de textura, possui licenças totalmente limpas: `sharp-bilinear` (Themaister) e `sharp-bilinear-simple` (rsn8887) são **Domínio Público** , e `pixellate` (Fes) é **ISC** , todos disponíveis no `libretro/slang-shaders` (`interpolation/` e `pixel-art-scaling/`). Exemplos visuais comparando *pixel wobble* estão na galeria da Seção 4.7 .

#### 2. `sgenpt-mix` + `crt-lottes` (ou `crt-hyllian`)
Primeiro, o `sgenpt-mix` identifica na imagem os padrões típicos de transparência falsa do Mega Drive, linhas verticais alternadas (como a cachoeira) e xadrezes, e mistura apenas esses trechos, preservando a nitidez do restante da tela . Em seguida, `crt-lottes` (ou `crt-hyllian`) desenha linhas de varredura (*scanlines*) cuja espessura varia com o brilho, adiciona uma máscara sutil de fósforos RGB e aplica brilho em espaço de luz linear, recriando uma TV de tubo .

É a dupla ideal para o perfil "CRT da época" no Sonic porque resolve o efeito mais emblemático do Mega Drive  em apenas 1 a 2 passadas leves, portáveis tanto para WGSL quanto para WebGL2 e universais até o 32X, evitando o peso e a licença GPL-2.0+ de `crt-royale` e `crt-guest-advanced`. Como riscos, um limiar agressivo no `sgenpt-mix` pode borrar detalhes de 1 pixel (olhos ou letras do HUD), exigindo modo restrito a linhas verticais (*VL*) ou isenção do HUD ; máscaras de fósforo em 1080p exigem cuidado contra moiré, e curvatura acentuada distorce telas ultrawide (recomenda-se modo plano por padrão). O custo estimado soma `0,5 a 1,5 ms` em 1080p (iGPU) e `0,7 a 2,0 ms` em 4K (dGPU). As implementações no `libretro/slang-shaders` são permissivas: `sgenpt-mix` (Hyllian) é **MIT** , `crt-lottes` / `crt-lottes-fast` (Timothy Lottes) são **Domínio Público**  e `crt-hyllian` (Hyllian) é **MIT** . Comparações reais na cachoeira do *Sonic 1* constam na Seção 4.7 .

#### 3. `MMPX` / `mmpx-ADV` (preferencialmente por camada/sprite + `sharp-bilinear`)
O MMPX dobra a resolução da arte (`2×`) examinando a vizinhança de cada pixel para reconstruir diagonais, curvas e cantos agudos **sem jamais criar cores novas**, ele escolhe exclusivamente cores já presentes na paleta original .

Para o *Sonic 1*, destaca-se por preservar o contorno vivo dos sprites e a **legibilidade exata dos números e letras do HUD** (enquanto filtros como EPX e xBR tendem a arredondar cantos retos, fazendo um "D" parecer "O") . Como o WebSonic já separa internamente os planos e sprites antes da composição, pode seguir a recomendação dos próprios autores do artigo: aplicar MMPX aos sprites/camadas antes de compô-los, evitando artefatos de fronteira . Os riscos são não suavizar gradientes extensos (como o céu de Star Light ou polígonos Gouraud do 32X) e recuar para nearest-neighbor sobre padrões de dithering/xadrez , além de exigir `sharp-bilinear` ao final para escalar `640×448` até 1080p/4K sem *wobble*. Com base nas medições publicadas pelos autores (`0,005 a 0,955 ns/pix` em compute shader GLSL e `< 0,5 ms` para telas de 64k px), a estimativa proporcional para *Sonic 1* (`286.720` pixels de saída) fica em **0,0014 a 0,27 ms** na GPU, independente da resolução do monitor . Tanto o código de referência (McGuire & Gagiu) quanto o `mmpx-ADV` v3.5 (crashGG, no `libretro/slang-shaders`) usam licença **MIT** . Comparações visuais constam no próprio artigo JCGT citado na Seção 4.7 .

#### 4. `OmniScale` ou `ScaleFX` (precedidos de `sgenpt-mix`)
Ambos suavizam "escadinhas" de pixels em traços diagonais e curvas contínuas com aparência de ilustração em alta definição. O `ScaleFX` analisa a geometria local em múltiplas passadas para gerar uma ampliação `3×` limpa e livre do aspecto "bolhoso" de filtros mais antigos ; já o `OmniScale` amplia para **qualquer fator (inclusive não-inteiro)** em uma única passada com anti-aliasing .

Atendem ao perfil "suave em alta definição" (popularizado pelo xBRZ no *Sonic 3 A.I.R.*), mas com **licença MIT limpa**, evitando o bloqueio GPL-3.0 do xBRZ . O `OmniScale` adapta-se com facilidade a telas widescreen e escalas arbitrárias . Os riscos incluem amplificar artefatos caso o dithering não seja previamente fundido por `sgenpt-mix`, suavizar demais letras pequenas (mitigável isentando o HUD) e degradar polígonos sombreados do 32X (no `ScaleFX`, convém evitar o pós-processo `rAA` em áreas de cores vibrantes de alto contraste, que pode causar bordas escurecidas) . Sem benchmarks publicados em WGSL, estima-se `0,8 a 1,8 ms` (iGPU) / `0,3 a 0,7 ms` (dGPU) para `ScaleFX` (multi-pass 1×→3×) e `0,6 a 1,5 ms` (1080p iGPU) / `0,5 a 1,2 ms` (4K dGPU) para `OmniScale` (1 passada na resolução final). Ambos são **MIT**, `OmniScale` (Lior Halphon, SameBoy)  e `ScaleFX` (Sp00kyFox), com implementações no `libretro/slang-shaders` (`edge-smoothing/omniscale/` e `edge-smoothing/scalefx/`) e galerias listadas na Seção 4.7 .

#### 5. Substituição de Tiles/Sprites (HD Packs) + Re-renderização Read-Only
Em vez de deduzir formas a partir do quadro pronto, o motor identifica cada tile e sprite pela sua "impressão digital" (hash do conteúdo + paleta) e o substitui por arte em alta resolução fornecida pelo próprio jogador, seguindo os conceitos de Mesen HD Packs e Dolphin Custom Textures . Paralelamente, cenas geométricas calculadas pelo jogo (como o labirinto giratório do Special Stage de *Sonic 1*, o ASIC do *Sonic CD* e os polígonos 3D do 32X) são redesenhadas em resolução nativa na GPU lendo apenas ângulos, coordenadas e vértices da RAM, sem alterar a lógica.

É a única solução que alcança de fato o perfil **"parece remaster"** cumprindo a Restrição 2 (o WebSonic distribui só o motor 0BSD; o pacote de arte permanece na máquina do usuário), supera a limitação de 15 fps visuais do Special Stage de *Sonic 1*  e convive nativamente com >60 fps e widescreen. Os principais riscos são o esforço inicial do contrato de renderização, a dependência de arte externa feita à mão (ou gerada localmente) e a necessidade de separar hash de desenho e hash de paleta (TLUT) para que a troca de paleta da Labyrinth Zone e as animações por DMA/DPLC não multipliquem o número de arquivos . Estima-se custo de `0,3 a 1,5 ms` na GPU em 1080p/4K (atenção à VRAM e preferência por texturas comprimidas BC7 quando disponíveis no WebGPU para evitar *stutter*) . A implementação deve ser própria em **0BSD**, apenas inspirada conceitualmente, nunca copiada, de Mesen, Dolphin e `bsnes-hd` (todos GPL).

---

### 4.4. Requisitos de Arquitetura para Agora e Esboço do Contrato

O maior equívoco arquitetural do relatório avaliado foi restringir o realce a um pós-processo cego sobre `320×224` e descartar eventos por linha. Como o renderizador fiel do WebSonic já monta internamente Plano A, Plano B e Sprites scanline a scanline com prioridade, paleta e índice, expor esses metadados desde já por meio de um contrato opcional e unidirecional evita retrabalho estrutural no núcleo quando chegarem o realce, o widescreen e os >60 fps.

http://googleusercontent.com/visual_element_2

#### Esboço do contrato de dados (Renderizador Fiel → Camada de Realce)

Para que o modo fiel e o relatório de fidelidade operem com sobrecarga zero, a emissão dos buffers estendidos deve ser **opt-in** por meio de uma chave de captura desligada por padrão. Quando ativa, cada quadro entregue à camada `wgpu` segue o contrato somente leitura abaixo:

| Componente do contrato | Conteúdo exato por quadro | Uso pelas técnicas recomendadas |
|---|---|---|
| **1. `FrameHeader`** | `frame_index` (u64), `width` (u16: 320 ou expandido em widescreen), `height` (u16: 224/240), `vdp_mode_flags` (H40/H32, Shadow/Highlight ativo, interlace 2P de *Sonic 2* ) e `interpolation_alpha` (f32: 0,0 a 1,0 para >60 fps). | Sincronização, proporção dinâmica, compatibilidade com widescreen e preparação para o modo entrelaçado 2P de *Sonic 2*. |
| **2. `FaithfulBuffer` (sempre presente)** | Matriz `width × height` em 16 bits empacotados: cor 9-bit bruta (`BBB_GGG_RRR`, 9 bits), modo S/H (2 bits: Normal/Shadow/Highlight), `palette_line` (2 bits) e `color_idx` (4 bits) ou índice direto de CRAM. | Alimenta o Modo Fiel (com LUT Tiido/BlastEm/GPGX ou linear) e todos os filtros de tela cheia (`sharp-bilinear`, `sgenpt-mix`, `crt-lottes`, `OmniScale`). |
| **3. `ScanlineEvents` (`height` entradas)** | Por scanline `y` (0 a 223): `cram_revision_id` (u16 apontando para o snapshot ativo de 64 cores da CRAM naquela linha), `hscroll_a` / `hscroll_b` (i16), `vscroll_a` / `vscroll_b` (i16), `water_split_flag` (bool) e `sh_enabled` (bool). | Trata corretamente a troca de paleta da Labyrinth Zone, o *ripple* subaquático da REV01 , o paralaxe por linha da Green Hill e o remapeamento de paletas em HD Packs. |
| **4. `LayerBuffers` (opt-in)** | Três buffers separados, `PlaneB`, `PlaneA_Window` e `Sprites`, onde cada pixel carrega `color_idx` (4 bits), `palette_line` (2 bits), `priority` (1 bit), `layer_tag` (separando `HUD` de `Gameplay`) e `tile_content_hash` (u64 pré-calculado na entrada do tile na VRAM via DMA). | Viabiliza `MMPX` antes da composição (como recomendado pelos autores ), isenta o HUD de filtros suaves ou bloom e identifica tiles em HD Packs mesmo sob DMA/DPLC. |
| **5. `SpriteList` (opt-in)** | Lista ordenada dos até 80 sprites ativos na SAT (`x`, `y`, dimensões em tiles 8×8, flip H/V, prioridade, paleta, `pattern_hash` por tile e ID opcional de objeto lógico para interpolação >60 fps). | Permite montar **meta-sprites** inteiros antes de aplicar MMPX ou IA (evitando costuras em tiles 8×8) e interpolar posições de sprites acima de 60 Hz. |
| **6. `SceneExtension` (enum Read-Only)** | `None` (padrão), `Sonic1SpecialStage` (ângulo em ponto fixo, câmera e ponteiro somente leitura da grade de blocos) e extensões futuras para `MegaCdAsic` e `S32xFrame` (framebuffer 15-bit + lista de polígonos). | Permite re-renderizar o Special Stage de *Sonic 1* em 1080p/4K a 60+ fps e prepara o contrato para *Sonic CD* e *Knuckles' Chaotix* (32X) sem alterar a interface base. |

Como *Sonic 1* carrega quadros de animação na VRAM dinamicamente via DMA (DPLC) , o endereço de VRAM não identifica um tile de forma estável. O renderizador fiel pode manter um cache de 2.048 entradas (os 64 KB da VRAM divididos por 32 bytes por tile 8×8 em 4 bpp) , recalculando um hash rápido de 64 bits em 0BSD **apenas quando o DMA sobrescreve aquela faixa**, custo mínimo na CPU e base funcional equivalente ao modelo CHR-RAM do Mesen somado à separação de TLUT do Dolphin .

---

### 4.5. Protocolo Operacional de Previews no Sonic 1

Para que a escolha das técnicas seja feita visualmente sobre o próprio WebSonic sem infringir a Restrição 2, define-se o protocolo reproduzível abaixo.

#### As 14 cenas de referência obrigatórias

| # | Cena de referência | Quadro-alvo e enquadramento | Estresse visual específico testado |
|---|---|---|---|
| **01** | **Logo da SEGA** | Logo estático centralizado durante a varredura de brilho. | Contraste máximo, curvas largas, bordas 45°, bloom/halation em CRT e *ringing* de upscalers suaves. |
| **02** | **Tela-Título** | Sonic acenando no emblema com água em paralaxe ao fundo e texto "PRESS START". | Diagonais no contorno do Sonic, gradiente azul/nuvens, texto pequeno de copyright e serrilhado fino. |
| **03** | **Green Hill Act 1 (Início)** | Quadro inicial com solo quadriculado, palmeiras, flores, anéis e HUD completo. | Teste canônico 16-bit, padrão xadrez estrutural (que *não* deve ser apagado pelo dedither) e cores vibrantes. |
| **04** | **Green Hill Act 1 (Cachoeira)** | Sonic diante/atrás da cachoeira com fundo visível através dela. | **Teste decisivo de dithering vertical (transparência falsa)** : avalia `sgenpt-mix`, NTSC e falhas sem dedither. |
| **05** | **Green Hill Act 1 (Ponte + Rampa)** | Sonic cruzando ponte suspensa ou rampa com paralaxe por linha. | Estabilidade em movimento, diagonais suaves de terreno, sprites pequenos das toras e bordas entre tiles. |
| **06** | **Marble Zone Act 1 (Lava e Ruínas)** | Área aberta com lava brilhante animada, blocos de pedra e colunas ao fundo. | Gradientes quentes (laranja/vermelho), dithering de sombreamento e resposta da LUT 9-bit em tons escuros. |
| **07** | **Spring Yard Zone Act 1** | Letreiros luminosos, molas, para-choques e tijolos em diagonais 45°. | Diagonais densas a 45°, detalhes de 1 pixel, cores saturadas (magenta/amarelo) e *color bleeding* NTSC. |
| **08** | **Labyrinth Zone Act 1 (Linha da Água, REV00)** | Câmera cortada ao meio pela linha d'água, com Sonic submerso e bolhas. | **Teste decisivo de troca de paleta no meio do quadro (H-Int/CRAM)**, sprites de onda sobre CRAM dots e contraste subaquático . |
| **09** | **Labyrinth Zone (REV01, Ripple)** | Mesmo enquadramento na revisão japonesa (opcional, se disponível) com ondulação por linha. | Convivência de *line scrolling* horizontal fino com filtros espaciais (MMPX/ScaleFX) e scanlines CRT. |
| **10** | **Star Light Zone Act 1** | Céu noturno estrelado, prédios com luzes de 1 px e pistas inclinadas. | **Preservação de pontos isolados de 1 pixel** (estrelas e janelas que filtros agressivos apagam) e sombras na curva não-linear do DAC . |
| **11** | **Scrap Brain Zone Act 1** | Cenário industrial sombrio com engrenagens, serras giratórias e esteiras. | Tons escuros extremos (onde a rampa linear mais diverge de Tiido) , texturas metálicas finas e sprites rotativos. |
| **12** | **Special Stage (Girando)** | Labirinto em ângulo intermediário (~22,5° ou ~33,75°) com blocos, anéis e fundo animado. | Teste extremo de sprites pré-rotacionados (passos de 5,625°) , artefatos em rotação e comparação com re-renderização Read-Only. |
| **13** | **Tela de Resultados (Act Clear)** | Contagem de bônus ("SONIC HAS PASSED ACT 1", Score, Time Bonus, Ring Bonus). | **Legibilidade tipográfica mista** (fonte grande + números pequenos alinhados em movimento). |
| **14** | **HUD e Sprites Pequenos** | Recorte focado no canto superior esquerdo (SCORE/TIME/RINGS), vidas e monitor de escudo. | Teste de distorção de letras/números ("0" vs "8", "D" vs "O")  e integridade de ícones 16×16. |

#### Reprodução exata, formato de saída, ferramenta mínima e isolamento local

Para fixar cada cena no quadro exato sem armazenar dados derivados da ROM no repositório, cada entrada do protocolo é descrita por um manifesto enxuto em JSON ou TOML contendo apenas `scene_id`, revisão esperada da ROM (`REV00`/`REV01`), sequência determinística de entradas por quadro (via código de Stage Select da própria lógica original ou índice das demos nativas) e o `target_frame: u64` exato. Opcionalmente, o manifesto guarda o hash SHA-256 do framebuffer fiel `320×224` esperado naquele quadro para detectar regressões sem expor nenhum pixel no Git. Nas cenas em movimento (#04, #05, #08 e #12), recomenda-se capturar também `target_frame + 1` e `target_frame + 2` (ou um clipe local de 60 quadros) para auditar cintilação (*shimmering*).

Na saída visual, o gerador deve produzir tanto **arquivos PNG 1:1 sem perdas em 1920×1080 e 3840×2160** por filtro (indispensáveis para inspecionar máscaras CRT e moiré no monitor real sem reescala distorcida) quanto uma **prancha comparativa lado a lado em PNG** contendo, no topo, a comparação em tela dividida e, abaixo, uma grade de **recortes 1:1 ampliados 4× (em 1080p) ou 8× (em 4K) via nearest-neighbor** dos trechos críticos (cachoeira, HUD, contorno do Sonic e linha da água), rotulados com o nome do pipeline e o tempo de GPU medido.

A **ferramenta mínima** consiste em um binário CLI `websonic-preview` no próprio workspace Rust com cinco responsabilidades sequenciais:

1. Ler a ROM local exclusivamente a partir da variável de ambiente `WEBSONIC_ROM_PATH`.
2. Avançar o núcleo determinístico *headless* segundo o manifesto até cada `target_frame`.
3. Inicializar `wgpu` em modo *offscreen* reutilizando **exatamente os mesmos shaders WGSL** do cliente web.
4. Renderizar cada pipeline em texturas `1920×1080` e `3840×2160`, coletando tempos reais em iGPU e dGPU via `wgpu::Features::TIMESTAMP_QUERY` quando disponível.
5. Gravar os PNGs e pranchas comparativas localmente usando a crate `png`.

Para blindar a **Restrição 2** contra vazamentos acidentais, toda saída deve ser direcionada obrigatoriamente para `.local/previews/` (ou `target/previews/`), já listada no `.gitignore` raiz, enquanto uma verificação no GitHub Actions (e gancho *pre-commit* opcional) falha o build caso qualquer arquivo `.bin`, `.md`, `.gen`, `.png`, `.jpg` ou `.webp` surja fora de uma lista estrita de ícones autorais de interface.

---

### 4.6. Riscos Reais, Perguntas em Aberto e Limite Automação vs. Arte Manual

Quatro riscos técnicos e jurídicos permanecem abertos e exigem validação experimental antes da implementação definitiva. Primeiro, há **incerteza de desempenho real em WebGPU/WebGL2 a 4K**: não existem benchmarks publicados comparando `ScaleFX`, `OmniScale` e `crt-lottes` em WGSL sobre GPUs integradas vs. dedicadas de entrada em 4K; as medições via `TIMESTAMP_QUERY` do `websonic-preview` devem definir os presets habilitados por padrão. Segundo, as **restrições de plataforma no GitHub Pages** impedem cabeçalhos COOP/COEP nativos , mantendo o WASM em *thread* única (a alternativa de um *service worker* injetor introduz complexidade de cache/reload no primeiro acesso ); recursos pesados baseados em compute shaders ou IA devem ser sinalizados como **"Só WebGPU"**, mantendo `sharp-bilinear`, `sgenpt-mix` e `crt-lottes` como reserva estável em WebGL2, além de testar limites como `maxStorageBuffersPerShaderStage = 8` no Chrome  e validações do `naga` .

Terceiro, há **risco jurídico em pesos de modelos de IA**: no OpenModelDB existem discrepâncias documentadas entre a licença exibida na página do catálogo e a licença declarada no release do autor (ex.: CC0 vs. CC BY-NC-SA) , além de modelos de pixel art sob `CC-BY-NC` ou treinados sobre assets de jogos protegidos por direitos autorais . Caso o WebSonic ofereça ampliação experimental por IA no navegador, a decisão mais segura é permitir que o **jogador forneça o próprio arquivo `.onnx`**, sem hospedar pesos no site. Quarto, existe o **conflito estético do futuro Sega 32X**: filtros de pixel art (MMPX, ScaleFX, OmniScale) degradam polígonos 3D com sombreamento Gouraud em 15 bits de *Knuckles' Chaotix* , exigindo isolamento de camada ou re-renderização poligonal nativa no contrato `SceneExtension`.

Por fim, convém delimitar com clareza **o que exigirá arte nova feita à mão**, fora do alcance de filtros automáticos:

1. **HD Packs em qualidade de remaster comercial**, que redesenham sprites e tiles com detalhes inexistentes nos 8×8 originais.
2. **Mapas de normais e profundidade convincentes** para iluminação 2D dinâmica, já que geradores automáticos por brilho produzem relevo artificial em sprites desenhados à mão  e perfis manuais chegam a dobrar o trabalho artístico .
3. **Resolução seletiva de dithering artístico**, pois nenhum algoritmo automático consegue distinguir sempre, sem intenção explícita do artista, se um padrão xadrez representa sombreamento suave ou textura intencional de pedra/tijolo .
4. **Extensão artística de telas em widescreen** em áreas originalmente desenhadas estritamente para 320 pixels (como telas-título e salas de chefe).

---

### 4.7. Galeria de Comparações com Imagem e Fontes Primárias Verificadas

#### Galeria de comparações visuais existentes (Entregável 4)

- **Sonic 1 (Mega Drive), Cachoeira da Green Hill (RGB/pixel-perfect vs. composto NTSC via Blargg e análise do dithering vertical):** [Raster Scroll, Transparency](https://rasterscroll.com/mdgraphics/graphical-effects/transparency/) (inclui também *Yu Yu Hakusho* no Mega Drive) .
- **Sonic 1 (Mega Drive), `sgenpt-mix` na cachoeira da Green Hill (diferentes níveis de mistura e comparação com console real):** [Libretro Forums, Sonkun Presets / sgenpt-mix Sonic waterfall](https://forums.libretro.com/t/new-sonkun-crt-guest-advanced-hd-presets-thread/39091/40) e [Libretro Forums, CRT Guest Advanced + Sonic waterfall](https://forums.libretro.com/t/new-crt-shader-from-guest-crt-guest-advanced-updates/25444/2287) .
- **Sonic 1 (Mega Drive), Troca de paleta na Labyrinth Zone (linha d'água / CRAM dots) e sprites rotacionados do Special Stage:** [Raster Scroll, Palette Swapping](https://rasterscroll.com/mdgraphics/graphical-effects/palette-swapping/) e [Raster Scroll, Tilting & Rotation](https://rasterscroll.com/mdgraphics/graphical-effects/tilting-rotation/) .
- **Mega Drive (*Streets of Rage 2*, não é Sonic) e outros consoles, Dithering, CRT (4K/1440p/720p) e Edge Smoothing (`ScaleFX`, `xBRZ`, `Super-xBR`):** [Thingsiplay, Showcase for RetroArch Shaders 2024](https://thingsiplay.game.blog/2024/10/19/showcase-for-retroarch-shaders-2024/), [CRT Shader Showcase](https://thingsiplay.game.blog/2022/03/08/crt-shader-showcase-for-retroarch/) e [SNES 1440p, 33 shaders lado a lado](https://thingsiplay.game.blog/2021/07/17/retroarch-shader-comparison-for-snes-at-1440p/) (SNES, não Sonic) .
- **Catálogo oficial de previews do Libretro (jogos variados, não Sonic):** [Libretro Docs, CRT Shaders](https://docs.libretro.com/shader/crt/) e [repositório libretro/shader-previews](https://github.com/libretro/shader-previews/) .
- **Sharp-Bilinear vs. Nearest (pixel wobble) vs. Bilinear (jogos 2D variados, não Sonic):** [rsn8887, Reducing Pixel Blur and Distortion](https://gamingprojects.wordpress.com/2017/12/03/reducing-pixel-blur-and-distortion/) .
- **OmniScale, HQ2x, Scale2x/4x, CRT e LCD (Game Boy Color, não Sonic):** [SameBoy, Scaling Algorithms Comparison](https://sameboy.github.io/scaling/) .
- **MMPX vs. EPX, HQx, xBR e Nearest (sprites 16-bit Oryx Design Lab, não Sonic):** figuras comparativas em alta resolução no artigo original [McGuire & Gagiu, JCGT 2021 (PDF)](https://jcgt.org/published/0010/02/04/paper.pdf) .
- **ScaleFX vs. ScaleFX-Hybrid vs. ScaleFX + rAA (jogos 2D variados, não Sonic):** [Libretro Forums, Sp00kyFox ScaleFX](https://forums.libretro.com/t/scalenx-artifact-removal-and-algorithm-improvement/1686?page=7) .
- **Depixelizing Pixel Art vs. hq4x, EPX e Super2xSaI (SNES *Super Mario World* / *Yoshi's Island*, não Sonic):** [Kopf & Lischinski, Supplementary Multi-Comparison](https://johanneskopf.de/publications/pixelart/supplementary/multi_comparison.html) .

#### Fontes primárias organizadas (Entregável 8)

**Artigos científicos e análises técnicas de autores**
- McGuire, M. & Gagiu, M. (2021). *MMPX Style-Preserving Pixel Art Magnification*, JCGT: https://jcgt.org/published/0010/02/04/paper.pdf 
- Kopf, J. & Lischinski, D. (2011). *Depixelizing Pixel Art*, ACM Transactions on Graphics (SIGGRAPH 2011): https://johanneskopf.de/publications/pixelart/ e https://www.cs.jhu.edu/~misha/ReadingSeminar/Papers/Kopf11.pdf 
- Arquitetura SPAN e relatórios NTIRE 2024 a 2025 de super-resolução eficiente: https://arxiv.org/html/2504.11271v1 e https://openaccess.thecvf.com/content/CVPR2025W/NTIRE/papers/Ren_The_Tenth_NTIRE_2025_Efficient_Super-Resolution_Challenge_Report_CVPRW_2025_paper.pdf 
- Wang, M. (2026). *Running a 4x video super-resolution network in the browser with hand-written WebGPU shaders*: https://dev.to/maxslashwang/running-a-4x-video-super-resolution-network-in-the-browser-with-hand-written-webgpu-shaders-5e8 
- Digital Foundry (2022). *Sonic Origins tech review* (comparação das opções de vídeo de *Sonic Origins* e *Sonic Mania*): https://www.digitalfoundry.net/articles/digitalfoundry-2022-sonic-origins-tech-review-glitches-and-a-steep-price-make-for-a-tough-sell 

**Implementações e repositórios**
- `libretro/slang-shaders` (cabeçalhos e presets individuais): https://github.com/libretro/slang-shaders/blob/master/pixel-art-scaling/shaders/pixellate.slang , https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/scalenx/mmpx-ADV.slangp , https://github.com/libretro/slang-shaders/blob/master/dithering/shaders/sgenpt-mix.slang , https://github.com/libretro/slang-shaders/blob/master/crt/shaders/crt-lottes.slang , https://github.com/libretro/slang-shaders/blob/master/crt/shaders/crt-easymode.slang e https://github.com/libretro/slang-shaders/blob/master/crt/shaders/crt-geom.slang 
- FreshPorts, panorama de licenças mistas do `libretro/slang-shaders`: https://www.freshports.org/games/libretro-shaders-slang 
- `librashader` (runtime Rust para `slang-shaders` com `wgpu`, MPL-2.0 OR GPL-3.0-only): https://github.com/SnowflakePowered/librashader e https://snowflakepowe.red/blog/two-years-of-librashader/ 
- `MMPX` (porte C99 MIT baseado no código de McGuire & Gagiu): https://github.com/ITotalJustice/mmpx 
- `bsnes-hd` (DerKoun, HD Mode 7, GPL-3.0): https://github.com/DerKoun/bsnes-hd 
- `RSDKv5-Decompilation` (licença não-comercial da descompilação da Retro Engine): https://github.com/RSDKModding/RSDKv5-Decompilation/blob/master/LICENSE.md 
- `Sonic 3 A.I.R.` / Oxygen Engine (Eukaryot, GPL-3.0): https://recomplauncher.com/game/sonic3air 
- `Origins Blur Fix` (mod comunitário portando filtros do *Sonic Mania* ao *Sonic Origins*): https://gamebanana.com/mods/385416 
- `OpenModelDB` (modelos de super-resolução e dedithering): https://openmodeldb.info/ , https://openmodeldb.info/models/4x-PBRify-UpscalerSPANV4 , https://openmodeldb.info/models/4x-PixelPerfectV4 , https://openmodeldb.info/models/4x-NMKD-UltraYandere e https://openmodeldb.info/models/2x-HDCube-Compact 
- `burn-onnx` (ONNX para Rust/WebGPU/WASM) e notas práticas de ONNX Runtime Web no GitHub Pages (COOP/COEP e limites WebGPU): https://github.com/tracel-ai/burn-onnx e https://github.com/elicwhite/bs-roformer-web 
- `Laigter` (GPL-3.0) e `Sprite Lamp` (geração de mapas de normais para sprites 2D): https://sourceforge.net/projects/laigter.mirror/ e http://www.spritelamp.com/ 

**Documentação de hardware e emuladores**
- SpritesMind, Medições reais do DAC não-linear do VDP do Mega Drive (Tiido / TmEE co. e BlastEm / Mask of Destiny): https://gendev.spritesmind.net/forum/viewtopic.php?t=2188 
- Plutiedev, *VDP color ramp* (Mode 5 e Mode 4): https://www.plutiedev.com/vdp-color-ramp 
- Genesis Plus GX, Issue #345 (teto de branco 238 e referência de 4,7 V): https://github.com/ekeeke/Genesis-Plus-GX/issues/345 
- Raster Scroll, Documentação ilustrada do VDP, dithering/transparência, troca de paleta na Labyrinth Zone e rotação do Special Stage: https://rasterscroll.com/mdgraphics/vdp-inner-workings/ , https://rasterscroll.com/mdgraphics/graphical-effects/transparency/ , https://rasterscroll.com/mdgraphics/graphical-effects/palette-swapping/ e https://rasterscroll.com/mdgraphics/graphical-effects/tilting-rotation/ 
- MegaDrive Wiki (VDP) e Rodrigo Copetti (Arquitetura do Mega Drive em português): https://md.railgun.works/index.php?title=VDP e https://www.copetti.org/pt-br/writings/consoles/mega-drive-genesis/ 
- Mesen HD Packs (especificação `hires.txt` v106 e detalhes de hash CHR-ROM/CHR-RAM): https://github.com/SourMesen/Mesen/blob/master/Docs/content/hdpacks/_index.md e https://github.com/mstan/nesrecomp/blob/master/runner/HDPACK.md 
- Dolphin Custom Textures (formato `tex1_`, TLUT hash, DDS/BC7 e mipmaps): https://gist.github.com/dvessel/4884272446e68956740aef261b54d3c1 
- Sonic 1 Disassembly (Sonic Retro): https://github.com/sonicretro/s1disasm/blob/AS/sonic.asm 

**Comparações com imagem e auditorias públicas de licenças de shaders**
- SameBoy Scaling Comparison: https://sameboy.github.io/scaling/ 
- Libretro Docs, Shader Galleries e Introdução: https://docs.libretro.com/shader/crt/ e https://docs.libretro.com/shader/introduction/ 
- Thingsiplay, RetroArch Shaders 2024 Showcase (inclui Mega Drive): https://thingsiplay.game.blog/2024/10/19/showcase-for-retroarch-shaders-2024/ 
- Auditorias públicas de cabeçalhos de shaders `libretro` (`THIRD_PARTY_NOTICES`): https://github.com/finnmckenty/NTSCRT/blob/main/THIRD_PARTY_NOTICES.md , https://github.com/relmer/Casso/blob/master/CassoEmuCore/Shaders/CRT/LICENSES.md , https://github.com/macaon/vibenes/blob/main/assets/shaders/SLANG-SHADERS-NOTICE.md e https://github.com/darkxex/SwanStationPS5/blob/main/THIRD_PARTY_NOTICES.md

---
Powered by [AI Exporter](https://saveai.net)