# Proposta de revisão do requisitos (28/11/2026)

Para o chat de planejamento. Reúne as decisões que o Marcelo tomou no Claude Code entre 26 e 28/11/2026, depois da revisão técnica em `docs/relatorios/revisao-geral.md`, e diz o que cada uma muda em `docs/requisitos.md`. A cópia em `docs/requisitos.md` não foi alterada.

Legenda: **(D)** decisão explícita do Marcelo. **(R)** recomendação da IA que o Marcelo aceitou ("no resto, sigo suas sugestões"). **(?)** ainda falta confirmar (seção 4).

## 1. Resumo das decisões

| # | Decisão | Tipo | Como era |
| --- | --- | --- | --- |
| 1 | Escopo: os jogos do Sonic de Mega Drive, Mega-CD e 32X, um por vez, nesta ordem: Sonic 1; Sonic 2; Sonic 3 & Knuckles (com Sonic 3 avulso, Sonic & Knuckles avulso, Knuckles in Sonic 2 e Blue Sphere); Sonic CD; Knuckles' Chaotix | D (família) e R (ordem) | Só o Sonic 1 |
| 2 | Spin-offs (Sonic 3D Blast, Sonic Spinball, Dr. Robotnik's Mean Bean Machine, Sonic Eraser) só entram com decisão nova. Protótipos, betas e a Sonic Compilation servem só de referência | R | Fora do documento |
| 3 | O projeto é uma recriação 100% determinística. Não é recompilador nem emulador. O crate `recomp` sai do repositório | D | O texto já proibia; o código tinha um recompilador |
| 4 | Recursos novos (qualquer resolução, widescreen, ultrawide, CRT e outros) só depois do nível 2 do Sonic 1, com a arquitetura e o desempenho revisados | D | Igual; o código antecipou |
| 5 | Recursos que entraram fora de ordem saem da `main` para uma branch de arquivo. Na `main` ficam teclado, gamepad, escala inteira e a telemetria de desempenho | R | Estavam na `main` |
| 6 | Site sem nenhuma lógica de jogo. Tudo que roda por quadro fica em Rust, na CPU e na GPU. JavaScript só faz a ligação com as APIs do navegador. HTML e CSS fazem a casca da interface, pensada para vários jogos | D | "Mínimo de HTML e JavaScript só para carregar o WebAssembly" |
| 7 | Toda prova é contra o oráculo, com entradas automáticas: demos, TAS, cenários gerados por objeto, ação, inimigo, chefe e zona, e busca guiada pela cobertura. O Marcelo não grava partidas | D | Partidas gravadas pelo Marcelo |
| 8 | A IA lê tudo do projeto: ROMs, BIOS, disassemblies (texto e binários), código de emuladores e oráculos, testes. Chaves e credenciais pessoais ficam fora | D | Leitura só depois da L1; oráculo e ocultos fora do alcance |
| 9 | Os testes ocultos deixam de existir como conjunto oculto e viram corpus normal. A prova independente da decisão L1 acaba | D e R | Conjunto cifrado e auditoria sem a IA |
| 10 | Sem Docker e sem devcontainer. O desenvolvimento roda no host do Marcelo, com o Claude Code nesse ambiente | D | Contêiner de trabalho e contêiner de auditoria |
| 11 | A IA cria branches, faz commit, faz push e abre PR, com a conta do GitHub do Marcelo. A `main` é protegida no GitHub e só recebe mudanças por PR com CI verde. Só o Marcelo faz o merge | D (push e PR) e R (merge) | Só commit local; só o Marcelo faz push |
| 12 | Hooks e CI reforçados como guarda de qualidade | D | Hooks contra a ROM; hoje estão desligados (bit de execução) |
| 13 | Licença do código do projeto: 0BSD, a mais permissiva. Os workspaces do oráculo continuam separados e em GPL. Código GPL ou LGPL só é lido para entender o comportamento, nunca transcrito | D (a mais permissiva) e R (0BSD e sala limpa) | MIT |
| 14 | BIOS do Mega-CD e do 32X: o núcleo reconstrói só o que o jogo usa, com a mesma prova do jogo | R | Não previsto |
| 15 | Console de referência por jogo: sempre NTSC, com a região do cartucho | R | Mega Drive japonês para tudo |
| 16 | Sonic CD: a versão japonesa é a referência. A trilha americana vira toggle numa fase futura | D (versão) e R (toggle) | Não previsto |
| 17 | Save states vão existir (fase futura 6), sobre um estado serializável do núcleo, que antes serve aos testes | D e R | Fase futura sem desenho |
| 18 | Nenhum arquivo de jogo dentro da pasta do repositório. Uma pasta externa, com subpastas por jogo e uma de BIOS | R | Pasta `sonic1-ext`, hoje duplicada dentro do repositório |

## 2. Mudanças por seção do requisitos

### Título e visão

- O título passa a cobrir a família: "Reconstrução dos jogos do Sonic de Mega Drive". O Sonic 1 continua primeiro e é o único em execução até ficar pronto.
- A frase "Este documento cobre só o Sonic 1" sai. O documento cobre todos os jogos do escopo, e cada jogo ganha uma seção própria quando entrar em execução.
- "Ele lê a ROM que o jogador fornece" passa a incluir a BIOS, nos jogos de Mega-CD e 32X. Nada disso entra no repositório nem no site.
- A separação entre peças genéricas e peças do jogo vira regra de arquitetura (seção Arquitetura).

### Escopo

- **Em ordem:** (1) Sonic 1 REV01; (2) Sonic 2 Rev A; (3) Sonic 3 & Knuckles, com Sonic 3 avulso, Sonic & Knuckles avulso, Knuckles in Sonic 2 e Blue Sphere, porque todos usam a ROM do Sonic & Knuckles; (4) Sonic CD, versão japonesa; (5) Knuckles' Chaotix.
- **Fora, até decisão nova:** Sonic 3D Blast, Sonic Spinball, Dr. Robotnik's Mean Bean Machine e Sonic Eraser. As ROMs já estão guardadas.
- **Só referência:** Sonic Crackers (protótipo), betas e a Sonic Compilation.
- **Continua fora:** PAL, o botão reset, toque e celular, divulgação e tradução. As revisões REV00 e REVXB continuam fora no Sonic 1.
- "Outros jogos, até o Sonic 1 estar pronto" vira a regra de ordem: o jogo seguinte começa quando o anterior fechar o nível 2. **(?)**

### Fidelidade

- **Console de referência:** passa a ser por jogo, sempre NTSC e com a região do cartucho. O Sonic 1 continua como hoje (japonês, modelo 1, sem TMSS, YM2612, controle de 3 botões na porta 1). Para o Sonic CD: Mega-CD modelo 1 japonês com a BIOS V1.00 (J). Para o Chaotix: 32X com as três BIOS. Os demais detalhes de cada console se fecham na etapa de levantamento de cada jogo.
- **ROM de referência:** vira uma tabela por jogo (anexo A). O Sonic 1 continua com os hashes atuais.
- **"O que o console japonês muda na REV01":** fica, dentro da parte do Sonic 1.
- **Tempo do processador:** a lista dos pontos em que o tempo importa é específica do Sonic 1 e fica assim. Cada jogo novo refaz a sua lista na etapa de levantamento.
- **Corpus:** sai "Partidas gravadas por Marcelo com o gravador do projeto". Entram cenários gerados a partir de estados do oráculo e uma busca de entradas guiada pela cobertura. Demos e TAS ficam. O gravador vira ferramenta opcional.
- **Oráculos:** o jgenesis continua principal em cada hardware que ele cumprir o critério da etapa 1. Segundo oráculo: BlastEm ou Genesis Plus GX no Mega Drive, Genesis Plus GX no Mega-CD. Para o 32X, falta achar um segundo oráculo independente. A IA pode ler o código dos oráculos, só para entender o comportamento.
- **Estratégia de testes:** saem a auditoria em contêiner separado e a "Prova independente (decisão L1)". Entra a seção "Garantias": oráculo e comparador congelados, mudanças neles só por PR aprovado pelo Marcelo e com o manifesto assinado de novo, cobertura, bugs injetados, CI obrigatória e revisão por uma sessão nova.

### Critério de pronto

- Vale por jogo.
- Sai o item 4 (testes ocultos).
- O item 5 (dois emuladores concordam) vale por hardware. Onde não houver segundo oráculo, cada diferença ou ausência fica registrada como decisão.
- O item 6 (som) ganha, no Mega-CD, o chip PCM e o áudio de CD, e no 32X, o PWM. As referências de comparação para esses chips se levantam na etapa de cada jogo.
- Nível 1 e nível 2 continuam, por jogo.

### Arquitetura

- **Plataforma em camadas:** uma base genérica do Mega Drive, uma camada do Mega-CD e uma do 32X, separadas dos crates de cada jogo. Cada camada só é implementada quando o jogo dela chegar.
- **Sem emulação:** a regra continua e passa a valer para todos os processadores (68000, Z80, o 68000 do Mega-CD e os SH-2 do 32X) e para a BIOS. Não há recompilador.
- **BIOS:** o que o jogo usa da BIOS é reconstruído como o jogo, com o mesmo padrão de prova.
- **Camada moderna:** continua sem alterar o jogo. Fica explícito que não há lógica de jogo fora do núcleo, nem no JavaScript.
- **Opções que mudam o jogo:** continuam no núcleo, desligadas por padrão, agora reunidas numa estrutura explícita de opções.
- **Disassembly e mapa de rótulos:** um por jogo. Cada jogo precisa de um disassembly que monte a ROM idêntica. A IA lê também os binários.
- **Direção aprovada para o desenho** (detalhe no plano): contrato de quadro explícito (fonte de tempo e coletor de saídas), estado serializável e tipos do domínio gerados do mapa de rótulos.

### Plataforma e restrições

- "O site usa um mínimo de HTML e JavaScript só para carregar o WebAssembly" vira a decisão 6 do resumo.
- Taxa de quadros: sem mudança (60 Hz exatos).
- Escala: sem mudança (escala inteira na versão jogável). Qualquer outra resolução fica para a fase futura 2.
- Entrada: teclado e gamepad, sem mudança. No modo fiel, a entrada chega ao núcleo sem filtro: sem atalhos por modo de jogo e sem cancelar direções opostas. **(?)**

### Ambiente e estrutura

- Saem as partes de Docker, imagem, contêiner de trabalho, contêiner de auditoria e devcontainer.
- **Ambiente:** host Linux do Marcelo, com o Claude Code. Toolchain do Rust por `rustup`, com a versão fixa no `rust-toolchain.toml`. Ferramentas com versão fixa: `wasm-bindgen-cli`, `wasmtime`, binaryen, Node (só para os testes de JavaScript) e `chdman`. Um comando confere as versões.
- **Pastas fora do repositório:** uma pasta externa com nome genérico **(?)**, com subpastas `rom/<jogo>`, `rom/bios`, `disasm/<jogo>` e `trabalho`. Nada disso fica dentro da pasta do repositório.
- **CI:** GitHub Actions sem imagem Docker, com as mesmas versões fixas. Faz anti-ROM, build, testes nativos, testes em WebAssembly de `core`, `video`, `audio` e `console`, testes de JavaScript e publicação no Pages. A CI é obrigatória nos PRs.
- **Fidelidade:** roda no host, pela IA e pelo Marcelo.
- **Proteção contra a ROM no git:** as quatro camadas ficam, ampliadas para todas as ROMs, BIOS e imagens de CD.
  1. Nenhum arquivo de jogo dentro da pasta do repositório.
  2. O `.gitignore` bloqueia as extensões (incluindo `.32x` e `.chd`). A extensão `.md` de ROM não dá para bloquear, porque é a da documentação. Para ela valem o tamanho e o hash.
  3. Os hooks locais checam extensão, tamanho e hash de todos os arquivos de jogo, e o detector de trechos fica ativo. Um teste falha se um hook perder o bit de execução.
  4. A CI reprova qualquer hash conhecido.
- **Estrutura de pastas:** a árvore muda (camadas de plataforma, crates por jogo, sem `.devcontainer/`). O plano traz a árvore detalhada.

### Regras para uso de IA e fluxo por etapa

- **Onde a IA roda:** Claude Code no host do Marcelo.
- **O que a IA lê:** tudo do projeto. Chaves e credenciais pessoais ficam fora.
- **O que a IA não altera sem aprovação:** oráculo, comparador, manifesto, lista de exclusões e testes congelados. A guarda passa a ser o PR obrigatório, uma checagem da CI que acusa mudança em caminho congelado e o manifesto assinado. Só o Marcelo assina, e a chave tem senha. **(?)**
- **Commits e push:** a IA cria a branch, faz commit, faz push e abre o PR. Ela nunca faz merge nem push na `main` (bloqueado no GitHub). Ela nunca usa `--no-verify`.
- **Testes ocultos:** a seção sai.
- **Origem dos dados:** continua (toda tabela vem da ROM; só o nome do rótulo; nada copiado do disassembly). Entra a regra de sala limpa para código de emulador.
- **Sem atalhos:** continua.
- **ROM e hooks:** sai "Até a ativação da decisão L1, ela também não lê a ROM". O resto continua.
- **Fluxo por etapa:** o ciclo de cada sub-etapa passa a ser: detalhar o plano, implementar, commit, push da branch, PR e parar. A cópia exportada do requisitos, o estado e a base de conhecimento continuam como hoje.

### Etapas

**Status real do Sonic 1** (do `docs/estado.md`; a tabela do requisitos ainda diz "Não iniciada" em todas):

| # | Etapa | Status |
| --- | --- | --- |
| 0 | Esqueleto | Feita |
| 1 | Oráculo | Feita; falta a sessão de revisão |
| 2 | Corpus e integridade | Feita; o fechamento dependia de reconstruir o contêiner, que sai |
| 3 | Descompressores | Feita; falta a sessão de revisão |
| 4 | Renderizador fiel | Feita e provada no corpus atual; falta a sessão de revisão |
| 5 | Núcleo base | Feita; falta a sessão de revisão |
| 6 | Driver de som | Feita; falta a sessão de revisão |
| 7 | Telas de abertura | Feita; faltam patches, manifesto e a sessão de revisão |
| 8 | Sintetizador | Feita; faltam patches, manifesto e a sessão de revisão |
| 9 a 12 | Green Hill, demais zonas, special stages, telas finais | Existe código, sem plano aprovado e sem prova no oráculo. Vira rascunho e reabre pelo ciclo |
| 13 a 15 | Navegador completo, nível 1, nível 2 | Não iniciadas |

**Proposta:**
- Antes de seguir, uma **etapa de saneamento**, com as sub-etapas R0 a R11 de `docs/relatorios/revisao-geral.md`, ajustadas por estas decisões: proteção da `main`, hooks consertados, pasta duplicada apagada, pasta externa nova, saída do devcontainer e do `recomp`, troca de licença, widescreen e outros recursos para a branch de arquivo.
- Depois, as sessões de revisão pendentes das etapas 1 a 8, e a reabertura das etapas 9 a 12.
- **Modelo para os jogos seguintes:** levantamento (disassembly montável, oráculos, console de referência, pontos de tempo); mapa de rótulos; descompressores; vídeo; núcleo base; som; telas; fases; special stages; finais; navegador; nível 1; nível 2. Hardware novo (Mega-CD e 32X) ganha etapas de plataforma antes do jogo.

### Fases futuras

- A lista continua, e nada começa antes do nível 2 do Sonic 1.
- Fase 2 passa a ser "qualquer resolução: widescreen, ultrawide e livre".
- Fase 4 inclui a trilha americana do Sonic CD como toggle.
- Fase 6 traz os save states, sobre o estado serializável do núcleo.

### Viabilidade e riscos

Riscos novos, com mitigação:

| Risco | Mitigação |
| --- | --- |
| O escopo de vários jogos vira projeto de muitos anos | Um jogo por vez, na ordem; cada jogo entrega algo verificado |
| Falta disassembly montável ou oráculo para algum jogo ou hardware (Mega-CD, 32X, spin-offs) | Etapa de levantamento antes de cada jogo; o jogo pode sair do escopo |
| Reconstruir o que o Sonic CD usa da BIOS do Mega-CD custa muito | Reconstruir só o que o jogo chama, com prova por rotina |
| Sem contêiner, a IA tem acesso amplo ao host | PR obrigatório, CI, hooks, manifesto assinado, credenciais fora do alcance (sandbox do Claude Code no host) |
| Sem testes ocultos, a IA pode mascarar falhas | Oráculo e comparador congelados, cobertura, bugs injetados, revisão por sessão nova no PR |
| Licença permissiva com leitura de código GPL | Sala limpa: o código de emulador só explica o comportamento; o commit registra o que foi consultado |

A linha atual "A IA mascara falhas | Permissões do Claude Code, assinatura, testes ocultos e bugs injetados" é substituída pela quinta linha acima.

### Decisões (tabela do requisitos)

- **Mudam:** Escopo; Leitura da ROM pela IA (vira "Leitura pela IA: tudo do projeto"); Onde a IA roda; Testes ocultos (sai, ou vira "corpus normal"); Repositório e CI; Testes de fidelidade; Ambiente de desenvolvimento; Console de referência; ROM de referência; Oráculo; Linguagens do projeto (JavaScript, HTML e CSS sem lógica de jogo; Node só para testes de JavaScript).
- **Saem:** Contêineres.
- **Entram:** Licença (0BSD e sala limpa); Git e PR; BIOS; Versão do Sonic CD; Recursos fora de ordem (branch de arquivo); Save states.

### Glossário

- **Entram:** BIOS, Mega-CD, 32X, SH-2, Lock-on, CHD (imagem de CD comprimida), PR, Branch de arquivo, Plataforma em camadas, Sala limpa.
- **Saem ou mudam:** Auditoria, Contêiner de auditoria, Contêiner de trabalho, Testes ocultos.

### Fontes

- **Entram:** os disassemblies do Sonic 2 (`sonicretro/s2disasm`) e do Sonic 3 & Knuckles (`sonicretro/skdisasm`), e a licença 0BSD (opensource.org). Os disassemblies do Sonic CD e do Chaotix ficam para o levantamento.
- **Saem:** a página de dev containers do Claude Code.

## 3. O que já foi feito fora do requisitos (para registro)

- As ROMs e BIOS da tabela do anexo A foram baixadas pelo Marcelo e organizadas pela IA em `~/sonic1-ext/rom/`, fora do repositório. Os zips foram apagados.
- A IA leu ROMs e BIOS para identificar versões (cabeçalho, soma de verificação, hashes). Nada disso entrou no git.
- A IA aplicou o patch Director's Cut do Sonic 3D Blast com um decodificador próprio, fora do projeto. O resultado bateu com o hash conhecido.

## 4. Itens confirmados (28/11/2026)

O Marcelo aceitou em 28/11/2026 as recomendações destes cinco itens (a resposta recomendada é "sim" em todos, e no item 4 o nome `~/websonic-ext`). Também aceitou as dez sugestões da seção 4 de `docs/relatorios/aprendizados-akita.md`, incluindo o `ai-jail` com credencial presa ao repositório, a auditoria A, B e C por rotina, o arquivo de desvios declarados, o registro de decisões numeradas, os perfis por jogo e o ritmo de seguir adiante com um PR por sub-etapa. Estas decisões entram na próxima exportação junto com as da seção 1.

1. A regra de ordem: o jogo seguinte só começa quando o anterior fechar o nível 2?
2. No modo fiel, a entrada chega ao núcleo sem filtro (achados D2 e D3 da revisão)?
3. A regra "a IA não altera o que mede" continua, agora com a guarda por PR, CI e manifesto?
4. O nome da pasta externa. Proposta: `~/websonic-ext`.
5. O registro, no commit, de qual código de emulador foi consultado.

## 5. Depois da aprovação

1. Exportar a nova cópia para `docs/requisitos.md`.
2. Atualizar o `CLAUDE.md`: leitura, push e PR, host, licença, sem devcontainer.
3. Apresentar o plano da etapa de saneamento, para aprovação, antes de qualquer sub-etapa.

## Anexo A. Arquivos de referência

Hashes SHA-1 completos. Só o Sonic 1 está provado pela montagem do disassembly. Os outros foram conferidos por cabeçalho, soma de verificação e, nas combinações lock-on, pela composição exata das partes. A prova pela montagem de cada disassembly fica para a etapa de levantamento do jogo.

**Jogos do escopo**

| Jogo | Arquivo | SHA-1 |
| --- | --- | --- |
| Sonic 1 REV01 | `Sonic The Hedgehog (W) (REV01) [!].gen` | `69e102855d4389c3fd1a8f3dc7d193f8eee5fe5b` |
| Sonic 2 Rev A | `Sonic The Hedgehog 2 (World) (Rev A).gen` | `8bca5dcef1af3e00098666fd892dc1c2a76333f9` |
| Sonic 3 (USA) | `Sonic The Hedgehog 3 (USA).gen` | `75e9c4705259d84112b3e697a6c00a0813d47d71` |
| Sonic & Knuckles | `Sonic & Knuckles (World).gen` | `88d6499d874dcb5721ff58d76fe1b9af811192e3` |
| Chip lock-on do S&K | `Sonic & Knuckles (World) (Lock-on).bin` | `70429f1d80503a0632f603bf762fe0bbaa881d22` |
| Sonic 3 & Knuckles | `Sonic & Knuckles + Sonic The Hedgehog 3 (USA) (Lock-on Combination).gen` | `cfbf98c36c776677290a872547ac47c53d2761d6` |
| Knuckles in Sonic 2 | `Sonic & Knuckles + Sonic The Hedgehog 2 (World) (Rev A) (Lock-on Combination).gen` | `6cd0537a3aee0e012bb86d5837ddff9342595004` |
| Blue Sphere | `Sonic & Knuckles + Sonic The Hedgehog (Japan, Korea) (En) (Lock-on Combination).gen` | `252fdd1e3f1dc630e13a5ff51162bb454e6fed34` |
| Sonic CD (Japão) | `Sonic the Hedgehog CD (Japan).chd` | `6cbd62c14119c45265baede9e261d19dd4087960` (do arquivo CHD; o cabeçalho declara `1dd24d404d1eb3964d3df24d7b52cc2ca480b1d0` para os dados do disco, ainda não conferido) |
| BIOS Mega-CD (J) | `Mega-CD Model 1 BIOS V1.00 (J) [!].bin` | `e4193c6ae44c3cea002707d2a88f1fbcced664de` |
| Knuckles' Chaotix | `Chaotix ~ Knuckles' Chaotix (Japan, USA).32x` | `0c2fff7bc79ed26507c08ac47464c3af19f7ced7` |
| BIOS 32X, SH-2 mestre | `32X_M_BIOS.bin` | `1e5b0b2441a4979b6966d942b20cc76c413b8c5e` |
| BIOS 32X, SH-2 escravo | `32X_S_BIOS.bin` | `4103668c1bbd66c5e24558e73d4f3f92061a109a` |
| BIOS 32X, 68000 | `32X_G_BIOS.bin` | `dbebd76a448447cb6e524ac3cb0fd19fc065d944` |

**Guardados, fora do escopo ou só referência**

| Jogo | Arquivo | SHA-1 |
| --- | --- | --- |
| Sonic CD (EUA), trilha alternativa | `Sonic CD (USA).chd` | `fea85b63f06678b842d0872e63d6f9d5dbf1d593` |
| Sonic 3D Blast | `Sonic 3D Blast (USA, Europe, Korea) (En).gen` | `89957568386a5023d198ac2251ded9dfb2ab65e7` |
| Sonic 3D Blast Director's Cut | `Sonic 3D Blast - Director's Cut (World) (Unl).gen` | `4072d34e119e199131b839d338f1fc38e472203a` |
| Sonic Spinball (EUA) | `Sonic Spinball (USA).gen` | `24bf6342b98c09775089c9f39cfb2f6fbe7806f7` |
| Dr. Robotnik's Mean Bean Machine (EUA) | `Dr. Robotnik's Mean Bean Machine (USA).md` | `aa6b60103fa92bc95fcc824bf1675e411627c8d3` |
| Sonic Eraser (Japão) | `Sonic Eraser (Japan) (SegaNet).md` | `be70d4246be49c0301a1402bd93f28c58b558a8d` |
| Sonic Compilation Rev A | `Sonic Compilation (USA, Europe, Korea) (En) (Rev A).gen` | `2196cbe754cfcd1d7bbbd0a8a45ae44de4deb2fb` |
| Sonic Crackers (protótipo) | `Sonic Crackers (World) (Proto) (1994-07-xx).gen` | `05f460a6ebbc1f86eb40b5f762083a59fb29f3e2` |

As duas betas do Sonic Spinball e o patch da Director's Cut também estão guardados, para comparação.
