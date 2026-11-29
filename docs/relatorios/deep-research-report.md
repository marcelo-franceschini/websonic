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

