# Aprendizados dos projetos do Akita para o WebSonic (28/11/2026)

Estudo de três repositórios Rust do Fábio Akita (`akitaonrails` no GitHub), escolhidos entre 38 por terem relação direta com o WebSonic. O objetivo é tirar ideias de processo e de arquitetura, não código.

## Como o estudo foi feito

- Os repositórios foram clonados numa pasta temporária, fora do projeto, sem os vídeos do Git LFS.
- Só li a documentação, a estrutura e as configurações. Não compilei nem rodei nada, e nenhum trecho de código foi copiado.
- Versões estudadas: `rea-colin-mcrae-recomp` no commit `52c9795` (01/11/2026), `ai-jail` no `83339b7` (26/11/2026) e `nes-to-sms` no `c87011a` (20/09/2026).
- Licenças: `rea-colin-mcrae-recomp` e `nes-to-sms` não têm licença, o que quer dizer todos os direitos reservados. Servem para ideias, nunca para cópia. O `ai-jail` é GPLv3, e usá-lo como ferramenta não traz problema.
- Li só uma parte das cerca de 9 mil linhas de documentação do primeiro projeto. Onde algo não foi conferido, o texto diz.

## Resumo

Vale a pena. Os três projetos se complementam:

- **`rea-colin-mcrae-recomp`** é o parente mais próximo: reconstrói um jogo inteiro em Rust, com os dados vindos da cópia do jogador. Dele vêm as melhores ideias de **organização da prova**: uma auditoria honesta do que está provado, desvios declarados, um registro de evidências e o contrato da GPU.
- **`ai-jail`** resolve o que o devcontainer fazia, sem contêiner. É a peça que falta no S4.
- **`nes-to-sms`** é um recompilador que parou em muros estruturais. Ele confirma o E1, e ainda ensina sobre oráculo, decisões registradas e ritmo de trabalho.

Mudanças sugeridas na proposta de revisão do requisitos: seção 4.

## 1. `rea-colin-mcrae-recomp`

**O que é.** Uma reconstrução do Colin McRae Rally de 1998 (Windows) em Rust. O repositório não tem nenhum arquivo do jogo: um importador verifica a instalação do jogador e copia os dados para uma pasta ignorada pelo git. São 12 crates, cerca de 260 mil linhas de Rust e quase 3 mil testes. O trabalho levou cerca de 13 dias, de 20/10 a 02/11/2026, com agentes de IA.

**A diferença para o WebSonic.** A prova dele é estática: a reconstrução é conferida lendo o disassembly do executável, instrução por instrução. O WebSonic compara a memória inteira com o oráculo, quadro a quadro, o que é bem mais rígido. Isso explica parte da diferença de ritmo, e não é motivo para afrouxar o nosso critério.

### Aprendizados

1. **Duas branches permanentes.** A `main` é a preservação 1:1, e a `modern` traz as melhorias (resoluções altas, widescreen, 144 fps, filtros). A `modern` fica sempre à frente: todo commit da `main` é levado para ela. Cada branch gera o seu binário. Hoje a `modern` está 48 commits à frente.
   - **Para nós:** é uma resposta concreta à pergunta do E3. O custo é manter a `modern` em dia a cada commit da `main`. Com as refatorações grandes que vêm (P1 a P5), o código de widescreen entraria em conflito o tempo todo.
   - **Sugestão:** agora, a branch de arquivo, sem manutenção, como já decidido. Quando as fases futuras começarem, escolher entre toggles no núcleo (o que o requisitos diz hoje) e o modelo `main` + `modern`. Nos dois casos, com a regra do item 6.

2. **Auditoria por categorias, rotina por rotina.** O mapa dele diz "119 de 119 itens completos", mas a auditoria separada mostra a verdade: das 1.413 funções do jogo, 56% estão na categoria A (verificadas 1:1), 26% na B (implementadas, mas com partes simplificadas) e 18% na C (modos não implementados).
   - **Para nós:** é exatamente o problema do E5 e do T1. Existe código de zonas e chefes que nunca foi provado. Sugestão: classificar cada rotina do disassembly em A (provada contra o oráculo), B (implementada sem prova) e C (não implementada ou excluída com aprovação), com a contagem gerada por um `xtask` a partir do mapa de rótulos e da cobertura. Um jogo por vez.

3. **Mapa de progresso com marcadores e contagem no fim.** Cada item tem um ID estável e um marcador: `[x]` feito e testado, `[~]` parcial, `[ ]` não feito, `[?]` bloqueado. As últimas linhas do arquivo trazem os contadores, que dá para acompanhar com `tail`.
   - **Para nós:** o `docs/estado.md` é narrativo e ficou desatualizado (achado DOC2). Um mapa assim, por jogo, com a contagem recalculada a cada marco, mostra o estado real sem precisar ler a história.

4. **Registro de evidências com vocabulário fixo.** Cada registro tem a pergunta, o arquivo e o hash, o comando usado, as observações, as inferências com grau de confiança, os limites e o próximo passo. O vocabulário é fixo: **observado** (lido direto do arquivo ou de uma execução controlada), **derivado** (calculado, como um hash), **inferido** (interpretação apoiada em observações) e **desconhecido**.
   - **Para nós:** a base de conhecimento já exige evidência. Esse vocabulário deixa claro o que é fato e o que é hipótese, uma confusão que aparece hoje em partes do `docs/estado.md` e do `oraculos.md`.

5. **Desvios declarados, num arquivo próprio.** Cada diferença intencional em relação ao original tem uma linha com o mecanismo original, a reconstrução e o motivo. O que ainda está sendo recuperado fica no mapa de progresso, não ali. Há também uma matriz de versões: uma canônica e as outras como "variantes de comparação".
   - **Para nós:** os nossos desvios estão espalhados: 60 Hz exatos em vez de 59,92, tempo nominal no navegador, áudio reamostrado, console sem TMSS, as exclusões de memória. Sugestão: um `docs/desvios.md`. A tabela de ROMs da proposta já segue a ideia da versão canônica.

6. **O backend moderno passa nos mesmos testes do fiel.** As regras dele dizem: não modernizar um comportamento enquanto ele ainda está sendo recuperado, e todo backend moderno implementa uma interface já definida e passa nos mesmos testes de contrato. Na GPU isso vira um crate de contrato, sem nenhum código de GPU dentro: cada backend recebe o mesmo quadro e precisa bater byte a byte com o renderizador da CPU, que funciona como oráculo.
   - **Para nós:** serve direto ao E4 (vídeo na GPU por `wgpu`). Nós apagamos os testes da GPU em `bd02876`, porque eles comparavam um caminho removido. Sugestão: voltar com um teste de conformidade desse tipo, comparando a GPU com o renderizador fiel da CPU na cor de 9 bits, assim que a GPU voltar a desenhar.

7. **Regras de reconstrução escritas para o agente.** Três lições que custaram caro a ele:
   - Não confiar no pseudocódigo do descompilador para comparações com e sem sinal. É preciso olhar a instrução.
   - Reconstruir a rotina inteira, e não parar no primeiro uso do resultado.
   - Testar a rotina no caminho real do chamador, na ordem real, e não só isolada com valores sintéticos.
   - **Para nós:** valem para o 68000 com outros nomes: `bhi`/`bcs` contra `bgt`/`blt`, `ext.w`, `muls` contra `mulu`. Sugestão: escrever essas três regras no `CLAUDE.md`. A nossa comparação com o oráculo pega esses erros, mas só depois. A regra evita o erro antes.

8. **Perfis com os arquivos esperados e os seus hashes.** Um arquivo de perfil lista os arquivos da instalação do jogador, com tamanho e hash. O importador confere antes de importar e confere de novo a cada carga.
   - **Para nós:** com vários jogos, um perfil por jogo (ROMs, BIOS, combinações lock-on) pode ser a fonte única para três coisas: a verificação da pasta externa, o `refs/rom-hashes.txt` do anti-ROM e a tabela de ROMs do requisitos.

9. **Portão contra caminhos absolutos.** Um script da CI falha se um caminho da máquina do desenvolvedor entrar no git.
   - **Para nós:** este estudo achou dois caminhos absolutos da sua máquina nos documentos novos (caminhos pessoais absolutos) e os corrigiu. Um portão desses evitaria isso em repositório público.

**O que não copiar:**
- O critério de prova, que é mais brando que o nosso.
- Os lints: ele não proíbe `unsafe` e tem 11 blocos.
- Os scripts em Python, que o nosso requisitos proíbe.

## 2. `ai-jail`

**O que é.** Um sandbox para agentes de IA no Linux, feito com bubblewrap, Landlock e seccomp. O próprio README avisa que ele previne acidentes de um agente confiável, mas falível, e não é uma barreira contra código hostil.

**Como ele cobre o S4 (sair do devcontainer):**
- **Home privada:** o agente recebe um `$HOME` vazio. Chaves SSH, a chave de assinatura e outras credenciais do host ficam invisíveis. Só a pasta do Claude Code (`~/.claude`) é montada, para ele já entrar logado.
- **Pastas extras com controle:** `--map` libera uma pasta só para leitura e `--rw-map` para escrita. Dá para expor `~/sonic1-ext/rom` e `disasm` só para leitura, e `trabalho` para escrita.
- **Rede:** desligada por padrão. Só passam a API do modelo e os registros de pacotes (crates.io, npm).
- **GitHub com o menor poder possível:** a opção simples (`--github`) compartilha o seu token inteiro e aparece marcada como "aberta". A melhor é o `ai-jail forge`, que usa um GitHub App instalado só no repositório do websonic. O agente consegue fazer push ali e em mais nenhum dos seus repositórios. Você precisa criar o App no GitHub; o `ai-jail` não faz isso sozinho.

**Limites e o que testar:**
- Não testei o `ai-jail` aqui.
- O Claude Code também usa bubblewrap no próprio sandbox. A documentação do `ai-jail` não fala de um sandbox rodando dentro do outro. Pode funcionar, ou pode ser preciso desligar o do Claude Code e deixar o `ai-jail` como única camada. É o primeiro teste a fazer.
- GPU, tela e áudio vêm desligados. Os testes de navegador e de GPU podem precisar de liberação mais tarde.
- O host já tem `bwrap` e `paru`, então a instalação pelo AUR é possível.

**Sugestão:** adotar o `ai-jail` no R0, no lugar do papel de isolamento que o devcontainer tinha, com a credencial `forge` presa ao repositório.

## 3. `nes-to-sms`

**O que é.** Um tradutor automático de ROMs do NES para o Master System: lê o código do 6502 e gera código do Z80. Foi pausado em 20/09/2026, depois de 3,8 meses, 348 commits e cerca de 110 mil linhas. Chegou a rodar Super Mario Bros. e Castlevania, devagar. Os jogos mais difíceis não chegam a desenhar a tela.

**Por que parou.** Os dois muros que o README descreve são estruturais:
- O código traduzido é várias vezes mais lento. Só a imitação das flags do 6502 custa cerca de 40 instruções do Z80 por soma.
- Cada jogo diverge alguns quadros depois de ligar, por código que roda da RAM, saltos calculados e tempo das interrupções.

Isso confirma o E1: uma recriação nativa, rotina por rotina, evita os dois muros.

### Aprendizados

1. **O oráculo também erra.** Uma divergência que ficou meses sem explicação vinha da própria referência, que não modelava uma leitura do hardware. O código traduzido estava certo. Isso confirma que o nosso desenho está certo em ter dois oráculos, regra de desempate e um comparador testado com divergências plantadas. Também reforça manter registradas as diferenças entre os oráculos, como a D1a a D1c.
2. **Decisões numeradas e "assentadas".** As decisões de base têm número e são citadas pelo número: validação diferencial, falhar quando algo é desconhecido, validação em emulador real. Para nós: um registro de decisões numeradas (`docs/decisoes/NNNN-nome.md`), com contexto, evidência e data. As nossas decisões hoje estão espalhadas pelo `docs/estado.md`, pela base de conhecimento e pelo requisitos.
3. **Ritmo de trabalho.** A diretriz dele manda o agente seguir adiante sem parar para relatar a cada passo, juntar as perguntas e só chamar o dono quando a decisão depende dele de verdade. Para nós, com o fluxo de PR já decidido, o agente poderia emendar sub-etapas, cada uma num PR, e trazer as decisões em lote. Hoje o CLAUDE.md manda parar a cada sub-etapa. Isso reduziria as interrupções, mas muda o fluxo do requisitos: **exige decisão do Marcelo**.
4. **Fatos do jogo em dados, motor genérico.** Os fatos de cada jogo ficam em perfis, e o motor não sabe qual jogo está rodando. Para nós, com vários jogos: o que é de cada jogo (endereços, região, console) sai do mapa de rótulos e de perfis de dados (P5), e não fica espalhado como números no código, como hoje no console (achado D1).
5. **Validação por rotina desde o primeiro dia.** O arnês que valida uma rotina isolada achou dois bugs reais assim que entrou. Isso reforça o nosso teste por rotina como primeira linha, antes da comparação quadro a quadro.

**O que não copiar:** a abordagem de tradução automática, que o E1 já descartou, e as 16 mil linhas de Python.

## 4. O que muda na proposta de revisão do requisitos

Nenhuma destas mudanças entrou ainda em `docs/pedidos/proposta-revisao-requisitos.md`. Elas esperam a sua decisão.

| # | Assunto | Na proposta hoje | Sugestão |
| --- | --- | --- | --- |
| 1 | E3, recursos fora de ordem | Branch de arquivo | Manter. Registrar o modelo `main` + `modern` como opção para as fases futuras, a decidir quando elas começarem |
| 2 | S4, isolamento sem contêiner | "Sandbox do Claude Code no host" | `ai-jail`, com a credencial `forge` presa ao repositório. Primeiro teste: o sandbox do Claude Code dentro dele |
| 3 | Prova | Cobertura e bugs injetados | Somar a auditoria A, B e C por rotina, por jogo, com a contagem gerada pelo `xtask` |
| 4 | Desvios | Espalhados | Novo `docs/desvios.md`, com a matriz de versões canônicas e de comparação |
| 5 | Decisões | Tabela do requisitos e textos soltos | Registro de decisões numeradas em `docs/decisoes/` |
| 6 | Arquivos do jogador | Tabela de hashes na proposta | Um perfil por jogo, fonte única da verificação, do anti-ROM e da tabela |
| 7 | GPU | Não previsto | Teste de conformidade byte a byte contra o renderizador da CPU |
| 8 | CI | Não previsto | Portão contra caminhos absolutos da máquina do desenvolvedor |
| 9 | `CLAUDE.md` | Não previsto | As três regras de reconstrução do item 1.7 |
| 10 | Ritmo | Parar a cada sub-etapa | Seguir adiante com um PR por sub-etapa e trazer as decisões em lote. **Exige decisão do Marcelo** |
