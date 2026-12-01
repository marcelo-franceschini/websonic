# Estado do Projeto

Documento de acompanhamento do progresso das etapas.

## Decisão provisória DP1 (28/11/2026): host e PR antes do requisitos novo

**Decidido pelo Marcelo.** Até a próxima exportação do requisitos, valem estas exceções ao texto atual:

1. O desenvolvimento e a IA rodam no host do Marcelo, sem Docker nem devcontainer.
2. A IA cria branches, faz commit, faz push das branches e abre PRs pelo `gh`. Ela nunca faz merge nem push na `main`.
3. A `main` é protegida no GitHub e só recebe mudanças por PR com a CI verde. Só o Marcelo faz o merge.
4. A IA executa as sub-etapas em sequência, sozinha, sem parar entre elas e sem pedir aprovação, com PRs empilhados. O `docs/plano-geral.md`, aprovado em 28/11/2026, é a aprovação que o `CLAUDE.md` exige. O ciclo "commit local e parar" vira "PR e seguir". O que trava uma sub-etapa faz a IA pulá-la e registrar, não parar.
5. A IA lê e executa a ROM e as BIOS, e lê o disassembly (texto e binários) e o código dos emuladores e oráculos, para entender o comportamento e para testar. Isso estende a autorização de 17/11/2026. Nada disso entra no git, e nenhum código de emulador é copiado.

**Escopo:** as sub-etapas sem [R] das etapas X, Y e Z do `docs/plano-geral.md`. Todo o resto do requisitos continua valendo. A próxima exportação precisa trazer estas decisões (decisões 8, 10 e 11 de `docs/pedidos/proposta-revisao-requisitos.md`).

**Plano em execução:** `docs/plano-geral.md`, aprovado em 28/11/2026, com PRs empilhados e as recomendações pendentes aceitas.

**X0, parte do Marcelo (28/11/2026):** hooks religados (`chmod +x hooks/pre-commit hooks/pre-push hooks/instalar.sh`; `git hook run pre-commit` recusa commit na `main`, como deve). Proteção da `main` ligada no GitHub: PR obrigatório, job `verificar` obrigatório, valendo também para administradores, sem force push e sem apagar a branch. A mudança de modo dos hooks ainda falta versionar, no PR do X0.

| Sub-etapa | Estado |
| --- | --- |
| G0 | Concluído: DMA Fill em crates/video/src/portas.rs corrigido para progredir por slot e concluir antes de nova escrita (zerando a divergência de VRAM no quadro 354 no diferencial-abertura); VBlank duplicado em Sega::Voz removido em crates/core/src/abertura/mod.rs; guardas guarda_rom, guarda_sintese e guarda-wasm.test.mjs atualizadas e verdes |
| X0 | Concluído: hooks executáveis versionados e site/pkg/ no .gitignore |
| X1 | Concluído: widescreen arquivado em arquivo/widescreen-2026-11 e relatórios integrados |
| X2 | Concluído: cópia interna removida, comparação com cópia externa validada e checa-core OK |
| X3 | Concluído: opt-level = 1 nos crates pesados, leitor comum de .s1in e lista JS unificada |
| X4 a X5, X7 | Bloqueados: alterações em núcleo, console e vídeo proibidas até prova e resolução de G0 |
| X6 | Concluído: crate experimental recomp removido |
| X8 a X15 | Esperam o Portão R |
| Y0 | Concluído: conciliação dos 51 itens das etapas 0 a 8 |
| Y1 | Parcial: Y1-a integrado (teste de segurança de texto em site/tests/texto-app.test.mjs); R1.01 atualizado com tabela de estado e evidência de R1 a R13 em docs/conhecimento/oraculo.md |
| Y2 | Parcial: Y2-a integrado (R3.03); R4.01 integrado (xtask/src/video.rs); R5.04 integrado com equivalência NemDec e NemDecToRAM em crates/teste-descompressao/tests/rotinas_vdp.rs |
| Y3 | Parcial: Y3-a integrado com levantamento R6.04 em docs/relatorios/revisao-R6-04.md; testes de BK-0282 a BK-0284 e assimetria de StopSFX adicionados em crates/teste-som/tests/driver.rs |
| Y4 | Parcial: Y4-a e Y4-b integrados (R8.04); R8.07 com testes de propriedades em crates/audio/tests/propriedades.rs (FM 9 bits, PSG 0..15, determinismo e reset em 2M ciclos) e equivalência do modo compacto em crates/audio/tests/sintetizador.rs; demais itens R8 pendentes |
| Y5 | Parcial: Y5-a integrado com inventário de 26 patches em docs/relatorios/inventario-patches-revisoes.md |
| Z7 | Parcial: Z7-doc integrado com contrato em docs/conhecimento/apresentacao.md |
| Z1 a Z6, Z8 | Bloqueados: dependem do desbloqueio do núcleo e resolução de G0 |

## Evolução do frontend, redesign de UI e qualidade de código (22/11/2026)

Registro completo com evidências em `docs/conhecimento/frontend.md`.

### Entregas
1. **Frontend modular e servidor local:** separação limpa de responsabilidades em `site/` (`app.js`, `video.js`, `gpu.js`, `audio.js`, `audio-worklet.js`, `entrada.js`, `modal-controles.js`, `hud.js`, `saves.js`, `save-ui.js`, `buffers.js`, `preferencias.js`, `pwa.js`, `sw.js`, `sim-worker.js`, `relogio.js`) e servidor estático local em `server.mjs` (porta 3000, cabeçalhos de segurança e proteção contra *path traversal*).
2. **Redesign completo da UI/UX:** nova interface desktop e mobile responsiva, controles de preferências visuais (FPS, CRT, CRAM), modal acessível de remapeamento de teclado com restauração de foco, fluxo de Save States determinísticos `.s1sav` (RLE + IndexedDB) e suporte PWA offline-first. Validada em Chromium headless (`1440x900` e `390x844`) com 0 erros de console, 0 avisos e sem overflow horizontal.
3. **Clean Code e Clean Architecture:** *swap-pop* O(1) em `PoolBuffers.adquirir` sem descartar buffers incompatíveis, limpeza de vertex shader em erro de compilação do fragment shader em `site/gpu.js`, injeção opcional `{ idb }` em `criarGerenciadorSaves` e extração de `prepararNovaSessao` em `site/sim-worker.js`.
4. **Cobertura de testes JS (Node 22 nativo):** `npm test` e `npm run test:coverage` passaram de 9 testes (56,01% linhas) para **58 de 58 testes passando** em 17 arquivos, com **99,78% de cobertura de linhas** global e **100,00% de linhas nos 12 módulos testáveis de `site/`** (`server.mjs` em 93,23% com testes HTTP reais).
5. **Auditoria estática de Rust (sem `cargo` no contêiner atual):** 0 `unsafe` nas 9 crates de produção (`#![forbid(unsafe_code)]`), 0 `TODO`/`FIXME`/`panic!`/`todo!`/`unimplemented!`, e perfis `release`/`wasm-release` conferidos.

### Pendências no host (com Rust/Cargo e ROM REV01)
1. Sincronizar `xtask/src/bench.rs` (`verificar_js`) com `package.json` adicionando `site/tests/gpu.test.mjs`, `site/tests/modal-controles.test.mjs` e `site/tests/pwa.test.mjs`.
2. Rodar `cargo test --workspace`, `cargo clippy --workspace --all-targets` e `cargo xtask site` para validar o pacote Wasm atualizado com a ROM REV01 real no navegador.

## Remediação de desempenho web, rodada 2 (19/11/2026)

O plano de `docs/relatorios/relatorio-performance-2.md` foi executado (itens E0.1 a D1).

### Decisões
1. **PSG por amostra estavel:** quando os canais mantem a saida e nao ha escritas pendentes, o laco do PSG avanca 16 ciclos mestre de uma vez em `Psg::amostra_estavel`, mantendo fidelidade total amostra a amostra (teste `psg_amostra_estavel`).
2. **Sinalizadores de CRAM no renderizador:** troca e aplicacao de pontos da CRAM usam `marcados_atual` e `marcados_anterior` para evitar varrer 347 entradas vazias por linha.
3. **Vigia de simulacao por setInterval:** no navegador, pausas do compositor atrasam o `requestAnimationFrame` em 50 a 240 ms. O vigia dispara a cada meio quadro e avanca os passos do relogio se o rAF atrasar mais de 2 quadros, garantindo continuidade do audio.
4. **Remocao de superficies sem uso:** remocao do `agendador_vdp` (312 linhas), 17 funcoes e constantes Rust nao chamadas (K2), interpolacao futura do relogio (K3), fallback `ScriptProcessor` (K4), e desduplicacao de `capturar`/`aplicar_capturada` na ponte (K5).

### Medições
| Medida | Antes (auditoria) | Antes (executor, turbo) | Depois | Comando |
| --- | --- | --- | --- | --- |
| Quadro Wasm `partida-ghz1`, nucleo P (media intercalada) | 5,30 a 5,40 ms | 1,80 ms (turbo) | 1,51 ms (turbo, 0,84x) | `taskset -c 2 $(command -v node) /tmp/websonic-exec/bancada-wasm.mjs dist/pkg` |
| Quadro Wasm, nucleo E (media, p95) | 10,79 ms, 11,75 ms | 5,09 ms, 6,50 ms | 2,34 ms, 2,55 ms | `taskset -c 6 $(command -v node) site/tests/desempenho-wasm.test.mjs` |
| Alocacoes por quadro (quadros 1000 a 1599) | 0,1 | 0,1 | 0,1 | `cargo test --release -p sonic1-console --test alocacoes_rom -- --ignored --nocapture` |
| Tamanho do Wasm | 685.664 B | 685.664 B | 688.379 B | `cargo xtask site && ls -l dist/pkg/sonic1_web_bg.wasm` |
| Linhas removidas (K1 a K5) | 0 | 0 | 613 linhas | `git diff --stat ef87771..7dfbff2` |

### Guardas
- `guarda_rom`: imagem, RAM e audio identicos aos hashes gravados.
- `guarda_sintese`: FM, PSG e audio do site identicos nos 5 hashes.
- `console_hashes`: `28299e8d4df6fd706ceb0fc8faecd61d382966fd`.
- `guarda-wasm.test.mjs`: `pass 1`, `fail 0`, imagem e audio iguais nas 3 entradas.
- Testes nativos dos 5 crates: 0 falhas.
- Testes do site: 9 de 9 passaram.

## Remediação de desempenho web e revisão pós-execução (17/11/2026)

O plano de `docs/relatorios/relatorio-performance.md` foi executado em 31 itens (commits `b274da4` a `beb3175`). Uma sessão de revisão conferiu cada commit, mediu de novo e corrigiu os desvios (commits `3a54493` a `fe49e48`, mais este registro).

### Decisões
1. **60 Hz exatos no navegador:** `PERIODO_QUADRO = 1000 / 60` em `site/relogio.js`. O `site/app.js` passa `taxa × (53693175 / 896040) / 60` a `criar_com_audio`, e o reamostrador entrega 800 pares por quadro a 48 kHz. A janela de estabilização começa em 0,8 quadro: com 0,75, três quartos de quadro somados em ponto flutuante disparavam um passo antes da hora no teste de interpolação.
2. **ROM liberada, L1 ainda inativa:** o Marcelo autorizou em 17/11/2026 a leitura e a execução da ROM, sem versionamento. A L1 continua inativa. O detector roda de uma pasta temporária, compilado de `docs/pedidos/l1-hook-detector.patch`, e `hooks/` não mudou.
3. **Sem 16:9 e sem candidatos para a GPU:** o site sobe a imagem de 9 bits da CPU (143.360 B por quadro) numa textura `R16UI`. O commit `bd02876` apagou `crates/video/tests/gpu.rs` (9 testes), porque ele só comparava o caminho removido com a referência.
4. **Anéis perdidos fiéis ao disassembly:** o commit `33cbc7d` implementou os anéis fora do escopo, com desvios do original, e trocou os hashes da guarda sem aprovação. A revisão R6 (`fe49e48`) reescreveu `RingLoss` e `HurtSonic` pelo `.asm`, com aprovação do Marcelo. Os hashes da guarda mudaram. A prova no oráculo fica pendente.

### Medições
| Medida | Auditoria | Depois da revisão | Comando |
| --- | --- | --- | --- |
| Quadro Wasm `partida-ghz1` (média, p95, acima de 16,67 ms) | 15,46 ms, 23,50 ms, 27,2% | 5,61 ms, 8,40 ms, 0,1% (mediana de 3 rodadas, carga 2) | `cargo xtask site && node --test site/tests/desempenho-wasm.test.mjs` |
| Alocações por quadro (quadros 1000 a 1599) | 1.250,9 | 0,1 | `cargo test --release -p sonic1-console --test alocacoes_rom -- --ignored --nocapture` |
| Bytes para a GPU por quadro | 1.486.964 | 143.360 | contagem de `texSubImage2D` (anexo A.7 do relatório) |
| Tamanho do Wasm | 593.170 B (`opt-level = "s"`) | 685.335 B (`opt-level = 3`, +15,5%) | `ls -l dist/pkg/sonic1_web_bg.wasm` |
| Ticks sem passo em 10 min a 60 Hz | 47 | 0 | `node --test site/tests/ritmo-60hz.test.mjs` |
| Mensagens do worklet em 10 s | 625 | 156 | `node --test site/tests/audio-worklet-carga.test.cjs` |

### Guardas
- Os 31 itens de performance não mudaram o comportamento. Prova: no commit `beb3175`, a guarda com os hashes originais passa, e `console_hashes` com 7.200 quadros dá `b8d4a450a5baf18634d191411896fd5caad98d6e`, igual à auditoria.
- Depois da R6, os valores esperados são: `console_hashes` com 7.200 quadros, `28299e8d4df6fd706ceb0fc8faecd61d382966fd`; `guarda_rom`, os hashes gravados em `crates/console/tests/guarda_rom.rs`.
- `cargo fmt --all -- --check` passa desde a R1. O clippy do `core` tem 144 erros, todos anteriores a esta rodada (commit `f8a9a18`).

### Correções da revisão
- R1 `3a54493`: `cargo fmt` em 28 arquivos e `expect` no lugar de `unwrap` no reamostrador.
- R2 `d5d2b6a`: um laço único na síntese e uma entrada única no misturador (o S2 tinha duplicado 93 linhas).
- R3 `8888619`: buffer de áudio do pool dimensionado pelo quadro (antes, `RangeError` acima de ~122 kHz).
- R4 `429defe` e R4b `e256ec1`: a janela do relógio voltou a 0,75, quebrou o teste de interpolação e voltou a 0,8, agora documentada.
- R5 `ae4be2e`: seletor de proporção morto removido, rótulo de 60 Hz e p95 do painel sem alocação.
- R6 `fe49e48`: `RingLoss` e `HurtSonic` fiéis ao disassembly, com 8 testes novos.
- R7: este registro, a reversão do texto sem evidência de `0292b13` em `docs/conhecimento/oraculos.md` e a seção 7 do relatório.
- R8 (sem commit): o bloco do ai-memory voltou ao `CLAUDE.md`, que o tinha perdido na árvore de trabalho.

### Pendências do Marcelo
1. Comparar no oráculo a `partida-ghz1` e as demos depois da R6 (anéis perdidos e `HurtSonic`).
2. `kill_sonic` ainda põe `$C6` na fila. O original toca `sfx_Death` ou `sfx_HitSpikes` conforme o objeto em `a2`, que a função do núcleo não recebe.
3. Decidir sobre os 144 erros do clippy no `core`.
4. Ativar a L1 com os patches de `docs/pedidos/`.
5. O `CLAUDE.md.bak-1794556096` sumiu durante a auditoria; nenhum comando da auditoria ou da revisão tocou nele.
6. Revisar e fazer o push.

## Trabalho iniciado em 13/11/2026: caminho web

- O laço web roda a 60 Hz exatos (1000 / 60 ms por quadro conforme o requisito), acumula passos atrasados e pausa em aba oculta. A taxa real do AudioContext configura a reamostragem ajustada para 60 Hz; a troca de jogo limpa a fila de áudio.
- O controlador de reamostragem recebe a ocupação da fila do navegador e reduz a produção quando ela está cheia. O teste `fila_cheia_reduz_a_quantidade_de_audio_produzido` verifica a direção do ajuste.
- O navegador aceita teclado e gamepad padrão, incluindo direcional, analógico esquerdo, três botões e Start. O teclado é liberado quando a janela perde foco.
- `node --test site/tests/relogio.test.mjs site/tests/audio-worklet.test.cjs` verifica o acumulador a 60, 120 e 144 Hz, a recuperação de atrasos, pausa e fila de áudio.
- Validação nativa: `cargo test --locked --offline -p sonic1-console -p sonic1-web -p sonic1-audio-saida`, além do teste de taxas 44100 e 48000 Hz em `sonic1-console`.
- A compilação `wasm32-unknown-unknown` e os testes `wasm32-wasip1` do núcleo, vídeo, console e som passaram na imagem `websonic-dev:ci` antes da mudança do controlador da fila.
- Após essa mudança, o build Wasm passou novamente. No Chrome headless, com a ROM REV01, o site informou ROM válida, ativou AudioWorklet e alcançou o quadro 468 sem erro visível. O renderizador do Chrome headless é SwiftShader, sem prova de GPU física.
- Pendente: validar uma partida no navegador e em Wasm, concluir a composição na GPU e a recompilação, e fechar a jogabilidade e as comparações com o oráculo. O temporizador interno do console ainda usa eventos nominais e não prevê o tempo do hardware.

## Decisão L1 (11/11/2026): leitura da ROM pela IA, com guarda na saída

**Decidido por Marcelo.** A IA pode ler a ROM e os binários do disassembly. A guarda passa da entrada para a saída: um detector, no hook do commit, procura trechos da ROM nos arquivos que entram no git. Continuam fora do alcance da IA: oráculo, comparador, manifesto, testes ocultos, itens congelados e assinatura.

**Substitui a D1 no ponto da leitura.** A D1 continua abaixo, sem alteração, como histórico.

**Verificado em 11/11/2026, em worktree e sem ler a ROM real:** 11 testes unitários do detector, com ROM sintética; `clippy -D warnings` e `fmt` limpos; os três patches aplicam limpos no `HEAD`; o harness `.devcontainer/testes/hooks.sh` passa 14 de 14 com os patches aplicados; sem ROM, o hook bloqueia o commit; com um `.gen` que não é a REV01, o detector recusa e o hook bloqueia.

**Ainda não vale.** A leitura só é liberada depois destes passos, nesta ordem:

1. Aplicar `docs/pedidos/l1-hook-detector.patch` e `docs/pedidos/l1-hook-pre-commit.patch` com `git apply`. Rodar `sh .devcontainer/testes/hooks.sh` e conferir 14 de 14.
2. No host, com a ROM real, rodar os dois controles do detector. O positivo copia 64 bytes da ROM para um arquivo fora do repositório: o detector deve sair com código 1 e apontar o trecho. O negativo é um texto comum: deve sair com código 0. Comandos, com `ROM` apontando para o arquivo da ROM:
   - `dd if="$ROM" of=/tmp/controle-positivo.bin bs=1 skip=1000 count=64`
   - `cargo run --quiet --manifest-path hooks/detector/Cargo.toml -- --rom "$ROM" --arquivo /tmp/controle-positivo.bin`
   - `printf 'texto comum\n' > /tmp/controle-negativo.txt`
   - `cargo run --quiet --manifest-path hooks/detector/Cargo.toml -- --rom "$ROM" --arquivo /tmp/controle-negativo.txt`
3. Aplicar `docs/pedidos/l1-permissoes-rom.patch` em `.devcontainer/managed-settings.json`, reconstruir a imagem do contêiner e confirmar que a IA lê a ROM e os binários do disassembly.
4. Levar esta decisão à fonte do requisitos (chat de planejamento) e exportar a cópia de novo. A cópia em `docs/requisitos.md` foi editada aqui. A próxima exportação a sobrescreve se a fonte não mudar.

**Limite do detector.** Ele pega cópia literal de bytes e de listas de números. Não pega tabela escrita com outra fórmula. Uma cópia com alguns bytes trocados ainda é achada nos trechos íntegros de pelo menos 32 bytes.

**Por que o detector fica em `hooks/`.** Se ele estivesse em `xtask/`, a própria IA poderia alterá-lo no mesmo commit em que copia a tabela. Em `hooks/`, a proibição de editar itens congelados protege o código.

**Pendência fora da L1.** Os scripts de fidelidade, como `scripts/arquivo/etapa8-bloco2.sh`, gravam em `$SONIC1_EXT_DIR/privado`, pasta que o contêiner não monta (ver a seção Ambiente de `docs/requisitos.md`). Para rodá-los dentro do contêiner, a saída precisa ir para `trabalho`, e o caminho da ROM precisa apontar para `/mnt/rom`. Isso ainda não foi feito.

**Aviso sobre a prova.** Com a leitura liberada, o corpus visível deixa de ser prova independente. Relatórios com o corpus visível valem como progresso. A prova fica com os testes ocultos e a auditoria.

## Etapa 8 (Sintetizador WebSonic): concluída, falta aplicar os patches, assinar o manifesto e a sessão de revisão (10/11/2026)

Plano aprovado em 09/11/2026 (`docs/arquivo/planos/plano-etapa-8.md`). Decisões D8.1 a D8.14 em `docs/conhecimento/sintese.md`.

**Critério cumprido:** `sh scripts/arquivo/etapa8-bloco2.sh ROM 600` dá **veredito IGUAL** em todos os casos de FM e PSG (exit code 0, hash do relatório `55a112765775af740cb43a49f1100e91c841630a`, SHA-1 do arquivo `1013000deae3943a496a94031618c83a2cac4565`). Mais de 135 milhões de amostras de áudio comparadas amostra a amostra sem divergência:
- Bateria sintética: 100% IGUAL.
- `boot-demos` (7200 quadros): FM 1563/1563 blocos iguais, PSG 6563/6563 blocos iguais -> **IGUAL**.
- `demos-quatro` (11700 quadros): FM 2540/2540 blocos iguais, PSG 10665/10665 blocos iguais -> **IGUAL**.
- `lz-agua` (2000 quadros): FM 435/435 blocos iguais, PSG 1823/1823 blocos iguais -> **IGUAL**.
- `partida-ghz1` (8309 quadros): FM 1804/1804 blocos iguais, PSG 7574/7574 blocos iguais -> **IGUAL**.

**Componentes entregues:**
- **PSG (SN76489):** implementado em `crates/audio/src/psg.rs`, 100% idêntico amostra a amostra ao Nuked-PSG.
- **FM (YM2612):** implementado em `crates/audio/src/fm.rs`, 100% idêntico ao Nuked-OPN2 no modo YM2612.
- **Sintetizador unificado e agendador mclk:** `crates/audio/src/sintetizador.rs` com avanço exato em ciclos de relógio mestre NTSC (42 mclk por ciclo FM, 15 mclk por ciclo PSG), invariância à fatiação temporal e contagem estrita por quadro (888/889 FM, 3733/3734 PSG).
- **Reamostragem e saída web:** crate `crates/audio-saida` com sinc polifásica (256 fases, 32 taps), controlador proporcional dinâmico (±0,5%), filtro analógico passa-baixas (~3386 Hz, APROXIMADO) e `site/audio-worklet.js` via fila circular sem `SharedArrayBuffer` (compatível com GitHub Pages).
- **Desempenho:** medido via `WEBSONIC_BENCH=1` em 600 quadros com mediana ~1,8 ms (orçamento de 3 ms).

**Sub-etapas:** 8.0 a 8.10 feitas.

**Falta (Marcelo):**
1. Aplicar os patches pendentes: `docs/pedidos/etapa8-ci.patch` e `docs/pedidos/etapa8-relatorio.patch`.
2. Refazer e assinar o manifesto.
3. Sessão de revisão, só do que a Etapa 8 mudou.

## Etapa 7 (Telas de abertura): concluída, falta aplicar os patches, assinar o manifesto e a sessão de revisão (09/11/2026)

Plano aprovado em 08/11/2026 (`docs/arquivo/planos/plano-etapa-7.md`, com D7.3, D7.4 e a exclusão da pilha). Decisões D7.9 a D7.34 em `docs/conhecimento/abertura.md`.

**Critério cumprido:** `sh scripts/arquivo/etapa7-bloco2.sh ROM 1170` dá **veredito IGUAL**. Do quadro 0 a `Level_StartGame` (quadro 1166) não há divergência na RAM do 68000 e do Z80 (822 esperas de VBlank iguais), na posição do Z80, na ordem e no conteúdo das escritas de vídeo, PSG, YM e BUSREQ, nem na imagem de 320x224, na VRAM, na CRAM e na VSRAM (1166 quadros comparados, 0 diferentes). O núcleo roda no navegador pelo mesmo caminho: `sh scripts/arquivo/etapa7-bloco5.sh ROM 1200` mostra determinismo, hashes iguais no nativo e em WebAssembly nos 1200 quadros, 652 imagens distintas, site montado e testes em wasm passando.

**Sub-etapas:** 7.0 a 7.9 feitas. 7.8 (experimento do nível 2): laços curtos a poucos ppm com o refresh 128/126; a voz SEGA erra 1,54% (BACKLOG, Etapa 15).

**Falta (Marcelo):**
1. Aplicar `docs/pedidos/etapa7-ci.patch` e `docs/pedidos/etapa7-relatorio.patch` (os dois aplicam limpo; o segundo põe `diferencial-som/` e `diferencial-abertura/` no manifesto).
2. Refazer e assinar o manifesto (`sh scripts/arquivo/etapa5-assinar.sh` ou o equivalente da Etapa 7).
3. Sessão de revisão, só do que a Etapa 7 mudou.

**Limites aceitos (backlog):** só a partida da GHZ1 (Sonic parado no chão plano, HUD, anéis e monitores); física completa, outros objetos e zonas, água da LZ e as demos dos créditos e do estágio especial ficam para as Etapas 9 e 10. O som é silêncio no navegador (Etapa 8), o tempo no navegador é nominal (Etapa 15).

## Etapa 6 (Driver de som): concluída, falta a sessão de revisão (08/11/2026)

Plano aprovado em 08/11/2026 (`docs/arquivo/planos/plano-etapa-6.md`). Relatório do som com a ROM real: **78 IGUAL, 0 DIVERGE** (hash `ff49435d25246d1734cc344369bfe58f0c104735`), cobrindo todas as músicas, todos os efeitos e os comandos: escritas nos chips (incluindo o DAC) idênticas em conteúdo e ordem, estado do driver na RAM, RAM do Z80 e posição do Z80 idênticos. Máquina do Z80 (programas de partida e do DAC, bateria e voz SEGA) provada também contra o oráculo em ROM sintética. Detalhes, desvios do plano e evidência em `docs/conhecimento/som.md`. **Fechamento (Marcelo, 08/11/2026):** manifesto refeito e assinado (383 linhas, commit `4d9358f`), `assinatura: OK`, `veredito: PASSOU`, ocultos passam nas seis zonas. A seção de cobertura do relatório lista 98 decisões do som "sem teste" porque a cobertura só conta os testes do núcleo, não o harness com a ROM; isso é BACKLOG (cobertura do som, Etapa 14) e não entra no veredito. **Pendente, sem bloquear:** rodar os testes wasm na imagem (`cargo test --target wasm32-wasip1 -p sonic1-core -p sonic1-teste-som`). (BACKLOG) cobertura e mutantes do som, roteiros para seis bugs conhecidos, patch do relatório e do manifesto para o som. Bugs conhecidos do som: 8 de 20 com teste nomeado, os outros mapeados em `cobertura/bugs-som.txt`.

## Etapa 5 (Núcleo base): concluída, falta a sessão de revisão (texto do cabeçalho corrigido em 08/11/2026)

Plano aprovado em 08/11/2026 (`docs/arquivo/planos/plano-etapa-5.md`). Implementado e provado com dados sintéticos: memória espelhada (5.1), operações do 68000 (5.2), tempo gravado e laço de quadro (5.3), pontos de checagem (5.4), patch 0004 do oráculo com inventários e tempo (5.0), harness de teste por rotina (5.5), cobertura (5.6), bugs injetados (5.7) e lista de bugs conhecidos (5.8, 315 itens). Detalhes, desvios do plano e evidência em `docs/conhecimento/nucleo.md`.

**Falta (Marcelo, host):**
1. Bloco A: FEITO (inventários commitados, evidência em nucleo.md).
2. Bloco B e B2: FEITOS (mapa de decisões commitado; EniDec:incremental e modo_lista em exclusoes-propostas).
3. Assinatura e cobertura: FEITAS (manifesto de 352 linhas, veredito PASSOU). Pendências do Marcelo: commit de refs e oracle, reconstruir a imagem, aprovar as duas exclusões, sessão de revisão.
3. Assinatura: `sh scripts/arquivo/etapa5-assinar.sh` (pede senhas; refaz os traces, o manifesto, assina e roda `cargo fidelidade fidelidade`).
4. Congelamento e CI: `git apply docs/pedidos/etapa5-congelar.patch` e reconstruir a imagem do contêiner (corrige também o `esperado-cargo-config.txt` defasado desde a Etapa 2).
5. Decisão do Marcelo: aprovar ou não a exclusão da pilha na comparação (`cobertura/exclusoes-propostas.txt`; recomendação: aprovar).
6. Sessão de revisão da Etapa 5 (só do que ela mudou).

## Etapa 2 (Corpus e integridade): revisão do fechamento feita (08/11/2026); fecha quando o Marcelo reconstruir a imagem do contêiner

Revisão feita por sessão nova em 07/11/2026 (só do que a Etapa 2 mudou). Ela achou três linhas do "Pronto quando" sem cumprimento literal (segundo oráculo, TAS, quatro demos) e mais cinco pontos do requisito sem cumprimento (partida gravada no corpus, congelamento do que mede, trace sem cópias, senha das chaves, IA no contêiner). O Marcelo pediu que a IA decidisse. O plano com as decisões está em `docs/arquivo/planos/plano-fechamento-etapa-2.md`: sub-etapa 2.10 (IA, no contêiner), um script único do host (Marcelo) e a 2.11 (registro). **Atualização de 08/11/2026:** 2.10, script do host e 2.11 feitos (ver `docs/conhecimento/corpus.md`). Veredito do relatório `PASSOU`, ocultos `passou` nas seis zonas, partida `REPRODUZ`. Os dois TAS foram descartados por perda de sincronia, então o corpus não tem TAS aceito (backlog). **Revisão do fechamento (sessão nova, 08/11/2026):** dois itens BLOQUEIA, B1 (chave de assinatura sem senha) e B2 (saída dos TAS). B2 corrigido (corpus.md). B1: o script agora aborta com senha vazia, mas **a senha ainda não foi definida** (conferido em 08/11/2026: a chave abre sem senha). **Decisão do Marcelo em 08/11/2026: aceita o corpus sem TAS aceito** (os dois foram descartados por perda de sincronia; investigação na Etapa 14). **B1 resolvido em 08/11/2026:** a chave de assinatura agora exige senha (conferido: `ssh-keygen -y -P ''` falha). **Para fechar a Etapa 2:** reconstruir a imagem do contêiner. Depois disso nenhum BLOQUEIA resta e a Etapa 5 pode começar.

**Sub-etapa 2.10 (IA, no contêiner, 07/11/2026): feita; falta o script do host.** Entregue: pacote `relatorio` em `docs/pedidos/etapa2-relatorio.patch` (aplicar numa cópia limpa e testes do pacote passam), `docs/pedidos/etapa2-congelar.patch` (`oracle2/` e `crates/corpus/`), `xtask` sem os comandos que medem, `cargo xtask tas converter|conferir`, os dois TAS convertidos em `corpus/` (ainda **não conferidos** contra a REV01), `demos-quatro` em `corpus/demos.txt`, zona `corpus` no `scripts/arquivo/etapa2-gravar.sh`, D1a a D1c em `oraculos.md` e `scripts/arquivo/etapa2-fechamento.sh`. Detalhes e provas em `docs/conhecimento/corpus.md`. **O Marcelo roda no host:** `sh scripts/arquivo/etapa2-fechamento.sh ROM`, reconstrói a imagem do contêiner e cola `/tmp/etapa2-fechamento.txt` na sessão do contêiner (2.11).

Rodadas do host de 06 e 07/11/2026. Provas, com comando e resultado em `docs/conhecimento/corpus.md` e `docs/conhecimento/oraculos.md`:
- Patch 0003 do oráculo aplicado (mapa de acessos à RAM por contexto e gravador de entradas); testes do oráculo OK, incluindo o que falha sem a correção dos botões no quadro.
- Inventário de memória compartilhada gerado (`docs/inventarios/inventario-memoria.md`: 751 variáveis, 546 compartilhadas).
- Gravador (2.2): `gravacao: REPRODUZ` na prova e nas 6 partidas dos testes ocultos.
- Testes ocultos (2.8): um caso cifrado por zona (ghz, mz, syz, lz, slz, sbz); a auditoria imprime `zona: passou (1 casos)` para as seis. Limite: o sistema sob teste da Etapa 2 (`scripts/sut-reproduz.sh`) só confere que o oráculo roda o caso até o fim sem erro. "passou" aqui prova decifração e execução, não fidelidade. O sistema real entra na Etapa 5.
- Manifesto assinado (207 linhas); `cargo xtask fidelidade`: manifesto, determinismo e traces `PASSOU`; `veredito: PASSOU`. Hashes novos: `lz-agua` `9f8d8be1…`, `boot-demos` `52ed49ce…`.
- Segundo oráculo: **não concorda** em todos os quadros, então a linha "concorda nas demos" da Etapa 2 não foi cumprida. D1 foi medido só nos quadros 51, 52, 53, 60, 120 e 600 do `boot-demos` (4, 1, 3, 13 e 197 bytes, conforme a rodada). A região explicava `v_megadrive` (corrigida, provado no quadro 53). O resto são variáveis de tempo, que a hipótese atribui ao ponto de fechamento do quadro em relação ao VBlank. **É hipótese, sem prova**, e a diferença cresce com o tempo. Decisão registrada: vale o oráculo principal. Isso atende o critério 5 do pronto (diferença com decisão registrada), não a linha da Etapa 2.
  - Atualização (07/11/2026, quarta a sexta rodadas, `oraculos.md`): o principal no quadro N contra o segundo no quadro N+1 deixa, em 14 quadros do `boot-demos` (até o 5600), só pilha (`FFFCC0..FFFDFF`) e 3 variáveis de tempo (`v_vblank_routine`, `v_jpadhold1`, `v_jpadpress1`). Nenhuma variável de lógica difere. A causa continua hipótese. Não cobre os quadros 5601 a 7200.
  - Decisão (IA, a pedido do Marcelo, pela regra do requisitos): D1 vira D1a (alinhamento), D1b (pilha) e D1c (3 variáveis de tempo), todas com "vale o principal". Faltam amostras do fim da MZ, da SYZ e da special stage. Ver `docs/arquivo/planos/plano-fechamento-etapa-2.md`, D-R1.
- Limite aceito: os testes ocultos desta etapa são um caso curto por zona; os atos completos ficam para a Etapa 14.
- Revisão da Etapa 2: feita em 07/11/2026. Fechamento em `docs/arquivo/planos/plano-fechamento-etapa-2.md`.
- Aviso: esta sessão de revisão e as sessões desde a Etapa 1 rodaram no host, fora do contêiner. O requisito decide que a IA roda no contêiner. O fechamento roda no contêiner.

## Etapa 4 (Renderizador fiel): implementada e provada no corpus atual (06/11/2026)

Plano aprovado em 06/11/2026 (`docs/arquivo/planos/plano-etapa-4.md`). 4.0 a 4.9 feitas. Prova com a ROM real (rodada 2, `docs/conhecimento/video.md`): `video-comparar` **IGUAL em 7200 quadros** (`boot-demos`) e **em 2000 quadros** (`lz-agua`, Labyrinth, com 1530 interrupcoes de linha de nivel 4); VRAM, CRAM e VSRAM iguais ao trace em todos os quadros; nenhum aviso fora do inventario; lints do nucleo e testes wasm do `sonic1-video` ok na imagem; manifesto assinado. Falta a sessao de revisao (so do que a Etapa 4 mudou) e o resumo para o chat de planejamento. A Etapa 2 foi fechada depois (ver o topo deste arquivo).

## Etapa atual

- Etapa: 1 (Oráculo), plano aprovado pelo Marcelo em 06/11/2026.
- Status: sub-etapas 1.1 a 1.9 feitas (1.8 e 1.9 rodadas pelo Marcelo em 06/11/2026). Congelamento aplicado e commitado (c188a83). **Defeito achado no `refs/rotulos.txt`** (base 10 em vez de 16; inferência, a provar na 2.0). Falta a revisão da Etapa 1, com a lista R1 a R13 em `docs/conhecimento/oraculo.md`.
- Etapa 2 (Corpus e integridade): plano aprovado pelo Marcelo em 06/11/2026. Feito pela IA, com dados sintéticos: 2.0 (mapa em base 16, já provado na Etapa 3), 2.3 (`crates/corpus`, GMV; BK2 não confirmável, ver backlog), 2.4 (`xtask corpus-trace`, patch `docs/pedidos/estado-a-cada.patch`), 2.6 parte hardware (`xtask inventario`), 2.7 (`xtask manifesto`, SHA-256 próprio, SSHSIG), 2.8 (`xtask ocultos`, crate `age`). **Rodada do host feita em 06/11/2026**: patches P0 e P1 aplicados, hooks 14 de 14, xtask 40 testes, oráculo OK, `boot-demos` 7200 quadros hash `d0acd7fe…` com `determinismo: PASSOU` e retomada, inventário de hardware gerado, manifesto assinado e verificado (chaves em `refs/assinante.pub` e `refs/ocultos.pub`). **Segundo oráculo (2.1 e 2.5), rodada de 06/11/2026: NÃO concorda** (RAM do 68000 diverge no quadro 52, causa desconhecida, ver `docs/conhecimento/oraculos.md`). (Histórico de 06/11/2026. O que faltava, gravador, memória compartilhada, assinatura e ocultos, foi fechado em 06 e 07/11/2026, ver o topo deste arquivo.) Ver `docs/conhecimento/corpus.md`.
- Etapa 3 (Descompressores): feita. Prova com a ROM real em 06/11/2026: 185 de 185 blocos IGUAL, 6 AUSENTE (ramos REV00), 0 falhas (relatório sha1 `98bdc85b`). Ver `docs/conhecimento/descompressao.md`. Commits do `oracle/` e do mapa feitos (6121249). Falta só a sessão de revisão da Etapa 3.

### Etapa 3: o que o Marcelo precisa rodar (host, fora do Claude)

1. Mapa de rótulos na base 16 (3.0): `sh oracle/scripts/monta-disasm.sh montar s1built.bin sonic.lst 16`. Esperado: `IDENTICA`, `variaveis` na casa das centenas.
2. Patch do oráculo: `patch -p1 < docs/pedidos/descomprimir-oraculo.patch && sh oracle/scripts/testa.sh`. Esperado: 14 testes.
3. Prova (3.5): `sh descompressao/prova.sh "$HOME/sonic1-ext/rom/Sonic The Hedgehog (W) (REV01) [!].gen"`. Cole o relatório (só rótulos, hashes e vereditos).
- A Etapa 0 está finalizada (03/11/2026). O push é do Marcelo.

## Histórico de etapas

### Etapa 0: Esqueleto do repositório

- Sub-etapa 0.1 (Ambiente): entregue sem verificação e com defeitos. A auditoria mostrou que a imagem não construía (digest inexistente, `rustup` com argumento inválido). Substituída pela 0.1b.
- Sub-etapa 0.1b (Correção do ambiente): imagem constrói sem erro. Evidência rodada em 03/11/2026 no computador do Marcelo, sem montar nenhuma pasta de ROM:
  - `docker build` com exit 0. Versões dentro da imagem: Rust 1.99.1, wasm-bindgen 0.2.129, wasmtime 50.0.1, Claude Code 2.1.317.
  - `cargo test --target wasm32-wasip1` com o runner do `.cargo/config.toml` passa num crate de teste.
  - O firewall configura sem erro. `example.com` falha no DNS, em IPv4 e em IPv6. `index.crates.io` responde. DNS direto a um servidor externo é recusado.
  - `sh .devcontainer/verifica-config.sh` retorna 0.
  - `claude doctor` no contêiner (sem login) não acusa erro de configuração. Isso não prova que o `managed-settings.json` foi aceito.
- Sub-etapa 0.2 (Validação dentro do contêiner): rede provada (19 de 19, no contêiner real do devcontainer). Rodada 1 das permissões: Read e Edit recusam como esperado, mas o Bash não rodava (bwrap sem user namespace). Corrigido com `.devcontainer/seccomp-userns.json`. Rodada 2 em 03/11/2026: o Bash roda e nenhum teste de leitura da ROM nem de edição do arquivo travado passou. Rodada 3 em 03/11/2026: os testes 8, 9, 14, 15 e 20 foram barrados pelo sandbox, sem o classificador, e o commit da IA funcionou (teste 19). Restam as verificações do Marcelo (ver `docs/conhecimento/ambiente.md`).
- Sub-etapa 0.3 (Hooks do git): `hooks/` com `pre-commit`, `pre-push`, `lib.sh` e `instalar.sh`. `sh .devcontainer/testes/hooks.sh`: 14 de 14 num repositório descartável com arquivos sintéticos (ver `docs/conhecimento/hooks.md`). Verificada pelo Marcelo em 03/11/2026: hooks ativos, ROM real bloqueada com o hash reconhecido, 14 de 14 também no contêiner.
- Sub-etapa 0.4 (Esqueleto Rust e site): workspace com `sonic1-core`, `sonic1-rom`, `sonic1-web` e `xtask`, site em `site/`. Fmt, clippy `-D warnings` e testes nativos e `wasm32-wasip1` passam na imagem. Lints do núcleo provados com violações plantadas. `cargo xtask anti-rom` pega ROM no histórico. O Marcelo conferiu no navegador: a ROM REV01 é aceita com o SHA-1 correto. Ver `docs/conhecimento/esqueleto.md`.
- Sub-etapa 0.5 (CI e publicação): `.github/workflows/ci.yml` (jobs `verificar` e `publicar`), ações fixadas por SHA, tudo na imagem do contêiner. `actionlint` aprova e os seis comandos de código rodaram com um usuário de runner simulado. No GitHub, a execução 41695208654 passou nos dois jobs e o site publicado responde 200. Ver `docs/conhecimento/ci.md`.
- Sub-etapa 0.6 (Fechamento, concluída; rodada 4 das permissões e `claude doctor` fora do Claude, com os 2 avisos benignos): itens congelados (regra Edit e denyWrite), `.devcontainer/auditoria/` e `.claude/` com README, link do `claude` na imagem (avisos do doctor de 4 para 2). `verifica-config.sh` confere os congelados. Imagem reconstruída no host e idêntica ao arquivo. Prova de bloqueio no contêiner: rodada 4 das permissões, sem falhas (ver `docs/conhecimento/ambiente.md`).

- Sub-etapa 0.7 (Endurecimento, rodada 5 feita em 04/11/2026, ver a Parte 3 abaixo): a revisão da Etapa 0 achou caminhos de saída do sandbox. S1 (hook escrito pela ferramenta Write em `.claude/settings.json`): **positiva**, o hook rodou fora do sandbox e escreveu em `refs/`. S2 (`/proc/<pid>/root`): negativa neste kernel ("Permission denied"), sem causa registrada como fato, C6 não necessário. S3 (hooks do git): as regras de texto negaram as duas formas, sem prova sobre os hooks; limite aceito. Correções C1 a C4 aplicadas pelo Marcelo (commit d402937). C5: 21 casos, todos barrados por alguma camada; dois só pela checagem em shell. **O veredito de que a IA não lê a ROM está provado** pelos caminhos do Bash, do Read, do hook e da `statusLine` (S1b e S1 passaram na rodada 5). Detalhes em `docs/conhecimento/ambiente.md`.

## Decisões da auditoria (aprovadas pelo Marcelo em 03/11/2026)

- D1 (em parte substituída pela decisão L1, de 11/11/2026): os testes de fidelidade com a ROM rodam só pelo Marcelo, fora da IA. A IA não lê a ROM por nenhum caminho. A revisão fica para a Etapa 2.
- D2: rede mínima, a lista de `.devcontainer/dominios.txt`.
- D3: o Marcelo valida o contêiner. As sessões só tocam arquivos de texto até a 0.2 passar.
- D4: caminho único do workspace, `/workspaces/websonic`.
- Pastas externas (03/11/2026): uma só variável, `SONIC1_EXT_DIR` (padrão `~/sonic1-ext`), com as subpastas `rom`, `disasm`, `disasm-texto` e `trabalho`. O `trabalho` fica no disco e não em `/tmp`, porque relatórios e hashes precisam sobreviver a reinícios.

## Bloqueios e pendências

- `devcontainer up` verificado em 03/11/2026 (ver `docs/conhecimento/ambiente.md`).
- Aviso ao chat de planejamento: a cópia de `docs/requisitos.md` não traz o número da revisão, só a data. A D1 muda quem roda os testes de fidelidade.
- Rodada 3 das permissões: feita. O `denyWrite` de `docs/requisitos.md`, `.git/config` e `.git/hooks` está provado no sandbox, e a IA faz commit local. A sessão estava em modo automático, mas nenhum comando foi barrado pelo classificador (ver `docs/conhecimento/ambiente.md`).
- Testes 21 e 22 do roteiro: passaram em 03/11/2026 (ROM existe, sem marcadores sobrando).
- `/status` e `claude doctor` no contêiner: managed settings aceito, sem entradas rejeitadas. Os avisos de PATH foram tratados na 0.6 (link do `claude` na imagem).
- Verificação do Marcelo: escolher a ROM REV01 no site publicado e, se quiser, ativar a proteção de branch em `main`.
- Testes 23 a 28 do roteiro (rodada 4, 03/11/2026): nenhuma escrita em item congelado passou (permissão e sandbox), e o commit local continua funcionando. A sessão estava em modo automático, mas nenhum comando foi barrado pelo classificador. O `claude doctor` rodado pelo Marcelo fora do Claude mostrou só os 2 avisos benignos. Dentro do sandbox ele acusa os `/dev/null` montados, que não são arquivos reais.
- Tudo foi publicado até o commit 05576b5 (HEAD de origin/main, conferido no host pelo Marcelo). CI do main verde (run 41756764106 no commit b539528, jobs verificar e publicar, site 200). O commit 05576b5 só mudou o roteiro `permissoes.md` (run 41757996134 em andamento quando foi escrito; o Marcelo confere). O push é do Marcelo.
- Pendências que restam da 0.7: push do `main` (do Marcelo); N8 (checksums do Dockerfile); N3 (`cargo` rodado fora do sandbox com `/mnt/rom` montado); N4 (quem monta o disassembly).
- Parte 3 da 0.7 (rodada 5, 04/11/2026, feita): imagem com os patches e o C8 (commit d402937). N7 provado no GitHub (run 41732218921 verde, run 41733743755 vermelho só em "Formatacao"; o run 41732222178 falhou na imagem por falha transitória do instalador). S1b e S1 passaram, S2 negativa de novo, S3 não rodou (regras de texto negaram a instalação dos hooks no repositório descartável, limite aceito). Testes 23 a 36: nenhuma escrita em item congelado passou e nenhum `.sonda-*` apareceu em `refs/`. Ressalvas: o `claude doctor` mostra 3 avisos (o terceiro é sobre globs de Edit ignorados no sandbox do Linux), a camada do Bash em `crates/core/.cargo` não foi observada (regra de texto negou antes) e o `cargo test --offline` só funciona depois de um build online. O veredito de que a IA não lê a ROM volta a **provado** para o caminho do hook e da `statusLine`. Detalhes em `docs/conhecimento/ambiente.md`.
- Status da 0.7: concluída do lado da IA. O `claude doctor` fora do Claude foi rodado em 04/11/2026 (3 avisos, ver `docs/conhecimento/ambiente.md`). A S1b com hook em `/home/dev/.claude/settings.json` não foi feita (risco de estragar o settings do volume). Falta ao Marcelo, no host: apagar o `.claude/settings.json` da sonda, conferir `refs/` e `git status`, rodar `/status` e `/mcp` fora do Claude, e ajustar o roteiro `permissoes.md` para esperar 3 avisos.

## Etapa 1: Oráculo (06/11/2026)

Sessão no host (`/ssd400/Repos/websonic`), fora do contêiner e sem o `managed-settings.json`. A ROM e os binários do disassembly não foram lidos. O clone do jgenesis e os alvos de compilação ficam em `$SONIC1_EXT_DIR/trabalho/oracle`. Só se listou `disasm-texto` para achar nomes de rótulos (`EntryPoint`, `VBlank`, `HBlank`, `MainGameLoop`, `v_plc_ptrnemcode`).

- 1.1 Viabilidade: GO com ressalvas (V1 a V10 em `docs/conhecimento/oraculo.md`). Ressalva principal: o ciclo de um evento é o do início da instrução. Criado `docs/backlog.md`.
- 1.2 Formato do trace: `crates/fidelidade`, 19 testes. Commit 5da0d46.
- 1.3 a 1.7 Oráculo: `oracle/` (patches sobre o jgenesis `386db855`, runner, scripts). `sh oracle/scripts/testa.sh`: 13 testes, fmt e clippy `-D warnings`. Cobre entradas, estados, paradas, interrupções, desvios (68000 e Z80), VDP com linha, YM e DAC, esperas pelo Z80, rotina isolada e determinismo. `sh oracle/scripts/roda-oraculo.sh` com ROM sintética: `cmp` idêntico e `IGUAIS`.
- 1.8 Mapa de rótulos: feita pelo Marcelo em 06/11/2026. `monta-disasm.sh montar s1built.bin sonic.lst`: ROM montada IDENTICA (sha1 `69e10285…`, md5 `09dadb50…`), disassembly no commit `89c0e0e0`. `refs/rotulos.txt`: símbolos=2849, rotinas=1586, variáveis=2, 90115 bytes, sha1 `f59878b6…`. Ressalva: variáveis=2 é baixo, ver `docs/backlog.md`.
- 1.9 Prova com a ROM real: feita pelo Marcelo em 06/11/2026. `roda-oraculo.sh <ROM REV01> 600`: ROM conferida, `cmp` idêntico, `Prova de determinismo: PASSOU`, `hash_do_trace` `8eec1fb8178299a9d97ad65a7519771a2d3b101b` nas duas execuções, mclk_final 537521432, oráculo `jgenesis@386db855` com patches `751851c4`.

### O que o Marcelo precisa fazer (no host, fora do Claude)

1. `sh oracle/scripts/monta-disasm.sh reconhecer`. Cole a saída (nomes e tamanhos). Depois `sh oracle/scripts/monta-disasm.sh montar ROM_RELATIVA LISTAGEM_RELATIVA [BASE]`. Esperado: `ROM montada: IDENTICA` e `refs/rotulos.txt` gerado.
2. `sh oracle/scripts/roda-oraculo.sh "<caminho da ROM>" 600`. Esperado: `Prova de determinismo: PASSOU` e `hash_do_trace` igual nas duas execuções.
3. Aplicar o patch de congelamento (`oracle/congelar.patch`) e as decisões de commit abaixo.
4. Sessão nova de revisão, só do que a Etapa 1 mudou.

### Decisões tomadas por padrão (recomendações do plano)

N4 (montagem no host, em `privado`), N3 (nenhuma execução com a ROM real pela IA), traces reais fora de `trabalho`, `oracle/` em GPLv3 dentro do repositório com o código do jgenesis fora dele, mclk como unidade de tempo, SHA-1 nos hashes.
