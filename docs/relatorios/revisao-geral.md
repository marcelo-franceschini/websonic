# Revisão técnica geral do WebSonic (26/11/2026)

Revisão crítica de todo o workspace, do site, dos hooks, da CI e da documentação. Nenhum código foi alterado. A base é o `HEAD` `3865bc1` mais o trabalho de widescreen ainda não commitado (6 arquivos modificados e `crates/console/tests/centro_widescreen.rs`).

## Como a revisão foi feita

**Leituras.** `docs/requisitos.md` inteiro, `docs/estado.md`, `docs/arquitetura.md`, o índice da base e os tópicos `recomp.md` e `sintese.md`. Código lido por amostragem dirigida: `core` (memória, `abertura/mod.rs`, `desenho.rs`, cobertura), `console`, `web`, `video` (renderizador e camadas), `audio` (cabeçalho do FM), `audio-saida`, `recomp`, `xtask`, site, hooks e CI.

**Limites.** A decisão L1 está inativa, então a ROM e os binários do disassembly não foram lidos. Os 22 testes que pedem a ROM (`#[ignore]`) não rodaram. As medidas de alocação por quadro e de tempo do Wasm não foram refeitas: valem as do `docs/estado.md`. Não consultei código de emuladores nem de oráculos. O caminho o antigo diretório de disassembly do contêiner não existe no host; li uma única rotina `.asm` (`DrawBG_RowForBGIndex`, em `$SONIC1_EXT_DIR/disasm-texto/_inc/Level Drawing (REV01).asm`) para conferir o achado E2. Nada dela foi copiado.

**Comandos e resultados (host, Rust 1.100.0 do Arch).**

| Comando | Resultado |
| --- | --- |
| `cargo test --workspace` | 580 passaram, 0 falharam, 22 ignorados, 68 binários. 70 s na primeira rodada, 64 s na segunda |
| `cargo clippy --workspace --all-targets` | 1 aviso de código (`camadas.rs:493`, do diff) e 3 de dependência sem uso |
| `cargo clippy ... -- -W clippy::pedantic` | 1.307 avisos únicos, 650 deles no `core` |
| Lints da CI (`-D warnings` e os `-F` de `lints-core.sh`) em core e video | Falha só em `camadas.rs:493`, do diff |
| Os mesmos lints em `sonic1-audio` | Passa |
| `cargo fmt --all -- --check` | Falha em `camadas.rs:490-494`, do diff |
| `sh .github/checa-core.sh` | Falha no host, por causa de `sonic1-ext/` dentro do repositório (S2) |
| `sh .github/anti-rom.sh` | OK, 3.988 objetos do histórico |
| `npm test` | 62 de 62, em 0,84 s |
| `cargo tree` | Sem ciclos. `core`, `video` e `audio` sem dependências. Só `wasm-bindgen` de fora |
| `git hook run pre-commit` | "O hook foi ignorado porque não está definido como executável" (S1) |

**Legenda.** Prefixos dos achados: S segurança, E escopo, A arquitetura, D design, R Rust, C clean code, N regras do núcleo, T testes, DS desempenho, B build e CI, DOC documentação, PR proveniência. P1 a P5 são as propostas da seção 3. Severidade: **alta** (risco à integridade da ROM, à fidelidade provada, a um critério de pronto, ou conflito com o requisitos), **média** (dívida que já custa tempo ou esconde defeitos), **baixa** (clareza, estilo, ganho pequeno). Esforço: **P** (até meio dia), **M** (uma a três sessões), **G** (uma etapa ou mais). Base: **F** (fato verificado por comando ou leitura), **O** (opinião), **I** (incerto, precisa de verificação).

## 1. Resumo executivo

**Estado geral.** O núcleo de engenharia é sólido. O `core` não tem dependências nem `unsafe`, os lints estritos passam (os 144 erros antigos sumiram), a direção das dependências está limpa (vídeo e som não dependem do núcleo) e 580 testes passam. O caminho web é bem feito: imagem e áudio saem sem cópia da memória do Wasm. A CI fixa ações por SHA e roda o anti-ROM antes de construir qualquer coisa.

O problema está em volta do núcleo. As guardas de processo que o requisitos considera essenciais estão desligadas ou contornadas no host. O escopo andou à frente do plano: código das etapas 9 a 12 e de fases futuras entrou sem prova no oráculo e sem decisão na fonte. E as ferramentas que provam a fidelidade (cobertura, bugs injetados, guardas com a ROM) não alcançam a maior parte do jogo.

**Os 5 problemas mais importantes.**

1. **Os hooks do git estão desligados desde 19/11 (S1).** O commit `8c88653` tirou o bit de execução de `hooks/pre-commit` e `hooks/pre-push`, e o git ignora hook não executável. A prova: quatro commits entraram direto na `main` depois da regra que bloqueia isso. Somado à leitura da ROM liberada sem o detector da L1 (S3), hoje não há nenhuma guarda local de saída.
2. **O diff de widescreen quebra o caminho fiel em 320 pontos (E2).** Duas mudanças em `desenho.rs` alteram as escritas na VDP em qualquer largura. O teste novo não pega isso, porque compara o núcleo alterado com ele mesmo (T4). O diff também quebra `fmt` e o clippy da CI.
3. **ROM, disassembly e testes ocultos estão dentro da pasta do repositório (S2).** `sonic1-ext/` tem 16 GB e é uma cópia separada de `$SONIC1_EXT_DIR`. Isso viola a camada 1 da proteção e, junto com as sessões no host (S4), deixa as travas do contêiner sem efeito.
4. **Cobertura e bugs injetados não alcançam a lógica do jogo (T1).** Há 164 decisões instrumentadas: 155 no driver de som e 9 em dois descompressores. Os 88 arquivos de `abertura` (32.696 linhas, cerca de 2.500 `if` e `match`) não têm nenhuma. Os critérios 2 e 3 do pronto dependem disso.
5. **Há conflitos abertos com o requisitos (E1, E3, E4).** O crate `recomp` é um tradutor automático do 68000 com registradores como estado, o que o requisitos proíbe. Widescreen, save states, CRT, volumes por canal, toque e um site muito além do "mínimo" entraram antes do nível 2. A base de conhecimento cita decisões que não estão na fonte. **Exige decisão do Marcelo.**

## 2. Tabela de achados

### Segurança e integridade

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Hooks | `hooks/pre-commit:1`, `hooks/pre-push:1` (modo `100644` desde `8c88653`) | O git ignora os dois hooks. Os commits `4f04760`, `b357d53`, `3de90aa` e `3865bc1` entraram direto na `main`, o que `hooks/pre-commit:5-15` bloquearia. O mesmo commit tirou o bit de `.devcontainer/*.sh`, `.github/rodar-na-imagem.sh` e `oracle/scripts/*.sh`. | Marcelo: devolver o modo `755` e commitar. Acrescentar a `.devcontainer/testes/hooks.sh` um caso que falhe se o bit sumir. | alta | P | F |
| S2 | Pastas | `sonic1-ext/` na raiz; `.gitignore:63` | Cópia com `rom/`, `disasm/`, `ocultos/`, `privado/` (2,2 GB) e `trabalho/` (14 GB) dentro do repositório. É outra pasta, não a de `$SONIC1_EXT_DIR` (`~/sonic1-ext`, inode diferente). Viola a camada 1 (`requisitos.md:164`) e quebra `checa-core.sh` no host. | Marcelo: apagar a cópia interna e usar só a externa. | alta | P | F |
| S3 | ROM | `CLAUDE.md:24`; `docs/estado.md:53`, `:109` | A leitura da ROM foi liberada em 17/11 com a L1 inativa. `hooks/detector` não existe. Com S1, nenhuma guarda local procura trechos da ROM. Só o anti-ROM da CI protege, e ele só pega a ROM inteira pelo hash. | Ativar a L1 com os patches de `docs/pedidos/`, ou suspender a leitura até lá. **Exige decisão do Marcelo.** | alta | P | F |
| S4 | Processo | `.devcontainer/managed-settings.json` (regras em `//workspaces/websonic/...`) | As travas de edição só valem no contêiner. As sessões rodam no host (esta também), e o `8c88653` mudou arquivos de `hooks/`, `.github/`, `.devcontainer/` e `oracle/`, todos congelados. | Rodar a IA só no contêiner, como `requisitos.md:197` decide, ou criar travas equivalentes no host. **Exige decisão do Marcelo.** | alta | M | F |
| S5 | Git | `.gitignore` (sem `site/pkg/`) | `site/pkg/` (Wasm de 566 KB) aparece como não rastreado. Um `git add .` o põe no commit. | Marcelo: acrescentar `site/pkg/` ao `.gitignore`. | baixa | P | F |

### Escopo e requisitos

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E1 | Escopo | `crates/recomp/src/lib.rs:1`, `gerador.rs:1-5`, `runtime.rs:131-133` | Recompilador antecipado do 68000 para Rust, com `Estado { d: [u32; 8], a: [u32; 8] }`. O requisitos proíbe tradutor automático e registradores como estado (`requisitos.md:111`, `:205`, `:311`). `docs/conhecimento/recomp.md:14` cita uma decisão contrária que não está na fonte. Nenhum crate do jogo usa o `recomp`. | Levar a decisão à fonte ou remover o crate. **Exige decisão do Marcelo.** | alta | P | F |
| E2 | Fidelidade | `crates/core/src/abertura/desenho.rs:156-160` e `:495-496` (diff) | No título, o bloco 31 de cada faixa do fundo passa a ler X+480 em vez de X+496. Em `DrawBG_RowForBGIndex`, o ramo com índice diferente de zero passou a começar em X = 0 com 32 blocos. No `.asm`, esse ramo começa em X = -16 e usa `DrawBlocks_LR` (largura da tela mais duas colunas, 22 blocos). Nenhuma das duas mudanças depende da largura, então as escritas na VDP mudam também em 320. | Não commitar assim. Condicionar à largura maior que 320 e provar com `guarda_rom`. Widescreen é a fase futura 2: **exige decisão do Marcelo.** | alta | P | F |
| E3 | Escopo | `site/index.html:219-220`, `:305`, `:384`; `site/saves.js:1`; `crates/console/src/lib.rs:511-587` | Fases futuras já implementadas: widescreen (2), save states (6), CRT (3) e volumes por canal (4). Mais controles de toque e interface de celular, fora do escopo (`requisitos.md:29`). O requisitos diz que nada disso começa antes do nível 2 (`requisitos.md:257`). | Aceitar na fonte, esconder atrás de toggles desligados ou remover. **Exige decisão do Marcelo.** | alta | M | F |
| E4 | Escopo | `site/` (cerca de 4.300 linhas de JS sem testes, 1.795 de CSS, 549 de HTML); `server.mjs`; `package.json` | O requisitos pede "um mínimo de HTML e JavaScript só para carregar o WebAssembly" (`requisitos.md:140`, `:330`). Há PWA, service worker, servidor Node e 20 arquivos de teste em JS. | **Exige decisão do Marcelo.** | média | P | F |
| E5 | Processo | `docs/estado.md:208-213`; commits de 15 a 19/11 (ex.: `e7a46d8`, `74d4887`, `8e5190c`, `c1d5fa2`) | Zonas, chefes, special stage e finais entraram sem plano de etapa, sem prova no oráculo e sem registro no estado. O estado ainda diz "Etapa atual: 1". | Registrar esse código como rascunho não provado e reabrir as etapas 9 a 12 pelo ciclo. | média | P | F |

### Arquitetura

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | Módulos | `crates/core/src/abertura/mod.rs:1`, `:16-76`; `crates/core/src/jogo.rs:1-5` | O módulo `abertura` ("Etapa 7: do ligar à primeira demo") guarda o jogo inteiro: 59 módulos públicos, com chefes e zonas. A fachada `jogo` só reexporta, então cada item tem dois caminhos. | Mover os arquivos para `jogo::{sistema, telas, sonic, chefes, badniks, zonas}` e deixar `abertura` como reexportação para os comparadores congelados (P1). | média | M | F |
| A2 | Fronteiras | `crates/core/src/lib.rs:9-19` | O barramento genérico (memória, operações do 68000) e a lógica do Sonic 1 estão no mesmo crate. O requisitos quer as peças genéricas separadas (`requisitos.md:12`). | Proposta P1. | média | G | O |
| A3 | Fronteiras | `crates/video/src/renderizador.rs:122-123`, `:210-217`; `camadas.rs:162`, `:381`, `:430`, `:460`, `:493` (diff) | O diff põe modos de jogo do Sonic (`0x00`, `0x04`) dentro do crate genérico da VDP. O código commitado do `video` está limpo. | Decidir as margens fora do renderizador. Ele recebe, no máximo, uma máscara de colunas. | média | P | F |
| A4 | Console | `crates/console/src/lib.rs:335-340`, `:343-350`, `:365` | `CapturasEventos` guarda uma `Ponte` inteira, com um `Renderizador`, só para acompanhar registradores. São cerca de 335 KB parados (VRAM 64 KB, tiles 128 KB, quadro 143 KB). | Extrair um `RegistrosDma` (os 24 registradores e a leitura do DMA) e usá-lo nos dois lados. | média | P | F |
| A5 | Fluxo | `crates/core/src/abertura/mod.rs:374`, `:385`; `crates/console/src/lib.rs:400-405` | As saídas chegam por `Box<dyn FnMut>` com `Rc<RefCell<...>>`. Funciona, mas esconde o fluxo e impede serializar o `Abertura`, que guarda a closure. | Proposta P2. | média | M | O |
| A6 | Console | `crates/console/src/lib.rs:604-757` | `executar_quadro_interno` tem 154 linhas. Mistura tempo nominal, Z80, DMA, agendamento de som, ganhos por canal e margens. | Separar em tempo nominal, agendador de som e realces (P2 e P4). | média | M | F |

### Design

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D1 | Acoplamento | `crates/console/src/lib.rs:542-566`, `:552`, `:760-762` | O console conhece a RAM do driver SMPS (`$F220`, `$F340`, `$F2B0` e outros) e o modo de jogo (`$F600`), como números crus e com indexação direta. O núcleo já tem `ram::V_GAMEMODE`. | Expor no núcleo consultas tipadas, como `modo_jogo()` e `trilhas_de_efeito()`. | média | P | F |
| D2 | Entrada | `site/entrada.js:127-129`, `:187-189`, `:212-214`; `site/sim-worker.js:166-167` | No título e na demo, A, B e C também ligam o Start. Os códigos secretos dependem de toques em C no título (`requisitos.md:46`). Pela leitura, o navegador não consegue fazê-los. Não testei com a ROM. | No modo fiel, mandar a entrada crua. O atalho vira opção. | média | P | I |
| D3 | Entrada | `site/entrada.js:131-136` | `cancelarOpostas` apaga esquerda com direita e cima com baixo. O original recebe os dois bits, então a entrada que o núcleo vê muda. | Opção desligada no modo fiel. **Exige decisão do Marcelo.** | baixa | P | F |
| D4 | Encapsulamento | `crates/core/src/abertura/mod.rs:335-371`; `crates/console/src/lib.rs:372`; `crates/console/tests/guarda_rom.rs:42` | `Abertura` e `Console` expõem campos `pub` (`mem`, `erro`, contadores, `ab`). Testes e console mexem direto na memória. | Acessores e uma struct `Diagnostico` separada. | baixa | M | F |
| D5 | Superfície | `core`: 403 `pub fn`, 749 `pub const`, 59 `pub mod` em `abertura/mod.rs` | A API pública é enorme porque os testes moram em crates separados. Toda refatoração vira quebra de API. | Feature `interno` para os crates de teste e `pub(crate)` no resto. | baixa | M | F |
| D6 | API | `crates/core/src/abertura/mod.rs:440-448`; `crates/console/src/lib.rs:589-592` | `forcar_special_stage` é gancho de teste na API de produção. | Pôr atrás da feature `diagnostico`. | baixa | P | F |
| D7 | API Wasm | `crates/web/src/lib.rs:153-156`; `crates/console/src/lib.rs:594-597` | `Jogo::quadro()` aloca 286 KB de RGBA por quadro. O site não usa (o worker lê `imagem_ptr`). | Tirar da exportação ou mover para teste. | baixa | P | F |

### Rust idiomático

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R1 | Erros | `crates/core/src/abertura/mod.rs:1481-1502` | `wb`, `ww` e `wl` descartam o `Result`, e `rb`, `rw` e `rl` devolvem 0 em `EnderecoImpar`. No 68000 isso é exceção de endereço. Um defeito do núcleo vira um zero silencioso. | Contar como `Aviso::EnderecoImpar`, igual aos outros avisos, sem mudar o valor devolvido. | média | P | F |
| R2 | Estouro | `crates/core/src/abertura/sbz_objetos.rs:54`; `boss_mz.rs:584` | `i16::abs()` sobre o resultado de `wrapping_sub`. Em `i16::MIN`, entra em pânico no debug e dá a volta no release. O lint de estouro não vê chamadas de método. | `wrapping_abs()`, que equivale ao `neg` do 68000. Lint em N2. | média | P | F |
| R3 | Duplicação | 18 definições de `fn s16` (ex.: `boss_mz.rs:25`, `badniks.rs:17`, `boss_fz.rs:899`); `crates/core/src/aritmetica.rs:27` | O mesmo auxiliar em 18 arquivos, embora `aritmetica::u16_para_i16` exista. Só um arquivo usa `aritmetica`. | Um auxiliar único, de preferência um trait de sinal para `u8`, `u16` e `u32`. | baixa | P | F |
| R4 | Idioma | `crates/core/src/abertura/ponte.rs:84-88` | `is_none()` seguido de `unwrap()`. | `let Some(a1) = find_free_obj(m) else { break };` | baixa | P | F |
| R5 | Pânico | `crates/core/src/abertura/fisica.rs:369`; `marble_fogo.rs:125` | `unreachable!()` no núcleo. O primeiro é seguro pela máscara. O segundo depende do chamador. | `match` sobre um enum, ou erro em `ErroAbertura`. | baixa | P | F |
| R6 | Tipos | `crates/core/src/abertura/ram.rs:178` (`V_LVLLAYOUT_BG: u32 = 0xFF_A440`); `crates/console/src/lib.rs:542` (`0xF220usize`) | Endereços do 68000 e deslocamentos na RAM convivem como inteiros sem tipo. É fácil usar um no lugar do outro. | Newtypes `End68k`, `DeslRam` e `EndZ80` (P5). | média | G | O |
| R7 | Números mágicos | `crates/core/src/abertura/ram.rs:103`; `crates/console/src/lib.rs:747`, `:759-762`; `site/entrada.js:128`; `camadas.rs:381` (diff) | O modo de jogo aparece como número em quatro lugares e duas linguagens. | `enum ModoJogo` no núcleo, com getter para o JS (P5). | baixa | P | F |
| R8 | Retornos | pedantic `unnecessary_wraps`: 63 casos (12 em `fisica.rs`, 11 em `boss_fz.rs`, 8 em `objetos.rs`) | Funções que sempre devolvem `Ok`. Parte é exigida pelo tipo `Passo` (`abertura/mod.rs:149`), parte não. | Revisar caso a caso. | baixa | M | F |
| R9 | Código morto | `crates/video/src/renderizador.rs:606-608` | `let _ = estourou;`: o valor é calculado e jogado fora. | Usar o valor ou tirar o retorno. | baixa | P | F |
| R10 | Duplicação | `crates/web/src/lib.rs:79-101` | `criar` e `criar_com_audio` repetem a validação. | `criar` chama `criar_com_audio(dados, 48_000.0)`. | baixa | P | F |

### Clean code

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C1 | Tamanho | pedantic `too_many_lines`: 40 funções acima de 100 linhas (ex.: `fisica.rs:999`, `objetos.rs:2161`, `som/driver.rs:1525`, `abertura/mod.rs:854`) | Funções longas no jogo e no driver. Parte espelha rotinas longas do original. | Quebrar nos sub-rótulos do original, citando o nome do rótulo. | baixa | M | F |
| C2 | Despacho | `crates/core/src/abertura/mod.rs:1363-1395` | Cadeia de `if let Modo::X = self.modo { return ... }`. | Um único `match self.modo`. | baixa | P | F |
| C3 | Referência | `crates/video/src/camadas.rs:166`, `:612`, `:810` | `desenhar_planos`, `desenhar_sprites` e `resolver_ponto` são `pub`, mas só os testes os usam. Os ramos de widescreen do caminho compacto não têm par na referência. | Módulo `referencia` sob `cfg(test)`. | baixa | P | F |
| C4 | Código morto | `xtask/src/gpu_comparar.rs:1` | Compara a "composição GPU" com a CPU, mas a composição de candidatos saiu (`docs/estado.md:54`). A doc não cita o comando. | Confirmar se ainda roda. Se não, remover. | baixa | P | I |
| C5 | Memória | `crates/core/src/abertura/mod.rs:350`, `:1355-1358` | `ignoradas_em` guarda um `String` por interrupção ignorada e nunca esvazia. No navegador cresce a cada carga de fase. | Contador por modo, ou só com a feature `diagnostico`. | baixa | P | F |
| C6 | Comentários | `crates/console/src/lib.rs:475`, `:594`; `crates/web/src/lib.rs:153` ("320 x 224"); `site/app.js:427` ("gerar site/pkg") | O xtask gera `dist/pkg`, e a largura já varia. | Atualizar. | baixa | P | F |

### Regras do núcleo

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N1 | Lints | `.github/lints-core.sh:43`; `.github/checa-core.sh:44`, `:69`, `:80` | Os `-F` e as checagens em shell cobrem só `core` e `video`. O `audio` declara as mesmas regras (`crates/audio/Cargo.toml:16-23`), mas um `#[allow]` ou um `f32` passariam. Hoje ele passa nos lints com `-F`. | Incluir `sonic1-audio` nos dois scripts (patch para o Marcelo). | média | P | F |
| N2 | Lints | `crates/core/Cargo.toml:22-33` | Lacunas: métodos aritméticos (`abs`, `pow`), `unwrap`, `expect`, `panic`, `unreachable`, indexação com pânico, `std::env`, tempo e threads. R2 é um caso real. | Acrescentar `unwrap_used`, `expect_used`, `panic` e `unreachable` como `deny`, e `disallowed_methods` para `i16::abs`, `i32::abs`, `std::env::var` e `Instant::now`. `indexing_slicing` como aviso. | média | P | O |
| N3 | Estado | `crates/core/src/memoria/mod.rs:122-123`, `:166-173` (diff) | O diff põe a largura da tela dentro de `Memoria`, a memória espelhada. É estado da camada moderna. | Passar a largura como opção explícita do núcleo (P4). | média | P | F |
| N4 | Ambiente | `crates/core/src/cobertura/mod.rs:64` | O núcleo lê `WEBSONIC_MUTANTE` do ambiente, só com a feature `mutacao`. Aceitável, mas é entrada fora do contrato "ROM mais botões". | Ver T2: a feature vaza para todos os testes. | baixa | P | F |
| N5 | Ponteiro | `crates/video/src/camadas.rs:274-275`; `crates/core/src/descompressao/kosinski.rs:147` | Há `wrapping_*` em `usize`. Todos partem de `u8` ou `u16` e não dão volta em 32 nem em 64 bits. O lint não barraria um caso que desse. | Aceitável. Se quiser rigor, `disallowed_methods` para `usize::wrapping_*`. | baixa | P | O |

### Testes

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T1 | Cobertura | `crates/core/src/cobertura/mod.rs:13-17`; `decisao!`: 155 em `som/driver.rs`, 5 em `kosinski.rs`, 4 em `enigma.rs`, 0 em `abertura/` e em `som/z80.rs` | Cobertura e bugs injetados não alcançam a lógica do jogo nem o programa do Z80. Os critérios 2 e 3 do pronto dependem disso. | Instrumentar por zona dentro de cada etapa. Um `xtask` que conte decisões por rótulo e compare com o mapa de decisões. | alta | G | F |
| T2 | Features | `crates/teste-descompressao/Cargo.toml:16-17` | Pela unificação de features, `cargo test --workspace` compila o núcleo com `cobertura` e `mutacao` para todos os testes (`cargo tree -e features`). Os testes do console e do vídeo não rodam o núcleo de produção. | Rodar os testes instrumentados num passo próprio, com `--features`, e tirar a dev-dependency com features. | média | P | F |
| T3 | ROM | `crates/console/tests/guarda_rom.rs:49-50` e mais 21 testes `#[ignore]` | Tudo que usa a ROM fica fora da CI e de qualquer comando local padrão. Foi assim que o E2 passou. | `cargo xtask guarda`, que roda os ignorados com `SONIC1_ROM`, como passo obrigatório de cada sub-etapa. | média | P | F |
| T4 | Widescreen | `crates/console/tests/centro_widescreen.rs:14-33` | Compara a imagem clássica com a ampliada, as duas do núcleo alterado. Não detecta regressão do caminho fiel. | Comparar com os hashes da `guarda_rom`. | média | P | F |
| T5 | Duplicação | `crates/console/tests/{alocacoes_rom, centro_widescreen, gameplay, guarda_rom, guarda_sintese}.rs`; FNV em `crates/console/src/lib.rs:322`, `tests/guarda_rom.rs:12`, `xtask/src/site.rs:11` | A leitura de `.s1in` está copiada em 5 testes, embora o `sonic1-corpus` leia o formato. O FNV aparece em três lugares. | Módulo `tests/comum/` e dev-dependency do corpus. | baixa | P | F |
| T6 | Tempo | `Cargo.toml` (sem perfil de teste) | A suíte leva 64 a 70 s. Com `opt-level = 1`: `fluxo_real` cai de 13,6 s para 2,4 s, `formatos` de 11,3 s para 1,3 s e `referencia` de 8,4 s para 1,1 s (medido). | `[profile.dev.package.<crate>] opt-level = 1` nos crates pesados, mantendo `overflow-checks`. | média | P | F |
| T7 | Tempo | `crates/recomp/tests/gerado.rs:25-31`; `novos_opcodes.rs:36` | Cada teste gera e compila um crate numa pasta temporária (6,5 s cada). | Depende da decisão de E1. | baixa | P | F |
| T8 | JS | `package.json:11-12`; `xtask/src/bench.rs:14-27` | Três listas de testes JS. O `xtask` não tem `gpu`, `modal-controles` e `pwa`. `auditoria-oraculo-web`, `desempenho-wasm` e `guarda-wasm` não estão em nenhuma. | Uma lista só, por padrão de nome (`node --test` com glob). | baixa | P | F |
| T9 | Fragilidade | `crates/console/src/lib.rs:832` (`assert_eq!(..., 134)`) | O teste depende da contagem exata de saídas e quebra a cada mudança legítima. A comparação com o observador antigo, logo acima, já basta. | Tirar o número. | baixa | P | O |

### Desempenho

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DS1 | Som | `crates/console/src/lib.rs:663-667` | As escritas do YM são espaçadas por heurística (1050 mclk por escrita, até um terço do quadro). A constante não tem origem documentada. | Documentar a medição, ou derivar do custo da rotina no nível 2. | baixa | P | F |
| DS2 | Saves | `site/saves.js:6`; `site/sim-worker.js:446-467` | O save state é o replay de todas as entradas desde o quadro 0, com limite de 2,16 milhões de quadros. Carregar uma hora de jogo refaz 216 mil quadros: a 1,5 ms cada, uns 5 minutos (cálculo). | Proposta P3. Save state é a fase futura 6: **exige decisão do Marcelo.** | média | G | F |
| DS3 | Pilha | `crates/core/src/memoria/mod.rs:136`; `crates/audio-saida/src/reamostrador.rs:26` | Arrays de 64 KB e 32 KB montados na pilha antes do `Box` (pedantic `large_stack_arrays`). | `vec![0; N].into_boxed_slice()` com `try_into`. | baixa | P | F |
| DS4 | Cópias | `crates/core/src/memoria/mod.rs:100-102` | `Memoria` deriva `Clone` e guarda a ROM num `Vec<u8>`. Cada clone copia 512 KB. | `Rc<[u8]>` para a ROM. | baixa | P | O |

### Build e CI

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | Toolchain | `rust-toolchain.toml:3`; `rustc 1.100.0 (Arch Linux)` no host | O host não tem `rustup` e ignora a versão fixada (1.99.1). Resultados locais podem divergir da CI. | `rustup` no host, ou tudo por `.github/rodar-na-imagem.sh`. | média | P | F |
| B2 | Imagem | `.devcontainer/Dockerfile:8-11` (sem binaryen nem Node); `xtask/src/site.rs:35-72` | O site do Pages sai sem `wasm-opt`, porque o `xtask` pula em silêncio, e a CI não pode rodar os testes JS. A doc diz que o site usa `wasm-opt`. | Binaryen e Node fixados na imagem, e o `xtask` falha se faltarem. | média | P | F |
| B3 | Cobertura da CI | `.github/workflows/ci.yml:62-66` | A CI não roda os testes JS. Em Wasm, só roda `core`, `rom` e dois crates de teste. `video`, `audio` e `console` também precisam dar o mesmo resultado em Wasm. | Acrescentar os passos (patch para o Marcelo). | média | P | F |
| B4 | Formatação | `crates/video/src/camadas.rs:490-494` (diff) | O diff quebra `cargo fmt --check` e o clippy com `-D warnings` (`manual_range_contains`). A CI reprovaria. | `cargo fmt` e `!(0..320).contains(&x)`. | baixa | P | F |
| B5 | Dependências | `crates/teste-som/Cargo.toml:10`; `crates/teste-descompressao/Cargo.toml:10` | `sonic1-core` como dependência normal sem uso na lib (aviso do cargo). | Mover para `[dev-dependencies]`. | baixa | P | F |
| B6 | Scripts | `.github/checa-core.sh:26-28` | O `find` não ignora pastas fora do git. No host, desce em `sonic1-ext/` e falha. | Usar `git ls-files` ou podar o que o `.gitignore` cobre. | baixa | P | F |
| B7 | Lints | `Cargo.toml:12-14` | `perf = "warn"` já vem em `all`. O pedantic inteiro dá 1.307 avisos, a maioria de estilo (`must_use`, docs). | Ligar só um subconjunto útil: `match_same_arms`, `redundant_else`, `semicolon_if_nothing_returned`, `unnecessary_wraps`, `cast_lossless`. | baixa | P | O |

### Documentação

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DOC1 | CLAUDE.md | `CLAUDE.md:24` | Diz que o detector em `hooks/detector` bloqueia o commit. A pasta não existe e a L1 não foi ativada. | Marcelo: corrigir o texto (arquivo congelado). | média | P | F |
| DOC2 | Estado | `docs/estado.md:208-213`, `:70`, `:85` | "Etapa atual: 1". Os "144 erros do clippy no core" já não existem. | Reescrever o topo com a etapa real e só as pendências vivas. | média | P | F |
| DOC3 | Arquitetura | `docs/arquitetura.md:79` | Diz que o `audio` segue as regras do núcleo e põe o `recomp` entre as "crates de produção". A CI não aplica as regras ao `audio` (N1), e o `recomp` não entra no jogo. | Corrigir. | baixa | P | F |
| DOC4 | Base | `docs/conhecimento/recomp.md:14` | Registra decisões (registradores como estado, ritmo NTSC real) que contradizem o requisitos e o `docs/estado.md:52` (60 Hz exatos). | Depende da decisão de E1. | média | P | F |
| DOC5 | Números | `docs/arquitetura.md:36`; `docs/estado.md:13` | "17 suítes, 58 testes". Hoje são 20 arquivos e 62 testes. | Não escrever contagens à mão, ou gerá-las por comando. | baixa | P | F |
| DOC6 | Fluxo | `CLAUDE.md:31-35`; `hooks/pre-commit:5-15` | O ciclo manda fazer commit local, mas o hook (quando ativo) bloqueia commit na `main` do repositório oficial. O CLAUDE.md não diz em que branch a IA trabalha. | Marcelo: definir a branch no CLAUDE.md. | baixa | P | F |

### Proveniência

| ID | Área | Evidência | Problema | Sugestão | Sev. | Esf. | Base |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PR1 | Licença | `crates/audio/src/fm.rs:15-33`; `docs/conhecimento/sintese.md:32`; `Cargo.toml:9` | Os nomes das tabelas (`OP_OFFSET`, `CH_OFFSET`, `FN_NOTE`, `PG_DETUNE`, `EG_STEPHI`, `FM_ALGORITHM`) coincidem com o vocabulário do núcleo de referência do FM. Até onde sei, essas tabelas ficam no corpo do `ym3438.c`, e a D8.2 diz que o corpo não foi aberto. Não confirmei, porque esta tarefa proíbe abrir o código. Se o FM for derivado, há conflito de licença (LGPL 2.1 ou superior num crate MIT). | **Exige verificação do Marcelo.** | média (alta se confirmado) | M | I |

## 3. Brainstorming de arquitetura

As cinco propostas respeitam o requisitos, salvo onde está marcado. Nenhuma muda o comportamento fiel. Todas passam pela guarda com a ROM antes do commit.

### P1. Separar o barramento genérico da lógica do Sonic 1

**Motivação.** O requisitos quer as peças genéricas do console separadas do que é do jogo (`requisitos.md:12`). Hoje tudo está em `sonic1-core` (A1, A2), e o módulo `abertura` virou o jogo inteiro. Um crate de 40 mil linhas também recompila inteiro a cada mudança.

**Desenho.**

```text
crates/md/        mapa do barramento, Saida, portas, avisos, ops68k, macro decisao!
crates/core/      sonic1-core: jogo::{sistema, telas, sonic, chefes, badniks, zonas},
                  som (driver SMPS e programa do Z80), descompressao
                  abertura = reexportação de jogo, só para os comparadores congelados
```

Os dois crates seguem a mesma tabela de lints, e `lints-core.sh` e `checa-core.sh` passam a cobrir os dois.

**Prós.** A fronteira genérica fica pronta para o Sonic 2. A API do barramento fica pequena e estável. A compilação incremental melhora.

**Contras.** Muita movimentação de arquivos. Os comparadores congelados importam caminhos de `sonic1_core`, então as reexportações precisam ficar. A estrutura de pastas do requisitos (`requisitos.md:171-191`) muda: **exige decisão do Marcelo**.

**Custo de migração.** M para mover `abertura` para `jogo` (mecânico, com reexportação). G para criar o crate `md`, porque `Memoria` conhece o Z80 do Sonic (`memoria/mod.rs:15`) e precisa de um trait para isso.

### P2. Contrato de quadro explícito: fonte de tempo e coletor de saídas

**Motivação.** O console mistura tempo nominal, captura de DMA, som e realces numa função de 154 linhas (A6). As saídas chegam por closure com `Rc<RefCell>` (A5). O nível 2 (Etapa 15) vai precisar de uma terceira fonte de tempo.

**Desenho.**

```rust
/// Quem diz quando cada marca e cada interrupção chegam.
pub trait FonteDeTempo {
    fn eventos(&mut self, espera: Espera, saida: &mut Vec<EventoQuadro>);
}
pub struct TempoGravado { /* eventos do trace, nível 1 */ }
pub struct TempoNominal { /* tabela de quadros_de_espera, navegador */ }
// Etapa 15: pub struct TempoPrevisto { /* custo em ciclos */ }

/// Quem recebe as saídas na hora em que saem, com a RAM do evento.
pub trait Coletor {
    fn recolher(&mut self, mem: &mut Memoria, momento: MomentoSaida, novas: &[Saida]);
}

impl Abertura {
    pub fn executar_quadro_com<C: Coletor>(&mut self, eventos: &[EventoQuadro], c: &mut C);
}
```

O `Console` vira um orquestrador curto: pede eventos à fonte, roda o núcleo com o coletor (a `Ponte` e o agendador de som) e fecha o quadro. A API antiga com closure fica como adaptador para os comparadores congelados.

**Prós.** Some o `Rc<RefCell>`. O despacho é estático. Cada peça se testa com dublês. O nível 2 entra sem mexer no console. O `Abertura` deixa de guardar closures, o que abre caminho para P3.

**Contras.** Muda uma assinatura central. Os comparadores congelados precisam do adaptador.

**Custo de migração.** M. A ordem segura é extrair `TempoNominal` primeiro (é código do console), depois o coletor.

### P3. Estado serializável e versionado

**Motivação.** O save state por replay custa minutos numa partida longa (DS2). Os testes por rotina partem de estados do oráculo, e a bissecção de uma divergência também ganharia com estados do próprio núcleo. Hoje o estado não é serializável porque o `Abertura` guarda closures.

**Desenho.** Cada peça ganha `salvar(&self, saida: &mut Vec<u8>)` e `carregar(&mut self, dados: &[u8]) -> Result<(), ErroEstado>`, escritos à mão, sem dependências. O arquivo tem cabeçalho com versão e o SHA-1 da ROM, e nunca guarda bytes da ROM: a `Memoria` grava a RAM, a RAM do Z80 e as portas. Um teste de ida e volta compara os hashes da guarda depois de salvar e carregar no meio de uma partida.

**Prós.** Carga instantânea. Bissecção de divergências. Começo de testes a partir de estados do núcleo.

**Contras.** Muitas structs para serializar e uma versão para manter. O estado contém RAM derivada da ROM: o arquivo precisa de extensão bloqueada no `.gitignore` e no hook (hoje `.s1sav` não está coberto por `*.sav`). O uso como save state é a fase futura 6: **exige decisão do Marcelo**. O uso em teste não exige.

**Custo de migração.** M a G. Depende de P2.

### P4. Núcleo fiel com opções explícitas e uma camada de realces separada

**Motivação.** O widescreen entrou no núcleo e no renderizador por números mágicos e quebrou o caminho fiel sem ninguém notar (E2, A3, N3). Volumes por canal e regras de entrada também alteram o que o jogo recebe (E3, D2, D3). O requisitos já diz como isso deve ser: opções que mudam o jogo ficam no núcleo, desligadas por padrão, e o relatório roda com tudo desligado.

**Desenho.**

```rust
/// Tudo o que muda o jogo. `Default` é o modo fiel.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Opcoes {
    pub largura: Largura,          // Largura::Classica por padrão
    pub correcoes: Correcoes,      // toggles de bugs, fase futura 5
}
```

Cada decisão nova do núcleo testa `opcoes`, nunca a RAM nem o modo de jogo. O que só muda a apresentação (margens, CRT, volumes) mora num módulo `realces` do console, que só lê as saídas. Uma guarda roda com `Opcoes::default()` e exige os hashes atuais.

**Prós.** Torna explícito onde o núcleo se afasta do original. O relatório de fidelidade só precisa conferir `Opcoes::default()`. Dá para revisar um realce sem medo de quebrar o fiel.

**Contras.** Depende da decisão sobre as fases futuras. O widescreen pede mais blocos desenhados, então vai exigir pontos de decisão novos no núcleo, permitidos só como toggle.

**Custo de migração.** M. **Exige decisão do Marcelo.**

### P5. Tipos do domínio a partir do mapa de rótulos

**Motivação.** Endereços do 68000, deslocamentos na RAM e endereços do Z80 são inteiros sem tipo (R6). O modo de jogo é número mágico em quatro lugares (R7, D1). O mesmo auxiliar existe 18 vezes (R3).

**Desenho.** Um comando `cargo xtask rotulos-rust` lê `refs/rotulos.txt` (só nomes, endereços e valores, que são metadado) e gera `crates/core/src/gerado/rotulos.rs`. Um teste confere que o arquivo gerado bate com o mapa. Por cima, tipos pequenos:

```rust
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct End68k(u32);       // 24 bits, construtor const que mascara
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DeslRam(u16);      // índice na RAM de 64 KB
#[repr(u8)]
pub enum ModoJogo { Sega = 0x00, Titulo = 0x04, Demo = 0x08, Fase = 0x0C, /* ... */ }
```

O site recebe o modo por um getter, sem conhecer os números.

**Prós.** Some uma classe inteira de erros de endereço. O mapa de rótulos vira a fonte única dos endereços, como o requisitos pede (`requisitos.md:9`).

**Contras.** É uma mudança mecânica grande. Newtypes deixam a aritmética mais verbosa. O arquivo gerado precisa ser refeito quando o mapa mudar, e `refs/` é congelado.

**Custo de migração.** G no total, mas dá para fazer módulo a módulo, começando pelo console e por `ram.rs`.

## 4. Plano sugerido

A ordem ataca primeiro o que protege a ROM e a fidelidade, depois os ganhos rápidos, e por fim a arquitetura. Cada sub-etapa segue o ciclo: detalhar o plano, implementar, commit local e parar. Itens em arquivos congelados viram patch em `docs/pedidos/` para o Marcelo aplicar.

| Sub-etapa | Quem | Achados | O que entrega | Como verificar |
| --- | --- | --- | --- | --- |
| R0. Guardas | Marcelo, no host | S1, S2, S5, DOC1, DOC6 | Bit de execução de volta nos hooks e scripts. `sonic1-ext/` fora do repositório. `site/pkg/` no `.gitignore`. Decisões sobre S3, S4, E1 a E4, D2, D3 e PR1. | `git hook run pre-commit` sem o aviso; `sh .devcontainer/testes/hooks.sh` com 14 de 14; `sh .github/checa-core.sh` OK no host |
| R1. Widescreen | IA | E2, A3, N3, B4, T4 | Recomendação: guardar o diff numa branch e restaurar a árvore até a decisão de E3. Se o Marcelo quiser manter, condicionar tudo à largura maior que 320 e tirar o modo de jogo do `video`. | `cargo fmt --check`, lints da CI e, pelo Marcelo, `guarda_rom` e `guarda_sintese` com os hashes atuais |
| R2. Núcleo, ganhos rápidos | IA | R1, R2, R3, R4, R5, C2, C5 | `wrapping_abs`, aviso de endereço ímpar, um `s16` só, `let else`, `ignoradas_em` limitado. Nenhuma mudança de comportamento. | `cargo test --workspace`, lints da CI, guardas com a ROM iguais |
| R3. Testes mais rápidos e confiáveis | IA | T2, T5, T6, T8, T9, B5 | Perfil com `opt-level = 1` nos crates pesados, testes instrumentados num passo próprio, leitor de `.s1in` comum, lista única de testes JS. | Suíte medida antes e depois (esperado: perto de 35 s, a medir) e mesmo número de testes |
| R4. CI e lints | IA prepara, Marcelo aplica | N1, N2, B2, B3, B6, T3 | Patches para `lints-core.sh` e `checa-core.sh` com o `audio`, lints novos no `core`, binaryen e Node na imagem, testes JS e Wasm de `video`, `audio` e `console` na CI. `cargo xtask guarda` (o `xtask` não é congelado). | CI verde num branch; um `#[allow]` plantado no `audio` reprova |
| R5. Console | IA | A4, A6, D1, D7, C6, DS1 | `RegistrosDma` no lugar da segunda `Ponte`, consultas tipadas do núcleo, `executar_quadro_interno` dividido, exportação Wasm sem `quadro()`. | Guardas com a ROM iguais e `alocacoes_rom` sem piora |
| R6. Documentação | IA | DOC2, DOC3, DOC4, DOC5, E5 | `estado.md` com a etapa real e as pendências vivas, `arquitetura.md` corrigida, `recomp.md` de acordo com a decisão de E1. | Revisão do Marcelo |
| R7. Cobertura do jogo | IA | T1 | `decisao!` nas rotinas já provadas (do boot ao `Level_StartGame`), depois zona a zona, mais um `xtask` que conte decisões por rótulo. | Relatório de cobertura com as decisões novas; bugs injetados detectados nelas |
| R8. Tipos do domínio | IA | P5, R6, R7 | Arquivo gerado do mapa, `ModoJogo`, newtypes começando pelo console e por `ram.rs`. | Teste de consistência com o mapa; guardas iguais |
| R9. Contrato de quadro | IA | P2, A5, A6 | `TempoNominal` extraído, depois `Coletor` com adaptador para a API antiga. | Guardas iguais; comparadores congelados compilam sem mudança |
| R10. Divisão do núcleo | IA, depois da decisão | P1, A1, A2 | Primeiro `abertura` para `jogo`, com reexportação; depois o crate `md`. | Guardas iguais; `cargo tree` mostra `md` sem dependência do jogo |
| R11. Estado e opções | IA, depois da decisão | P3, P4, DS2 | Estado serializável para testes; opções explícitas se o Marcelo liberar as fases futuras. | Teste de ida e volta; guarda com `Opcoes::default()` |

**Por que esta ordem.** R0 e R1 fecham riscos que já existem hoje. R2 a R5 são baratos e não mudam comportamento, então cabem antes de qualquer etapa nova. R7 é longo, mas é o que torna os critérios 2 e 3 alcançáveis, e fica mais barato se feito junto com cada zona. R8 e R9 reduzem o risco das mudanças maiores, por isso vêm antes de R10 e R11.

## 5. Perguntas para o Marcelo

1. **`recomp` (E1).** Ele fica? Se sim, a decisão precisa entrar no requisitos, porque hoje ele contradiz três trechos.
2. **Fases futuras já feitas (E3, E4).** Widescreen, save states, CRT, volumes por canal, toque e PWA: aceitar na fonte, esconder atrás de toggles desligados ou remover?
3. **Diff de widescreen (E2).** Guardar numa branch até a decisão, ou corrigir e manter?
4. **Onde a IA roda (S4).** As sessões no host contornam as travas. Voltar ao contêiner ou criar travas no host?
5. **L1 (S3).** Ativar agora, com os patches de `docs/pedidos/`, ou suspender a leitura da ROM até lá?
6. **Entrada no título (D2, D3).** O atalho de A, B e C como Start e o cancelamento de direções opostas devem ficar no modo fiel?
7. **Origem do FM (PR1).** Vale conferir, fora desta sessão, se as tabelas e a estrutura de `fm.rs` vieram do corpo do `ym3438.c`.
8. **Disassembly em texto.** O caminho o antigo diretório de disassembly do contêiner não existe no host. A pasta certa é `$SONIC1_EXT_DIR/disasm-texto`?

Nenhuma dúvida de hardware desta revisão precisou de código de emulador.
