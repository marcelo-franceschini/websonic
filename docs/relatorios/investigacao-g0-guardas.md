# Relatório de Investigação: Regressão de Guardas (Cartão G0)

Data: 29/11/2026
Autor: Antigravity (Gemini 3.8 Flash)
Contexto: Investigação técnica das divergências nas guardas de ROM e de síntese entre os commits 4892d3b, b357d53 e a árvore de integração (PR #10).

## 1. Resumo Executivo

A guarda de ROM (`crates/console/tests/guarda_rom.rs`) e a guarda de síntese (`crates/console/tests/guarda_sintese.rs`) falham na base atual do PR #10 (`e49aa65`) quando confrontadas com os hashes esperados estabelecidos em `4892d3b`.
O commit `2c69a96` na branch `cartao/G0` alterou os valores esperados para os obtidos na implementação atual. Essa alteração não foi acompanhada de demonstração conclusiva de fidelidade perante o oráculo de referência, e o comparador `diferencial-abertura` acusa veredito `DIVERGE`.

Neste relatório, separam-se estritamente os fatos medidos por bissecção das hipóteses de causa ainda não comprovadas isoladamente. Os arquivos de guardas no repositório de integração foram mantidos intactos, sem incorporar os novos hashes. O cartão G0 permanece em aberto.

## 2. Bissecção por Commit (Observações Medidas)

A verificação histórica entre `4892d3b` e a integração atual registrou as seguintes medições:

1. **Commit 4892d3b (Linha de base das guardas):**
   - Imagem, RAM e áudio passavam nos três casos de `guarda_rom`: `boot-demos`, `partida-ghz1` e `lz-agua`.
   - Síntese nativa e taxas do site em `guarda_sintese` passavam integralmente.

2. **Commit 4f04760 e 8c88653 (Ajustes de áudio em crates/audio-saida):**
   - Alterou a reamostragem sinc e filtros na saída de áudio.
   - O áudio nos testes de guarda foi alterado pelo novo cálculo de arredondamento.
   - Imagem, RAM e síntese nativa de FM e PSG nos três casos permaneceram idênticas à linha de base de `4892d3b`.

3. **Commit eed39a2 (Pai direto de b357d53):**
   - Em `boot-demos`, imagem (`0x31ff_a080_6c6b_f089`) e RAM (`0x53dc_aed7_42e5_4cba`) permaneceram idênticas a `4892d3b`.
   - Em `partida-ghz1`, imagem (`0x3b7f_c415_150a_6e91`) e RAM (`0x5068_4ee5_3074_a4d8`) permaneceram idênticas a `4892d3b`.
   - Em `lz-agua`, imagem (`0x7fe1_8c6c_4143_34d9`) e RAM (`0x41b8_ca12_0d65_ba8e`) permaneceram idênticas a `4892d3b`.
   - Apenas os hashes de áudio divergiam dos valores de `4892d3b`, em decorrência das alterações de `audio-saida`.

4. **Commit b357d53 (Ganho de áudio, stepping e alterações no laço):**
   - Causou divergência simultânea de imagem, RAM e áudio nas guardas de ROM e síntese.
   - Em `boot-demos`, a imagem passou para `0x1828_160d_ec73_ca2a`, a RAM para `0xee15_dae0_2ccd_d58e`, e o áudio para `0x1ed5_bd00_87c7_eec2`.

## 3. Análise Quadro a Quadro: Medições vs. Hipóteses

### 3.1 Observações Medidas

1. **Divergência de RAM na transição para a voz da Sega (Quadros 167 a 301):**
   - Do quadro 0 ao 166, os hashes de imagem e RAM são estritamente idênticos entre antes e depois de `b357d53`.
   - No quadro 167, a RAM diverge.
   - A divergência de RAM persiste até o quadro 301.
   - No quadro 302, os hashes de RAM voltam a convergir e permanecem idênticos até o quadro 1019.
   - Código correlacionado: em `crates/core/src/abertura/mod.rs`, o commit `b357d53` incluiu uma chamada a `self.tratar_vblank()` na transição para o estado `Sega::Voz`.

2. **Divergência de RAM no carregamento da fase (Quadros 1020 a 1044):**
   - Antes de `b357d53`, a RAM permanecia com o mesmo hash estático (`0xbdd4a8f43e45080c`) durante os quadros 1019 a 1043 (25 quadros sem alteração do estado da RAM).
   - Após `b357d53`, o hash da RAM varia a cada quadro nesse mesmo intervalo, avançando o contador `V_VBLANK_COUNT`.
   - Código correlacionado: em `crates/console/src/lib.rs`, foi adicionado o envio de `EventoQuadro::Interrupcao { nivel: 6, pc: 0 }` durante a espera de `LevelDelay`.

3. **Divergência de Imagem no quadro 4549 (boot-demos):**
   - Dos quadros 0 a 4548, todas as imagens geradas por quadro são 100% idênticas entre `eed39a2` e a base atual.
   - No quadro 4549 (demo de Spring Yard Zone), surgem 27 pixels divergentes nas coordenadas x entre 121 e 126, y entre 116 e 132.
   - Na RAM correspondente ao quadro 4549, há apenas 42 bytes diferentes no espaço de 64 KB, situados em estruturas de objetos dinâmicos. As posições principais de câmera e personagem mantêm os mesmos valores.

### 3.2 Hipóteses de Causa e Mecanismo (Não Comprovadas em Isolamento)

1. **Hipótese de mecanismo para os 27 pixels em Spring Yard (quadro 4549):**
   - O disassembly de Sonic 1 indica que a rotina de colisão de anéis perdidos (`RingLoss`) alterna a verificação de física com base na paridade do contador de VBlank (`v_vblank_byte & 1`).
   - É plausível a hipótese de que o acréscimo ímpar de 25 contagens de VBlank em `LevelDelay` tenha invertido a paridade do contador, defasando a colisão dos anéis em 1 quadro no momento do salto em Spring Yard.
   - Ressalva: essa hipótese explica a localização dos pixels, mas não foi provada isoladamente por um teste que force a paridade original para confirmar a anulação dos 27 pixels divergentes.

2. **Hipótese sobre a fidelidade dos VBlanks adicionais:**
   - A introdução de VBlanks em `Sega::Voz` e `LevelDelay` teve como intenção manter o processador Z80 e o driver de áudio em atividade contínua.
   - Contudo, não está demonstrado se a quantidade de quadros, o momento de disparo e o comportamento de interrupções correspondem à temporização exata do hardware original da Mega Drive.

## 4. Confronto com o Comparador Diferencial

A execução do comparador `diferencial-abertura` contra o emulador de referência jgenesis com a ROM de referência REV01 apresentou os seguintes resultados:

1. **Concordâncias Observadas:**
   - As imagens geradas na abertura coincidem em 1170 quadros consecutivos (1170 de 1170 quadros idênticos).
   - As paletas (CRAM) e as posições de rolagem vertical (VSRAM) apresentam 100% de coincidência ao longo dos 1170 quadros.
   - A RAM do 68000 e a RAM do Z80 não apresentam divergências fora dos trechos assíncronos.
   - As 54.000 escritas de DAC registradas no Z80 coincidem com o oráculo.

2. **Divergências Observadas (Veredito DIVERGE):**
   - VRAM no quadro 354: divergência no hash de VRAM no quadro 354, após `DACDriverLoad`, embora os pixels renderizados e a CRAM permaneçam idênticos.
   - Contagem de escritas no fechamento da abertura (`Level_StartGame`, quadro 1166):
     - Vídeo: 96.554 esperadas versus 96.964 obtidas.
     - PSG: 531 esperadas versus 546 obtidas.
     - YM2612 pelo 68000: 2.944 esperadas versus 3.004 obtidas.
     - YM2612 pelo Z80: 280.810 esperadas versus 281.706 obtidas.
     - Barramento Z80 (sinais BUSREQ e RESET): 3.609 esperadas versus 3.625 obtidas.
   - O comparador sinaliza ocorrência de desalinhamento na fila de acessos de barramento Z80 em pontos de comutação de `BUSREQ`.

## 5. Conclusões e Recomendações

1. O commit `2c69a96` apenas substituiu os valores esperados das guardas pelos valores gerados pelo código modificado em `b357d53`, sem resolver as divergências apontadas pelo comparador de referência nem demonstrar a fidelidade do novo comportamento.
2. Não se deve integrar o commit `2c69a96` nem atualizar os hashes esperados das guardas no PR #10 enquanto o veredito do comparador for divergente e a fidelidade não for comprovada.
3. O cartão G0 deve permanecer aberto.
4. Alterações no núcleo, console ou vídeo devem ser evitadas até que a fidelidade das guardas e do oráculo seja restabelecida.
5. As tarefas seguintes no PR #10 devem priorizar cartões independentes focados em documentação, testes ou infraestrutura de suporte.
