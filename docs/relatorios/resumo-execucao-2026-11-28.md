# Execução do plano geral, 28/11/2026

Execução parcial. A guarda da ROM falha mesmo na árvore sem o experimento widescreen, com o código da main. A causa ainda não foi apurada. Não há prova de preservação de comportamento para avançar com segurança nas mudanças do núcleo.

| Sub-etapa | Estado |
| --- | --- |
| X0 | Parcial. Hooks e DP1 no PR #3; outros scripts no PR congelado #7. Ambos em rascunho. |
| X1 | Parcial. Widescreen salvo na branch `arquivo/widescreen-2026-11` e documentos no PR #4, em rascunho. Guardas não passaram. |
| X2 | Comparação e cópia parciais; árvore interna preservada |
| X3 | Parcial: comando de guardas no PR #9 |
| X4 a X7 | Não executadas |
| Y0 | Lista dos 51 itens no PR #5, rascunho |
| Y1 | Parcial no PR #6, rascunho |
| Y2 a Y5, Z1 a Z6 e Z8 | Não executadas |
| X8 a X15 | Esperam o Portão R. |
| Z7 | Espera o Portão P. |

## PRs na ordem de merge

1. #3, X0, rascunho, base main.
2. #4, X1, rascunho, base X0.
3. #5, Y0, rascunho, base X1.
4. #6, Y1 parcial, rascunho, base Y0.
5. #8, X2 parcial, rascunho, base Y1.
6. #9, X3 parcial, rascunho, base X2.

O PR #7, com modos de arquivos congelados, fica fora da pilha, baseado em #6.

Nenhum foi fundido. A CI dos PRs foi reiniciada após atualizações; confira os resultados mais recentes no GitHub.

## Provas principais

Na branch X1, sem widescreen: `git hook run pre-commit`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `sh .github/checa-core.sh`, `sh .github/lints-core.sh`, `cargo test --workspace` e `npm test` passaram. O teste WebAssembly não executou porque `wasmtime` não está instalado.

A ROM usada tem o SHA-1 de referência `69e102855d4389c3fd1a8f3dc7d193f8eee5fe5b`. Em `guarda_rom`, `boot-demos` falhou: imagem obtida `1740665505036093994`, esperada `3602774700354957449`; RAM obtida `17155859011896989070`, esperada `6042897039587888314`; áudio obtido `2221889801152884418`, esperado `11918490079474580056`. O teste interrompe no primeiro caso; a guarda de síntese não foi executada pelo comando combinado. Na árvore com widescreen a imagem também divergiu, com valor `14095278224909755790`. Não foi identificada a causa da divergência anterior ao trabalho desta execução.

`sh .github/anti-rom.sh` falhou ao examinar o blob `224288bde1a7a8789cf99c20bdb35852bc92085a`, um Wasm de 580175 bytes em referências internas locais do Codex. Essas referências não foram removidas. O comando encadeado não chegou a rodar `cargo xtask anti-rom`.

## Decisões tomadas sem o Marcelo

O commit local da branch de arquivo foi refeito antes do push porque a troca a partir da main restaurou temporariamente os hooks sem permissão de execução. O segundo commit passou pelo hook. A cópia dos documentos no PR substitui referências a caminhos absolutos por descrições relativas.

## Puladas e pendências

A cópia interna de `sonic1-ext` tem 16 GB e não foi apagada. A comparação e a cópia parciais estão descritas na continuação abaixo. A guarda de imagem precisa ser investigada antes de se afirmar que a main tem os hashes esperados. O problema do anti-ROM em referências internas locais precisa de uma solução que preserve os dados. Falta executar as demais sub-etapas, concluir X0 e X1, acompanhar a CI e fazer a revisão independente.

## Continuação: revisão documental e investigação das guardas

Os PRs #5 e #6 estão abertos em rascunho. O PR #5 concilia os 51 itens de revisão, com cinco opcionais separados. O PR #6 atualiza parte da documentação do mapa de rótulos e protege o inventário contra uma pasta sem traces. Ambos são rascunhos, empilhados sobre o PR #4. A revisão independente ainda não foi feita.

Com a mesma ROM de referência, a guarda de ROM passou nos três casos no commit `4892d3b`, que gravou os hashes atuais. No primeiro pai de `b357d53`, o caso `boot-demos` teve a imagem e a RAM esperadas, mas áudio `8726471934731676846`, esperado `11918490079474580056`. No próprio `b357d53`, a imagem foi `1740665505036093994`, esperada `3602774700354957449`, e RAM e áudio também divergiram. A imagem desse commit coincide com a imagem da main atual. Isso localiza a mudança de imagem nesse commit, mas não identifica a linha responsável nem prova qual saída é fiel ao oráculo.

A guarda de síntese executada separadamente na árvore atual falhou no primeiro caso: amostras nativas de FM e PSG obtidas `(15842317775862371111, 15814880765758448781)`, esperadas `(9611194752363540245, 13742046299173440974)`. Os testes posteriores não rodaram por causa da primeira falha. Nenhum hash esperado foi alterado.

Na comparação do X2, SHA-1 confirmou 70.098 arquivos iguais, 1.147 arquivos ausentes da cópia externa e nenhum par diferente, sem incluir `ocultos/` nessa varredura. Os 1.147 ausentes, seis arquivos de `ocultos/` e quatro links simbólicos foram copiados sem sobrescrever para `importado-da-copia-interna/`; os 1.153 arquivos foram conferidos por SHA-1 e os quatro links por destino. Há 16.643 arquivos com mais de um hard link e 318 diretórios vazios, nove deles ausentes na pasta externa. A cópia interna foi preservada após a rejeição automática do comando de remoção; a preservação adicional dos hard links é descrita abaixo. A comparação inicial por rsync não substitui a prova SHA-1.

Uma revisão independente por subagente encontrou um erro no relato anterior da guarda, corrigido acima: na main divergiram imagem, RAM e áudio. Ela também apontou pendências de atualização deste relatório. A revisão não executou testes e não substitui a sessão nova de revisão formal.

O PR #7 restaura modos de scripts em caminhos congelados e fica fora da pilha. A comparação detalhada do X2 está em `docs/relatorios/comparacao-copia-externa.md`. Os 8.295 grupos de hard links e os 318 diretórios vazios foram preservados em cópias externas e conferidos. A revisão automática rejeitou o comando de remoção da cópia interna; ela continua intacta.

Em X3, `cargo xtask verify-js` passou a usar a lista de `npm test`, com 62 testes aprovados. Também foi preparado `cargo xtask guarda`, que executa as guardas de ROM e síntese separadamente e retorna falha se qualquer uma falhar. Os demais itens de X3 e a medição de tempo continuam pendentes. Um experimento em cópia histórica reverteu apenas a condição de máscara de sprites de `b357d53`; os três hashes divergentes não mudaram. Isso não descarta outras alterações desse commit.

Uma segunda revisão por subagente identificou dois defeitos corrigidos na branch do X3: a ROM informada por caminho relativo agora é resolvida antes de trocar o diretório do subprocesso, e o script arquivado interrompe o fluxo quando `corpus-trace` falha. A correção do script foi incorporada ao PR #6 e propagada às branches descendentes; elas continuam em rascunho.
