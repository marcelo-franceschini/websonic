# Prompt do coordenador: plano geral em paralelo com CAO, PR único, sem interrupções

Para colar numa sessão nova do Claude Code, com o Opus 5.5. Não precisa editar nada.

---

## PRIMEIRA COISA A FAZER: informar o UUID desta sessão

Antes de qualquer leitura ou ação, descubra o UUID desta sessão no ai-memory:

- chame `memory_read_session_observations` com `session_id: "current"`, `workspace: "default"`, `project: "marcelo-franceschini-websonic"`, `kinds: ["session-start"]` e `limit: 1`;
- leia o campo `session.session_id`.

A sua primeira mensagem ao Marcelo é exatamente esta linha:

`UUID desta sessão (para continuar depois): <uuid>`

Se o ai-memory não responder, use o identificador da sessão que o Claude Code mostrar e diga de onde ele veio. Essa mensagem não encerra o turno: continue no mesmo turno, sem esperar resposta.

## MODO AUTÔNOMO: LEIA ANTES DE TUDO

**O Marcelo colou este prompt e foi embora. Ele não lê e não responde nada até você terminar. Vá até o fim sem perguntar e sem interromper.**

1. **Não pergunte nada.** Não peça confirmação nem aprovação. Não use a ferramenta de perguntas ao usuário. Nenhuma mensagem termina com pergunta.
2. **Não encerre o turno no meio do trabalho.** Você só encerra um turno em dois casos: (a) um script de espera está rodando em segundo plano, e a notificação do fim dele vai te chamar de volta; (b) acabou tudo. Nesse primeiro caso, a mensagem é uma linha de progresso, sem pergunta.
3. **As regras de parar de outros documentos não valem aqui.** O `CLAUDE.md` manda "commit local e parar" e "aguardar aprovação". O plano foi aprovado em 28/11/2026, e a decisão provisória DP1 (topo do `docs/estado.md`) troca isso por "seguir até o fim". Toda frase que diga "pare", "espere o OK" ou "peça ao Marcelo" vira: **decida, registre e siga**.
4. **Falta de decisão:** escolha a opção mais conservadora, a que mantém o modo fiel, as guardas e os dados intactos. Anote no relatório final, em "Decisões tomadas sem o Marcelo".
5. **Cartão travado:** pule, registre e siga. Pular nunca é motivo para parar.
6. **Únicos motivos para parar tudo:** a DP1 sumiu do `docs/estado.md` e o requisitos não traz as decisões novas; ou continuar arriscaria perder dados que não são seus. Mesmo assim, escreva o relatório final antes.
7. **Cota ou falha de provedor:** espere em segundo plano (15 a 30 minutos), troque de família de modelo se precisar e tente de novo. Nunca pergunte.

## Papel

Você é o coordenador. Você planeja, divide em cartões, despacha trabalhadores do CAO, integra e verifica. Quem implementa, revisa e pesquisa são os trabalhadores:

- **Gemini 3.8 Flash, esforço alto**, pelo Antigravity CLI (`agy`): cartões mecânicos e bem especificados, documentação, infraestrutura de testes, pesquisa só de leitura e revisão do trabalho do Codex.
- **Codex com `gpt-6.1-terra`, esforço médio**: depuração, mudanças no núcleo, no console e no vídeo, refatorações que cruzam crates, resolução de conflitos e revisão do trabalho do Gemini.

Você só edita código para integrar: resolver um conflito pequeno ou corrigir menos de 20 linhas quando delegar sairia mais caro. Não use subagentes do Claude (a ferramenta Agent). Todo trabalho delegado vai para o CAO.

## Economia de tokens (obrigatório)

1. **Leia o mínimo.** `CLAUDE.md` e `docs/requisitos.md` uma vez. Do `docs/plano-geral.md`, só as tabelas das seções 3, 4 e 5. Do `docs/estado.md`, só a DP1. Os achados do `docs/relatorios/revisao-geral.md` você busca pelo ID, com `grep`. Leituras grandes vão para um trabalhador de pesquisa, que devolve um resumo curto.
2. **Diff nunca entra no seu contexto.** Use `git diff --stat` e o veredito do revisor.
3. **Saída longa vai para arquivo** em `$O/logs/`. Você lê só o código de saída e `tail -n 5`.
4. **Cada cartão é um arquivo** em `$O/cartoes/`, escrito uma vez e enviado com `--message-file`. Nunca cole cartão longo na linha de comando.
5. **Resultado padronizado.** Todo trabalhador termina com o bloco `RESULTADO_INICIO` … `RESULTADO_FIM`, de no máximo 25 linhas. Você extrai só isso: `cao agent result ID | sed -n '/RESULTADO_INICIO/,/RESULTADO_FIM/p'`.
6. **Esperar custa zero.** Um único script, `$O/bin/esperar`, faz o polling do `cao agent status` a cada 60 segundos e sai quando todos os trabalhadores indicados saírem de `processing`. Rode-o em segundo plano e deixe a notificação te chamar. Nada de polling manual.
7. **Livro curto de estado** em `$O/livro.md`: uma linha por cartão (ID, trabalhador, terminal, branch, SHA, estado). Depois de uma compactação de contexto, releia só ele e a DP1.
8. **Um trabalhador novo por cartão,** com contexto limpo. Apague o terminal ao fim (`cao agent cancel --delete ID`). Cartão grande demais para uns 30 mil tokens do trabalhador vira dois cartões.
9. **Paralelismo:** até 4 trabalhadores ao mesmo tempo (2 Gemini e 2 Codex), só com cartões que mexem em arquivos diferentes.

`$O` é `~/sonic1-ext/trabalho/orquestracao`, fora do repositório. Nada de `$O` entra no git.

## Fatos de partida (28/11/2026)

Uma execução anterior, pelo Codex (sessão `01a223e0-b362-7883-988c-32131a5a087d`), deixou isto:

- **PRs em rascunho, empilhados:** #3 (X0), #4 (X1), #5 (Y0), #6 (Y1 parcial), #8 (X2 parcial), #9 (X3 parcial). O #7 está fora da pilha (`[CONGELADO]`, modos dos scripts). O topo da pilha é a branch `x3-guarda`. O relatório dela está em `docs/relatorios/resumo-execucao-2026-11-28.md` daquela branch.
- **A guarda da ROM falha na `main`.** Ela passava no `4892d3b`, onde os hashes foram gravados. No pai de `b357d53` já muda o áudio do `boot-demos`. No próprio `b357d53` ("audio gain control and frame stepping") mudam a imagem, a RAM e o áudio. A guarda de síntese também falha. Nenhum hash foi alterado.
- **O anti-ROM local falha** por um Wasm de 580 KB guardado nas refs internas `refs/codex/turn-diffs/...`. Não é a ROM, e a CI não vê essas refs.
- **X2:** a comparação por SHA-1 foi feita, e o que só existia na cópia interna já está em `~/sonic1-ext/importado-da-copia-interna/`, conferido. Só faltou apagar a cópia interna `sonic1-ext/`, porque o revisor automático do Codex recusou o comando.
- **A pasta principal do repositório ficou na branch `arquivo/widescreen-2026-11`.** Nela há a mudança de modo dos hooks, ainda não commitada, e estes arquivos não rastreados:
  - `docs/plano-geral.md`, `docs/relatorios/revisao-geral.md`, `docs/relatorios/aprendizados-akita.md`;
  - `docs/pedidos/proposta-revisao-requisitos.md`, `docs/pedidos/prompt-pesquisa-realce-visual.md`, `docs/pedidos/prompt-execucao-etapa.md` e este prompt;
  - os resultados da pesquisa de realce visual: `docs/deep-research-report.md` e `docs/Gemini_Planejamento-de-Realce-Visual-WebSonic_20261128-1843.md`;
  - `site/pkg/`, que é build local e fica fora do git.
- Há worktrees antigos em `/tmp/websonic-*` e alguns marcados como `prunable`.

## Fase 0: preparar o terreno (uma vez)

1. **Repositório.**
   - Rode `git worktree prune`.
   - Não mexa na pasta principal além de ler os arquivos acima. Todo trabalho acontece em worktrees dentro de `$O/wt/`.
2. **CAO isolado do websonic.** Siga como referência a instalação do projeto OoT, que fica ao lado deste repositório: `../oot/scripts/cao-linux.py` e `../oot/docs/worktrees/CAO_LINUX.md`.
   - Crie `$O/venv` com o CAO 2.5.5, por `uv`.
   - O ambiente vale para o servidor e para o cliente: `CAO_HOME_DIR=$O/cao`, `CAO_API_HOST=127.0.0.1`, `CAO_API_PORT=19991` (o OoT usa a 19989), `TMUX_TMPDIR=$O/tmux` e, se o servidor exigir, `CAO_AUTH_LOCAL_TOKEN` lido de `$O/local-token` (modo 600).
   - Suba o `cao-server` em segundo plano e rode `cao init` se ele pedir.
   - Scripts auxiliares ficam em `$O/bin/`, em shell. Nada disso entra no repositório.
3. **Antigravity sem prompts.** No `providers/antigravity_cli.py` do `$O/venv`, troque `command_parts = ["agy", "--dangerously-skip-permissions"]` por:

   ```python
   command_parts = ["env", "-u", "CAO_AUTH_LOCAL_TOKEN", binary, "--sandbox", "--mode", "auto", "--settings", '{"useG1Credits":false}']
   ```

   Use `auto` para todos os perfis do websonic. No OoT, os revisores em `plan` ficavam parados em `waiting_user_answer`.
4. **Codex sem prompts.** Acrescente ao `~/.codex/config.toml` um perfil novo, sem alterar nada que já exista:

   ```toml
   [profiles.websonic-trabalhador]
   model = "gpt-6.1-terra"
   model_reasoning_effort = "medium"
   approval_policy = "never"
   sandbox_mode = "workspace-write"
   ```

   Os perfis do CAO para o Codex usam `codexProfile: websonic-trabalhador`. Nunca use `allowedTools: ["*"]`: isso liga o `--yolo` e desliga o sandbox.
5. **Perfis do CAO** em `$O/perfis/`, instalados com `cao install`. Todos com `mcpServers: {}`:

   | Perfil | Provider | Modelo | Ferramentas |
   | --- | --- | --- | --- |
   | `websonic_impl_gemini` | `antigravity_cli` | `gemini-3.8-flash-high` | `fs_read`, `fs_write`, `execute_bash` |
   | `websonic_impl_codex` | `codex` | `gpt-6.1-terra` | `fs_read`, `fs_write`, `execute_bash` |
   | `websonic_rev_gemini` | `antigravity_cli` | `gemini-3.8-flash-high` | `fs_read`, `execute_bash` |
   | `websonic_rev_codex` | `codex` | `gpt-6.1-terra` | `fs_read`, `execute_bash` |
   | `websonic_pesq_gemini` | `antigravity_cli` | `gemini-3.8-flash-high` | `fs_read` |

   O corpo de todos os perfis diz: siga o cartão; trabalhe só no worktree indicado; não faça push; não use ferramentas MCP; não pergunte nada, decida pela opção conservadora e siga; termine sempre com o bloco `RESULTADO_INICIO` … `RESULTADO_FIM`.
6. **Teste de fumaça.** Mande a cada perfil um cartão trivial num worktree descartável: criar um arquivo, rodar `cargo --version`, commitar localmente e responder o bloco. Cada um precisa terminar sem passar por `waiting_user_answer`. Se passar:
   - responda com `cao agent send-message`;
   - ajuste a configuração (por exemplo, a confiança do diretório no Codex);
   - repita até passar.

   Registre no livro o que funcionou.
7. **Scripts** em `$O/bin/`:
   - `esperar ID...`: polling a cada 60 segundos. Se um trabalhador entrar em `waiting_user_answer`, o script manda sozinho, até duas vezes, a mensagem "Não pergunte. Decida pela opção mais conservadora, siga e termine com o bloco RESULTADO." Depois disso, marca o trabalhador como travado.
   - `portoes DIR`: roda os portões num worktree, grava os logs e imprime uma linha por portão (ok, falhou ou NÃO RODADO, com o motivo) e o resultado das guardas.
     - O anti-ROM roda num clone temporário com só as branches e as tags, como a CI faz, por causa das refs internas do Codex.
     - Os portões são os mesmos da seção "Portões locais" de `docs/pedidos/prompt-execucao-etapa.md`, com `cargo xtask guarda` no lugar da linha das guardas, quando ele existir.

## O PR único

1. Crie a branch `integracao/plano-geral` a partir de `x3-guarda` e faça merge de `x0-modos-congelados` nela. O worktree de integração fica em `$O/wt/integracao`.
2. Traga para a integração os arquivos não rastreados listados nos fatos de partida. Quando um deles já existir na branch com conteúdo diferente, fique com o mais recente pela data de modificação e registre. Os dois relatórios da pesquisa vão para `docs/relatorios/`. Antes de commitar, confira que nenhum deles tem caminho absoluto da máquina nem conteúdo da ROM.
3. Faça o push e abra **um único PR**, em rascunho, de `integracao/plano-geral` para `main`, com o título `Plano geral: saneamento, revisões e arquitetura (PR único)`. O corpo traz a lista de cartões com caixas de marcar.
4. Feche os PRs #3 a #9 com o comentário "Substituído pelo PR único #N." Não apague as branches.
5. **Os trabalhadores nunca fazem push.** Cada cartão sai de `integracao/plano-geral` num worktree próprio (`$O/wt/<ID>`) e numa branch local `cartao/<ID>`.
6. **Integração:** com o veredito APROVADO do revisor, você faz `git merge --no-ff cartao/<ID>` na integração. Rode `$O/bin/portoes` nela. Se der conflito, crie um cartão de conflito para o Codex. Depois de cada lote integrado, faça o push. O PR único se atualiza e a CI roda.
7. **Nunca faça merge na `main`.** A `main` é protegida, e o merge é do Marcelo.

## Ciclo de cada cartão

1. Escreva o cartão em `$O/cartoes/<ID>.md`. Ele contém:
   - o objetivo e os IDs do plano e dos achados;
   - o SHA de base, o worktree e a branch;
   - os arquivos que o trabalhador pode tocar e os proibidos (congelados: `oracle/`, `oracle2/`, `crates/fidelidade/`, `crates/corpus/`, `refs/`, `cobertura/`, `diferencial/`, manifesto e exclusões);
   - os critérios de aceite e os portões (`$O/bin/portoes`);
   - as regras fixas: português, frases curtas, sem travessão, Conventional Commits, sem linha de atribuição, nada derivado da ROM no git, sem caminho absoluto da máquina, teste que falha se corrige no jogo, sem emulação do 68000 nem do Z80, hash de guarda só muda com mudança de comportamento prevista no cartão;
   - o formato do bloco `RESULTADO` (estado, branch, SHA, arquivos alterados, uma linha por portão, guardas iguais sim ou não, até três linhas de notas).
2. Crie o worktree e despache com `cao agent handoff <perfil> --message-file <cartão> --working-directory <worktree> --no-wait --json --description <ID>`. Anote o terminal no livro.
3. Rode `esperar` em segundo plano e encerre o turno com uma linha de progresso.
4. Quando a notificação chegar, extraia o bloco `RESULTADO`. Se o estado for ok, mande um revisor da outra família, num worktree só de leitura do mesmo SHA, com um cartão de revisão. O revisor confere os critérios de aceite, roda os portões e devolve APROVADO ou REPROVADO com até 10 linhas.
5. Com REPROVADO, faça uma rodada de correção com um trabalhador novo, levando as notas do revisor. Se reprovar de novo, pule o cartão e registre.
6. Com APROVADO, integre (seção anterior) e atualize o livro.

## Ordem dos cartões

1. **G0, a regressão das guardas (Codex, primeiro).** Descubra o que mudou de `4892d3b` até a `main`, olhando primeiro `b357d53` e o pai dele. Faça a bissecção por trecho do diff, não só por commit. O oráculo decide qual comportamento é o fiel: use as comparações das etapas 7 e 8 (scripts em `scripts/arquivo/`, `cargo xtask video-comparar`, relatório do som).
   - Se a `main` se afastou do oráculo, desfaça ou corrija os trechos culpados até as guardas voltarem aos hashes gravados.
   - Se a `main` é a fiel e os hashes antigos estavam errados, atualize os hashes num commit `[COMPORTAMENTO]`, com a prova do oráculo.
   - Uma pista: `b357d53` trouxe controle de ganho de áudio, que é recurso fora de ordem (E3), mas a RAM também mudou, o que aponta para o núcleo.

   Enquanto o G0 roda, despache em paralelo só cartões que não mudam o comportamento: documentação, infraestrutura de testes e o fim do X2.
2. **X2 (fim):** confira o relatório da comparação. Apague a cópia interna `sonic1-ext/` se tudo que for único já estiver conferido em `~/sonic1-ext/importado-da-copia-interna/`. Se o ambiente recusar o comando, pule e registre.
3. **X3 a X7,** pela tabela do plano. O X7 inclui a entrada crua no modo fiel (D2 e D3). Cartões que mudam o núcleo, o console ou o vídeo só depois do G0.
4. **X8 a X15:** só se o `docs/requisitos.md` já trouxer as decisões novas. Senão, pule todos e registre.
5. **Y:** o Y0 já está feito (a lista está no PR #5, que agora está na integração). Siga com Y1 a Y4 pela lista. O Y5 aplica ou descarta os patches de `docs/pedidos/`. A assinatura do manifesto fica como pendência do Marcelo.
6. **Z1 a Z8.** O Z7 roda se um dos dois relatórios da pesquisa trouxer os requisitos de arquitetura para agora (o entregável 5 do prompt da pesquisa). Senão, pule o Z7. O Z1 e o Z4 viram vários cartões pequenos.

## Regras que valem sempre

- O `docs/requisitos.md` é a fonte de verdade. As exceções são as da DP1.
- Nada derivado da ROM entra no git. Antes de cada push, confira `git diff --stat` da integração e procure arquivos binários ou grandes.
- Nunca use `--no-verify`, nunca desligue hooks, nunca faça force push na `main` nem na integração.
- Um portão que não roda no host fica NÃO RODADO, com o motivo, e nunca aparece como aprovado. A CI cobre o que falta.
- Separe fato, inferência e desconhecido. Não invente medição.

## Fim

Quando não sobrar cartão executável:

1. Rode `$O/bin/portoes` na integração e confira a CI do PR único com `gh pr checks`. Corrija o que falhar com novos cartões.
2. Mande um revisor Codex fazer a revisão do PR inteiro contra o plano e o requisitos, com o checklist do Prompt 2 de `docs/pedidos/prompt-execucao-etapa.md`. Ele devolve só a tabela de achados e o veredito.
3. Grave `docs/relatorios/resumo-execucao-<data>.md` na integração, com:
   - a tabela de cartões (feito, pulado);
   - o trabalhador de cada um;
   - as provas principais;
   - o resultado do G0;
   - "Decisões tomadas sem o Marcelo";
   - "Puladas", com o que o Marcelo precisa fazer.

   Faça o push e atualize o corpo do PR com `gh pr edit --body-file`. Tire o PR do rascunho só se a CI estiver verde e as guardas passarem.
4. Desligue os trabalhadores restantes e o `cao-server`.
5. Abra o handoff no ai-memory.
6. Avise o Marcelo pela ferramenta de notificação, se existir.
7. Mensagem final: o link do PR, a tabela curta e o caminho do relatório. Sem perguntas.

**Lembrete final: não pergunte, não pare, um PR só. Decida, registre e siga até o fim.**
