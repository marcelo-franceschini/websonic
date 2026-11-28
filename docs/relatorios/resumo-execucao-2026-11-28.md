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
