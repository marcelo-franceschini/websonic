# Relatório de Investigação: Regressão de Guardas (Cartão G0)

Data: 29/11/2026
Autor: Antigravity (Gemini 3.8 Flash)
Contexto: Investigação técnica das divergências nas guardas de ROM e de síntese entre os commits 4892d3b, b357d53 e a árvore de integração (PR #10).

## 1. Resumo Executivo

A guarda de ROM (`crates/console/tests/guarda_rom.rs`) e a guarda de síntese (`crates/console/tests/guarda_sintese.rs`) falham na base atual do PR #10 (`e49aa65`) quando confrontadas com os hashes esperados estabelecidos em `4892d3b`.
O commit `2c69a96` na branch `cartao/G0` alterou os valores esperados para os obtidos na implementação atual. Essa alteração não foi acompanhada de demonstração conclusiva de fidelidade perante o oráculo de referência, e o comparador `diferencial-abertura` acusa veredito `DIVERGE`.

Neste relatório, separam-se estritamente os fatos medidos nos logs de diagnóstico das hipóteses de causa não comprovadas em isolamento e de históricos não reproduzidos. Os arquivos de guardas no repositório de integração foram mantidos intactos, sem incorporar os novos hashes. O cartão G0 permanece em aberto.

## 2. Histórico de Commits e Bissecção

A verificação histórica entre `4892d3b` e a integração atual registrou os seguintes dados:

1. **Commit 4892d3b (Linha de base das guardas):**
   - O arquivo `crates/console/tests/guarda_rom.rs` continha os hashes de imagem, RAM e áudio atualizados nesse commit. A passagem da guarda de ROM foi reproduzida em testes documentados anteriores.
   - O arquivo `crates/console/tests/guarda_sintese.rs` já estava presente na árvore (adicionado originalmente em `e8d916d`). Contudo, a execução completa da guarda de síntese no commit `4892d3b` não foi reproduzida durante esta rodada de diagnóstico, constando como histórico não verificado diretamente nesta bancada.

2. **Commit 4f04760 e 8c88653 (Ajustes de áudio em crates/audio-saida):**
   - Introduziu reamostragem sinc e filtros na saída de áudio.
   - Nos testes reproduzidos, essa alteração modificou os valores de áudio reamostrado (`guarda_rom` áudio e `guarda_sintese` taxas).
   - Não foram observadas alterações de imagem ou RAM atribuíveis a esses dois commits em relação a `4892d3b`.

3. **Commit eed39a2 (Pai direto de b357d53):**
   - Em `boot-demos`, imagem (`0x31ff_a080_6c6b_f089`) e RAM (`0x53dc_aed7_42e5_4cba`) permaneceram idênticas aos valores de `4892d3b`.
   - Em `partida-ghz1`, imagem (`0x3b7f_c415_150a_6e91`) e RAM (`0x5068_4ee5_3074_a4d8`) permaneceram idênticas aos valores de `4892d3b`.
   - Em `lz-agua`, imagem (`0x7fe1_8c6c_4143_34d9`) e RAM (`0x41b8_ca12_0d65_ba8e`) permaneceram idênticas aos valores de `4892d3b`.
   - O áudio divergia dos valores de `4892d3b` em virtude das mudanças prévias de `audio-saida`.

4. **Commit b357d53 (Ganho de áudio, stepping e alterações no laço):**
   - Introduziu divergência simultânea de imagem, RAM e áudio nas guardas de ROM e síntese.
   - Em `boot-demos`, a imagem passou para `0x1828_160d_ec73_ca2a`, a RAM para `0xee15_dae0_2ccd_d58e`, e o áudio para `0x1ed5_bd00_87c7_eec2`.

## 3. Análise Quadro a Quadro: Medições em Logs vs. Hipóteses

### 3.1 Marcos e Intervalos Efetivamente Medidos

1. **Faixa amostrada e faixa contínua de imagem em boot-demos:**
   - Nos logs `antes.log` e `depois.log`, a imagem foi registrada em marcos amostrados a cada 500 quadros (quadros 0, 500, 1000, 1140, 1141, 1150, 1200, 1500, 2000, 2500, 3000, 3500, 4000 e 4500). Nesses marcos específicos, o hash do quadro (`img_frame`) e o acumulador (`img_acum`) foram idênticos entre `eed39a2` e a base atual. No marco 5000, `img_acum` já divergiu.
   - Os arquivos de diagnóstico `img_antes.txt` e `img_depois.txt` registraram imagens quadro a quadro exclusivamente na faixa de 4500 a 5000.
   - Nessa faixa contínua (4500 a 5000), os quadros 4500 a 4548 foram idênticos. O quadro 4549 foi a primeira divergência medida na sequência registrada, apresentando 27 pixels discrepantes em x entre 121 e 126, y entre 116 e 132.
   - Não há registro quadro a quadro exaustivo para as imagens de 0 a 4499 nos logs produzidos, apenas os marcos amostrados e o acumulador coincidente em 4500.

2. **Divergência de RAM na transição para a voz da Sega (Quadros 165 a 301):**
   - Os logs `ram_antes.txt` e `ram_depois.txt` registraram os quadros 165 a 300. No quadro 166, o hash foi idêntico (`0x7995891a3e14c2f0`). A partir do quadro 167, os hashes diferem.
   - No teste de `lz-agua` (`lz_antes.txt` e `lz_depois.txt`, que registrou continuamente os quadros 0 a 1999), a RAM foi idêntica nos quadros 0 a 166, divergiu nos quadros 167 a 301, voltou a coincidir nos quadros 302 a 777, e divergiu novamente a partir do quadro 778.
   - Código correlacionado: em `crates/core/src/abertura/mod.rs`, o commit `b357d53` incluiu uma chamada a `self.tratar_vblank()` na transição para o estado `Sega::Voz`.

3. **Divergência de RAM no carregamento da fase (LevelDelay, quadros 1000 a 1060):**
   - Os logs `ram_antes_1000_1060.txt` e `ram_depois_1000_1060.txt` registraram os quadros 1000 a 1060.
   - Antes de `b357d53`, a RAM permaneceu estática com o hash `0xbdd4a8f43e45080c` nos quadros 1019 a 1043 (25 quadros sem alteração do estado da RAM).
   - Após `b357d53`, o hash da RAM varia a cada quadro nesse intervalo, avançando `V_VBLANK_COUNT`.
   - Código correlacionado: em `crates/console/src/lib.rs`, foi adicionado o envio de `EventoQuadro::Interrupcao { nivel: 6, pc: 0 }` durante a espera de `LevelDelay`.

4. **Estado da RAM no quadro 4549:**
   - Na comparação entre os arquivos binários de dump de RAM do quadro 4549 (`ram_4549_antes.bin` e `ram_4549_depois.bin`), 42 bytes diferem nos 64 KB de RAM.
   - Esses bytes situam-se em tabelas de objetos dinâmicos. As posições principais de câmera e personagem mantêm os mesmos valores nos dois dumps.

### 3.2 Hipóteses de Causa e Mecanismo (Não Comprovadas em Isolamento)

1. **Hipótese sobre a divergência visual em Spring Yard (quadro 4549):**
   - O código do disassembly de Sonic 1 indica que a alternância da física em objetos de anéis perdidos (`RingLoss`) consulta o bit menos significativo de `v_vblank_byte`.
   - Uma hipótese plausível é que a injeção dos 25 eventos em `LevelDelay` tenha alterado a paridade desse contador, provocando a defasagem de 1 quadro na colisão dos anéis na demo.
   - Essa correlação é uma hipótese explicativa. Ela não foi provada isoladamente por um teste controlado de compensação de paridade.

2. **Hipótese sobre a temporização de interrupções:**
   - A injeção de interrupções durante `LevelDelay` e a chamada em `Sega::Voz` foram inseridas para manter o driver de som alimentado.
   - Não foi verificado se o número de 25 interrupções e o instante de disparo reproduzem com exatidão os ciclos do hardware da Mega Drive.

## 4. Confronto com o Comparador Diferencial

A execução do comparador `diferencial-abertura` contra o emulador de referência jgenesis com a ROM REV01 apresentou os seguintes resultados:

1. **Concordâncias Registradas:**
   - Imagens da abertura idênticas nos 1170 quadros avaliados.
   - Paletas (CRAM) e rolagem vertical (VSRAM) idênticas nos 1170 quadros.
   - Sem divergências de RAM do 68000 e do Z80 fora de trechos atômicos.
   - 54.000 escritas de DAC no Z80 coincidentes com a referência.

2. **Divergências Registradas (Veredito DIVERGE):**
   - Hash de VRAM divergente no quadro 354, após `DACDriverLoad`.
   - Contagens de escritas divergentes no encerramento da abertura (`Level_StartGame`, quadro 1166):
     - Vídeo: 96.554 esperadas contra 96.964 obtidas.
     - PSG: 531 esperadas contra 546 obtidas.
     - YM2612 pelo 68000: 2.944 esperadas contra 3.004 obtidas.
     - YM2612 pelo Z80: 280.810 esperadas contra 281.706 obtidas.
     - Barramento Z80 (sinais BUSREQ e RESET): 3.609 esperadas contra 3.625 obtidas.
   - Alerta de desalinhamento na fila de acessos de barramento Z80 durante trocas de `BUSREQ`.

## 5. Conclusões e Encaminhamento

1. O commit `2c69a96` apenas atualizou os valores esperados das guardas para os valores produzidos após `b357d53`. Ele não comprova a fidelidade do comportamento nem sana as divergências do comparador de referência.
2. O commit `2c69a96` não deve ser integrado ao PR #10, e as guardas devem permanecer com os valores vigentes.
3. O cartão G0 permanece em aberto até que a fidelidade das alterações seja demonstrada ou calibrada contra a referência.
4. Alterações no núcleo, console ou vídeo permanecem bloqueadas enquanto G0 estiver aberto.
5. As tarefas seguintes no PR #10 devem focar em cartões independentes de documentação ou infraestrutura de suporte.
