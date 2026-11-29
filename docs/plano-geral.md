# Plano geral do WebSonic (28/11/2026)

Status: **aprovado pelo Marcelo em 28/11/2026**, junto com a decisão provisória DP1, o ritmo (c) de PRs empilhados sem paradas e as recomendações pendentes (seção 7). A execução roda em modo autônomo, pelo Prompt 1 de `docs/pedidos/prompt-execucao-etapa.md`. O X0 começou: o Marcelo religou os hooks e protegeu a `main` no GitHub em 28/11/2026.

Fontes do plano:
- `docs/relatorios/revisao-geral.md`: os achados da revisão técnica.
- `docs/pedidos/proposta-revisao-requisitos.md`: as decisões de 26 a 28/11.
- `docs/relatorios/aprendizados-akita.md`: os aprendizados dos projetos do Akita.
- `docs/arquivo/planos/plano-revisao-etapas-0-8.md`: os 51 itens de revisão. Só o bloco P foi executado.
- `docs/estado.md`.

Nomes: **X** é o saneamento, **Y** as revisões das etapas 0 a 8 e **Z** a arquitetura e a prova. As letras evitam colisão com os IDs que já existem (os achados S, E, A, D, R e outros, e os itens R0.01 a R8.12 do plano antigo).

## 1. Como cada entrega funciona

**Uma sub-etapa, uma branch, um PR.** Uma sub-etapa grande pode virar mais de um PR, e a tabela avisa quando. A branch leva o ID e um nome curto, por exemplo `x3-testes-rapidos`.

**O ciclo de cada sub-etapa:**
1. O plano curto da sub-etapa vai no próprio PR: o que muda, o que não muda, os riscos.
2. Implementação, com commits no padrão Conventional Commits.
3. Portões locais (abaixo).
4. Push da branch e abertura do PR.
5. A CI fica verde.
6. Você revisa e faz o merge. A IA nunca faz merge.
7. O `docs/estado.md` é atualizado no mesmo PR.

**A descrição de todo PR traz:**
- o objetivo;
- os achados e as decisões que ele atende, pelos IDs;
- o que mudou e o que não mudou;
- a prova: comandos, resultados e os hashes das guardas;
- os riscos;
- o que fica para depois.

**Portões locais de todo PR:**
- `cargo fmt` e `cargo clippy -D warnings`.
- Os lints do núcleo (`core`, `video` e, depois do X10, `audio`) e o `checa-core`.
- Testes nativos, testes em WebAssembly e testes de JavaScript.
- Anti-ROM.
- `cargo xtask guarda`, criado no X3. Ele roda, com a ROM, as guardas que hoje ficam ignoradas. Os hashes precisam bater com os gravados, ou a mudança precisa da sua aprovação no PR.
- Quando o PR mexe no núcleo, a comparação com o oráculo nas etapas afetadas.

**O que nunca muda sem a sua aprovação explícita no PR:** o oráculo, o comparador, o manifesto e a lista de exclusões. Quando um deles muda, você também refaz a assinatura do manifesto.

**Fim de cada etapa:** uma revisão por sessão nova (passo 6 do fluxo do requisitos) e um resumo para o chat de planejamento (passo 7).

## 2. Portões entre as etapas

- **Portão R:** a nova cópia do requisitos exportada para `docs/requisitos.md`. As sub-etapas marcadas com **[R]** só começam depois dele.
- **Antes do Portão R:** o requisitos atual manda desenvolver em Docker e reserva o push ao Marcelo. Então nenhuma sub-etapa roda no host antes dele, nem as que não têm [R], a menos que a decisão provisória DP1 (seção 7) esteja registrada em `docs/estado.md`. Com a DP1, as sub-etapas sem [R] das etapas X, Y e Z podem rodar, em sequência e sem paradas.
- **Portão P:** a pesquisa de realce visual entregue. Só o Z7 depende dela.

## 3. Etapa X: saneamento

| # | Entrega | Atende | Prova de pronto | Quem | Esforço |
| --- | --- | --- | --- | --- | --- |
| X0 | Devolver o bit de execução aos hooks e ligar a proteção da `main` no GitHub (PR obrigatório e CI obrigatória) | S1, decisão 11 | `git hook run pre-commit` roda sem aviso; um push direto na `main` é recusado | Comandos feitos pelo Marcelo em 28/11/2026. A IA versiona a mudança de modo no PR e, se a proteção sumir, roda o comando ela mesma | P |
| X1 | O diff de widescreen vai para a branch `arquivo/widescreen-2026-11`. A árvore da `main` fica limpa. Os quatro documentos desta sessão e este plano entram no repositório | E2, A3, N3, B4, T4 | `git status` limpo; guardas com os hashes gravados | IA | P |
| X2 | Comparar por hash a cópia de `sonic1-ext/` que está dentro do repositório com a externa, mover o que só existir dentro e apagar a cópia | S2, decisão 18 | Relatório da comparação no PR; a cópia só é apagada pela regra objetiva do Prompt 1 (nada único se perde); `checa-core.sh` passa no host | IA | P |
| X3 | Testes mais rápidos e confiáveis: perfil `opt-level = 1` nos crates pesados, testes instrumentados num passo próprio, leitor comum de `.s1in`, lista única de testes de JavaScript, `cargo xtask guarda` | T2, T3, T5, T6, T8, T9, B5 | Suíte medida antes e depois; mesmo número de testes | IA | M |
| X4 | Núcleo: aviso para endereço ímpar, `wrapping_abs`, um `s16` só, `let else`, `ignoradas_em` limitado, lints novos (`unwrap`, `expect`, `panic`, métodos proibidos) | R1 a R5, C2, C5, N2 | Lints passam; guardas iguais | IA | M |
| X5 | Console: `RegistrosDma` no lugar da segunda `Ponte`, consultas tipadas ao núcleo, `executar_quadro_interno` dividido, sem a exportação `quadro()` | A4, A6, D1, D7, C6, DS1 | Guardas iguais; alocações por quadro sem piora; tamanho do Wasm medido | IA | M |
| X6 | Remover o crate `recomp` | E1, T7 | Workspace compila; testes passam | IA | P |
| X7 | Recursos fora de ordem vão para a branch `arquivo/realces-2026-11`. A `main` fica com teclado, gamepad, escala inteira e telemetria. Entrada crua no modo fiel, se aprovada | E3, D2, D3 | Guardas iguais; testes de JavaScript; site testado no navegador | IA | M |
| X8 [R] | Regras novas: `CLAUDE.md` (leitura, fluxo de PR, host, licença, as regras de reconstrução do relatório do Akita) e licença 0BSD | Decisões 8, 11 e 13 | Revisão sua no PR | IA | P |
| X9 [R] | Ambiente no host: `rustup` com a versão fixa, ferramentas com versão fixa, `cargo xtask ambiente` que confere tudo, e o `ai-jail` testado junto com o sandbox do Claude Code | S4, B1, decisão 10 | `xtask ambiente` passa; uma sessão completa dentro do `ai-jail` | IA. Você instala os pacotes de sistema | M |
| X10 [R] | CI sem Docker: as mesmas versões fixas; lints de `core`, `video` e `audio`; WebAssembly de `core`, `video`, `audio` e `console`; testes de JavaScript; `wasm-opt` obrigatório; portão contra caminhos absolutos | N1, B2, B3, B6 | CI verde num PR; um `#[allow]` plantado no `audio` reprova | IA. Você marca as checagens obrigatórias no GitHub | M |
| X11 [R] | Remover `.devcontainer/` e todas as menções a ele, menos o registro da decisão | Decisão 10 | Nenhuma menção fora do registro | IA | P |
| X12 [R] | Guarda de saída completa: detector de trechos ativo, hashes de todas as ROMs, BIOS e CDs, perfil por jogo como fonte única, e a pasta externa com o nome novo | S3, decisão 18 | Controles positivo e negativo do detector; `hooks.sh` passa | IA | M |
| X13 [R] | Os testes ocultos viram corpus normal | Decisão 9 | Casos em `corpus/` com metadados; manifesto refeito e assinado | Você decifra e assina. A IA organiza | P |
| X14 [R] | Conferir `fm.rs` contra o código do Nuked e reescrever o que for derivado | PR1 | Registro da comparação; `guarda_sintese` e o diferencial de síntese iguais | IA | M |
| X15 [R] | Documentação viva: `estado.md` como mapa por etapa, com marcadores e contagem no fim; `docs/desvios.md`; `docs/decisoes/` com as decisões de 26 a 28/11; `arquitetura.md` e base de conhecimento corrigidas | DOC1 a DOC6, E5 | Revisão sua | IA | M |

**Comandos do X0**, na raiz do repositório:

```sh
# 1. Religa os hooks nesta máquina. O PR do X0 versiona a mudança de modo.
chmod +x hooks/pre-commit hooks/pre-push hooks/instalar.sh
git hook run pre-commit   # não pode mais avisar que o hook foi ignorado

# 2. Protege a main no GitHub: PR obrigatório, job "verificar" da CI obrigatório,
#    sem exceção para administradores, sem force push e sem apagar a branch.
gh api -X PUT repos/marcelo-franceschini/websonic/branches/main/protection --input - <<'EOF'
{
  "required_status_checks": { "strict": true, "contexts": ["verificar"] },
  "enforce_admins": true,
  "required_pull_request_reviews": { "required_approving_review_count": 0 },
  "restrictions": null,
  "allow_force_pushes": false,
  "allow_deletions": false
}
EOF
```

A aprovação obrigatória fica em zero porque os PRs saem na sua conta, e o GitHub não deixa o autor aprovar o próprio PR. Quem segura o merge é você.

Ordem: X0 primeiro e logo. X1 antes de qualquer outra mudança no núcleo. X3 cedo, porque deixa todas as sub-etapas seguintes mais rápidas. Depois do Portão R: X8, X9, X10, X11, X12, X13, X14 e X15.

## 4. Etapa Y: revisões das etapas 0 a 8

O plano antigo tem 51 itens. Ele travou porque exigia o contêiner e a L1, e as decisões novas tiram as duas coisas do caminho.

| # | Entrega | Prova de pronto | Quem | Esforço |
| --- | --- | --- | --- | --- |
| Y0 | Conciliar os 51 itens com as decisões novas: marcar os que caíram (contêiner, L1, ocultos), juntar os repetidos com a etapa X e refazer a ordem | Lista conciliada no PR do Y0, seguida sem esperar aprovação | IA | P |
| Y1 | Bloco 1 do plano antigo (etapas 0 a 2) | A prova de cada item, com a ROM e o oráculo no host | IA | M |
| Y2 | Bloco 2 (etapas 3 a 5) | Idem | IA | M |
| Y3 | Bloco 3 (etapas 6 e 7) | Idem | IA | M |
| Y4 | Bloco 4 (etapa 8) | Idem | IA | M |
| Y5 | Patches pendentes de `docs/pedidos/` aplicados ou descartados, e manifesto refeito | `cargo fidelidade fidelidade` com veredito PASSOU | A IA prepara. Você assina | P |

A etapa termina com a revisão por sessão nova das etapas 0 a 8, que é a que ainda falta.

## 5. Etapa Z: arquitetura e prova

Vem antes de voltar às zonas. Mexer na estrutura depois de provar as zonas obrigaria a refazer parte do trabalho.

| # | Entrega | Atende | Prova de pronto | Esforço |
| --- | --- | --- | --- | --- |
| Z1 | Tipos do domínio a partir do mapa de rótulos: arquivo gerado, `End68k`, `DeslRam`, `ModoJogo`. Começa por `ram.rs` e pelo console. Vários PRs | P5, R6, R7 | Teste de consistência com o mapa; guardas iguais | G |
| Z2 | Contrato de quadro: `TempoNominal` extraído; depois o `Coletor` no lugar das closures, com adaptador para os comparadores congelados | P2, A5, A6 | Guardas iguais; comparadores congelados compilam sem mudança | M |
| Z3 | Auditoria A, B e C por rotina, um contador de decisões por rótulo, e as decisões instrumentadas no caminho já provado (do boot até `Level_StartGame`) | T1 | Relatório A, B e C gerado; bugs injetados detectados nas decisões novas | M |
| Z4 | Divisão do núcleo: primeiro `abertura` vira `jogo`, com reexportação; depois o crate da plataforma Mega Drive. Vários PRs | P1, A1, A2 | Guardas iguais; `cargo tree` mostra a plataforma sem depender do jogo | G |
| Z5 | Estado serializável, para os testes | P3 | Teste de ida e volta no meio de uma partida | M |
| Z6 | Opções explícitas do núcleo, só com o modo fiel | P4 | Guarda com `Opcoes::default()` | P |
| Z7 | Contrato entre o renderizador fiel e a camada de apresentação: o que a GPU recebe. Depende do Portão P | E4 | Documento do contrato; testes de contrato no renderizador da CPU | M |
| Z8 | Corpus automático: demos, TAS, cenários gerados a partir de estados do oráculo e busca guiada pela cobertura | E5 | O gerador produz casos reproduzíveis; a cobertura é medida | G |

Quem: a IA, em todas.

## 6. Depois: as etapas do requisitos, reabertas

- **Etapas 9 a 12 (Green Hill, demais zonas, special stages, telas finais e segredos).** O código que já existe entra como categoria B, implementado sem prova. Cada sub-etapa leva as suas rotinas para a categoria A, com prova no oráculo e a cobertura fechada, usando o corpus automático do Z8. As sub-etapas são as do requisitos: na Green Hill, física e colisão; objetos e inimigos; demo e atos 1 e 2; ato 3 e chefe. Depois, uma sub-etapa por zona. A etapa 12 confirma os quatro códigos secretos, e com eles a entrada crua (D2).
- **Etapa 13 (navegador completo),** agora com o E4:
  - apresentação em Rust com `wgpu`;
  - teste de conformidade da GPU contra o renderizador da CPU;
  - entrada em Rust;
  - JavaScript só como ligação;
  - casca da interface pensada para vários jogos;
  - partida completa sem falha de áudio.
- **Etapas 14 e 15:** o nível 1 e o nível 2 de pronto do Sonic 1.
- **Depois do Sonic 1:**
  - as fases futuras do Sonic 1, incluindo os previews e a escolha da técnica de realce, com base na pesquisa;
  - o Sonic 2;
  - o Sonic 3 & Knuckles;
  - a plataforma Mega-CD e o Sonic CD;
  - a plataforma 32X e o Chaotix.

  A ordem entre as fases futuras do Sonic 1 e o Sonic 2 se decide quando o nível 2 fechar. Cada jogo começa por uma etapa de levantamento (disassembly montável, oráculos, console de referência, pontos de tempo) e ganha um plano detalhado próprio.

## 7. Decisões pedidas para começar

1. **Aprovar este plano.**
2. **Como começar, diante do requisitos atual.** O texto de hoje manda desenvolver em Docker e reserva o push a você. Há dois caminhos:
   - **A.** Levar a proposta ao chat de planejamento e exportar o requisitos novo. Isso destrava tudo, inclusive as sub-etapas [R].
   - **B.** Registrar em `docs/estado.md` a decisão provisória DP1, abaixo. Ela vale até a próxima exportação, como foi feito com a L1 em 11/11. Com ela, X0 a X7 começam já.

   Recomendo B para começar agora, com A em paralelo. Texto da DP1:

   > **Decisão provisória DP1 (28/11/2026).** O texto em vigor está no topo do `docs/estado.md`. Ela cobre: o host sem Docker; o push de branches e os PRs pela IA, sem merge e sem push na `main`; a `main` protegida, com merge só do Marcelo; a execução em sequência, sem paradas, com PRs empilhados, valendo o plano aprovado como a aprovação que o `CLAUDE.md` exige; e a leitura e execução da ROM, das BIOS, do disassembly e do código dos emuladores. Escopo: as sub-etapas sem [R] das etapas X, Y e Z.
3. **Ritmo.** (a) A IA para a cada PR até o seu merge. (b) A IA segue com no máximo dois PRs abertos. (c) A IA segue sozinha até o fim, com PRs empilhados, e pula e registra o que travar. **Decidido: (c).** Você faz os merges depois, na ordem da pilha.
4. **As recomendações pendentes:**
   - os cinco itens a confirmar da proposta: a ordem entre os jogos, a entrada crua, a regra de que a IA não altera o que mede, a pasta externa e o registro de código consultado;
   - as dez sugestões do relatório do Akita, entre elas o `ai-jail` e a auditoria A, B e C.

   Recomendo aceitar todas. Eu as incluo na proposta antes de você levá-la ao chat de planejamento.

## 8. Fora deste plano

- A execução da pesquisa de realce visual, que é sua.
- Os previews no Sonic 1, que dependem da pesquisa e esperam as fases futuras.
- Qualquer recurso novo antes do nível 2 do Sonic 1.
