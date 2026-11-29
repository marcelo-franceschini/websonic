# Revisão R6.04: ramos e testes do driver de som

Base examinada: `e55af5e`.
Documento de pesquisa e revisão técnica referente ao item R6.04 do plano de conciliação das etapas 0 a 8.

## 1. Escopo e objetivos

O objetivo deste relatório é registrar o levantamento detalhado sobre os desvios de controle e decisões em `crates/core/src/som/driver.rs`, confrontando os testes sintéticos em `crates/teste-som/tests/driver.rs` com as evidências de execução e as lacunas frente à prova com o oráculo.

## 2. Levantamento de desvios e ramos no driver

O exame do código em `crates/core/src/som/driver.rs` identificou os seguintes pontos relevantes de decisão e fluxo:

1. `esperar_ym_livre` (linha 279): laço de polling com teto fixado em `LIMITE_ESPERA`. Em esgotamento do tempo gravado, aciona `estourou()`.
2. `set_duration` e `duracao_direta` (linha 488): controle de duração de nota quando a duração não é especificada de forma explícita.
3. Tratamento de término e ponteiro de dados (linha 959): avanço de ponteiro de dados e atualização de estados de canal.
4. `cfStopTrack` (linhas 1315 e 1320): ao parar a trilha de um canal PSG, verifica se a voz é `0xE0` ou `0xC0` e consulta o bit 7 de `V_SPCSFX_PSG3_TRACK` para decidir se restaura o canal BGM ou mantém o efeito especial.
5. `StopSFX` (linhas 1874 e 1879): ao parar efeito sonoro em canal PSG, restaura ponteiros. Diferentemente de `cfStopTrack`, não realiza a leitura do bit de execução de `V_SPCSFX_PSG3_TRACK` antes de atribuir o endereço especial para as vozes `0xE0` e `0xC0`.
6. Desativação de trilha (linha 2154): desativação de canal quando a flag correspondente é limpa.

## 3. Testes sintéticos existentes

A suíte em `crates/teste-som/tests/driver.rs` contém 15 testes aprovados:
- Roteiros para bugs conhecidos: BK_0276, BK_0277, BK_0278, BK_0286, BK_0287, BK_0290, BK_0291 e BK_0292.
- Testes estruturais de fila: escrita de bytes, rejeição de efeito de prioridade menor frente a prioridade mais alta, perda de fila na inicialização.
- Testes de temporização e espera: comportamento de canal DAC livre e tratamento de estouro quando sem tempo gravado.
- Testes de síntese básica: carregamento de trilha mínima e sequência de escrita de frequência e ativação de nota YM2612.

## 4. Lacunas identificadas

1. Roteiros de bugs conhecidos ausentes: os bugs BK-0282, BK-0283 e BK-0284 não possuem testes unitários específicos em `driver.rs`.
2. Assimetria entre `cfStopTrack` e `StopSFX`: a ausência de conferência do bit 7 de `V_SPCSFX_PSG3_TRACK` em `StopSFX` não possui caso de teste sintético isolado que compare os dois comportamentos.
3. Cobertura de ramos com anotação `decisao!`: diversos ramos utilizam condicionais diretas de Rust sem o registro explícito de cobertura por `decisao!`, o que impede a auditoria automática de mutantes nessas rotinas.

## 5. Limites frente à prova com o oráculo

A execução histórica da etapa 6 contra o oráculo jgenesis registrou igualdade em 78 casos de teste de músicas e efeitos. Essa evidência sustenta que as sequências acionadas pelas músicas e efeitos do jogo produzem saídas idênticas às da ROM de referência.

No entanto, essa prova não equivale à comprovação exaustiva de todos os ramos sintéticos:
- Casos de borda com filas corrompidas ou estados incomuns de canais não ocorrem nas músicas normais.
- A equivalência da rotina `StopSFX` em relação ao disassembly original necessita de validação direcionada com o oráculo antes de qualquer alteração de código.
- A fidelidade completa permanece condicionada à cobertura total de decisões e aos testes de auditoria executados com a ROM real.
