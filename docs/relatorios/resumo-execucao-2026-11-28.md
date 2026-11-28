# Execução do plano geral, 28/11/2026

Execução parcial. A guarda da ROM falha mesmo na árvore sem o experimento widescreen, com o código da main. A causa ainda não foi apurada. Não há prova de preservação de comportamento para avançar com segurança nas mudanças do núcleo.

| Sub-etapa | Estado |
| --- | --- |
| X0 | Parcial. Hooks e DP1 no PR #3, em rascunho. Outros scripts ainda não foram restaurados. |
| X1 | Parcial. Widescreen salvo na branch `arquivo/widescreen-2026-11` e documentos no PR #4, em rascunho. Guardas não passaram. |
| X2 a X7, Y0 a Y5, Z1 a Z6 e Z8 | Não executadas. |
| X8 a X15 | Esperam o Portão R. |
| Z7 | Espera o Portão P. |

## PRs na ordem de merge

1. #3, X0, rascunho, base main.
2. #4, X1, rascunho, base X0.

Nenhum foi fundido. As verificações de CI estavam pendentes na última consulta.

## Provas principais

Na branch X1, sem widescreen: `git hook run pre-commit`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `sh .github/checa-core.sh`, `sh .github/lints-core.sh`, `cargo test --workspace` e `npm test` passaram. O teste WebAssembly não executou porque `wasmtime` não está instalado.

A ROM usada tem o SHA-1 de referência `69e102855d4389c3fd1a8f3dc7d193f8eee5fe5b`. Em `guarda_rom`, `boot-demos` falhou: imagem obtida `1740665505036093994`, esperada `3602774700354957449`; RAM e áudio obtidos coincidiram com o esperado. O teste interrompe no primeiro caso; a guarda de síntese não foi executada pelo comando combinado. Na árvore com widescreen a imagem também divergiu, com valor `14095278224909755790`. Não foi identificada a causa da divergência anterior ao trabalho desta execução.

`sh .github/anti-rom.sh` falhou ao examinar o blob `224288bde1a7a8789cf99c20bdb35852bc92085a`, um Wasm de 580175 bytes em referências internas locais do Codex. Essas referências não foram removidas. O comando encadeado não chegou a rodar `cargo xtask anti-rom`.

## Decisões tomadas sem o Marcelo

O commit local da branch de arquivo foi refeito antes do push porque a troca a partir da main restaurou temporariamente os hooks sem permissão de execução. O segundo commit passou pelo hook. A cópia dos documentos no PR substitui referências a caminhos absolutos por descrições relativas.

## Puladas e pendências

A cópia interna de `sonic1-ext` tem 16 GB e não foi apagada. A comparação exigida pelo X2 não foi feita. A guarda de imagem precisa ser investigada antes de se afirmar que a main tem os hashes esperados. O problema do anti-ROM em referências internas locais precisa de uma solução que preserve os dados. Falta executar as demais sub-etapas, concluir X0 e X1, acompanhar a CI e fazer a revisão independente.

## Continuação: revisão documental e investigação das guardas

O PR #5 concilia os 51 itens de revisão, com cinco opcionais separados. O PR #6 atualiza parte da documentação do mapa de rótulos. Ambos são rascunhos, empilhados sobre o PR #4. A revisão independente ainda não foi feita.

Com a mesma ROM de referência, a guarda de ROM passou nos três casos no commit `4892d3b`, que gravou os hashes atuais. No primeiro pai de `b357d53`, o caso `boot-demos` teve a imagem e a RAM esperadas, mas áudio `8726471934731676846`, esperado `11918490079474580056`. No próprio `b357d53`, a imagem foi `1740665505036093994`, esperada `3602774700354957449`, e RAM e áudio também divergiram. A imagem desse commit coincide com a imagem da main atual. Isso localiza a mudança de imagem nesse commit, mas não identifica a linha responsável nem prova qual saída é fiel ao oráculo.

A guarda de síntese executada separadamente na árvore atual falhou no primeiro caso: amostras nativas de FM e PSG obtidas `(15842317775862371111, 15814880765758448781)`, esperadas `(9611194752363540245, 13742046299173440974)`. Os testes posteriores não rodaram por causa da primeira falha. Nenhum hash esperado foi alterado.
