# Descompressores (Etapa 3)

Registro dos três formatos, de onde veio cada afirmação e o que está provado. Nada aqui tem dado da ROM. A rodada histórica contra o jogo e seus limites estão registrados abaixo. A prova independente continua dependente da auditoria e dos testes ocultos.

## Formatos e usos

| Formato | Para que o Sonic 1 usa | Rotina do disassembly | Fonte da afirmação |
| --- | --- | --- | --- |
| Nemesis | Arte (tiles de 32 bytes). `NemDec` grava na VDP, `NemDecToRAM` na RAM | `NemDec`, `NemDecToRAM`, `NemDecMain`, `NemDec_BuildCodeTable` | Cabeçalhos e comentários dos `.asm` de texto (`_inc/Decompression/`); s3unlocked (arte) |
| Enigma | Mapas de plano, **blocos de 16x16 de cada zona**, layouts da special stage (`SS_1` a `SS_6`), telas (título, Sega, nomes japoneses) | `EniDec` | Comentários dos pontos de chamada (`LevelLayoutLoad`, special stage, `sonic.asm`) |
| Kosinski | **Blocos de 256x256**, flores do final, o **programa do Z80** (`DACDriver`, descomprimido na RAM do Z80) | `KosDec` | Comentários dos pontos de chamada (`LevelLayoutLoad`, `DACDriverLoad`) |

Respostas às perguntas do plano: Q2 (16x16 é Enigma e 256x256 é Kosinski; special stage é Enigma) saiu dos comentários dos pontos de chamada. Q3 (registradores): `KosDec` recebe a0 origem e a1 destino; `EniDec` recebe d0 tile inicial somado a cada palavra, a0 e a1; `NemDec` só a0; `NemDecToRAM` tem a0 como origem e o metadado `crates/teste-nucleo/rotinas/NemDecToRAM.txt` declara a1 como destino. O runner inicializa a1 e a4 com o mesmo destino, e o teste sintético usa uma rotina falsa que escreve por a4. Essas evidências não distinguem qual registrador a rotina real usa como destino. `EniDec` restaura o registrador de destino ao sair (movem), então o tamanho da saída não vem desse registrador.

## Especificação dos formatos (Q1)

As páginas do Sonic Retro e do Sega Retro bloquearam o acesso automático. A descrição usada vem do código-fonte público do `mdcomp` (flamewing, `src/lib/nemesis.cc`, `kosinski.cc`, `enigma.cc`, lido em 06/11/2026 por um resumo da ferramenta de busca, não linha a linha). Foi usada só como descrição do formato. Nada foi copiado.

- **Kosinski:** descrição de 16 bits little-endian, bit menos significativo primeiro, recarga antecipada (a próxima palavra vem antes dos bytes de dados do código que gastou o 16º bit). Bit 1 literal. Bits 0,1: cópia com distância de 13 bits em 2 bytes e contagem de 3 bits (3 a 9) ou, com contagem 0, um terceiro byte (0 fim, 1 sem saída, n dá n+1). Bits 0,0 e 2 bits: cópia curta de 2 a 5 com 1 byte de distância (1 a 256). Terminador `00 F0 00`.
- **Enigma:** cabeçalho de 6 bytes (bits por valor, máscara de 5 flags, palavra incremental, palavra comum). Fluxo de bits: `00`+4 bits incremental, `01`+4 bits comum, `1`+modo de 2 bits+contagem de 4 bits (modos 0 a 2 repetem em linha, modo 3 lista; modo 3 com contagem 15 termina). Saída em palavras big-endian.
- **Nemesis:** cabeçalho de 2 bytes (bit 15 XOR, 15 bits de tiles). Tabela de códigos até `0xFF`. Prefixo `111111` reservado para corrida em linha (3 bits de contagem menos 1 e 4 bits de nibble). XOR aplicado por linha de 4 bytes.

O que **não** está confirmado em fonte primária: o valor 1 do terceiro byte no Kosinski (só a página resumida do `mdcomp` o cita); a soma do tile inicial também aos valores em linha do Enigma (suposição minha, coerente com o comentário do cabeçalho de `EniDec` "added to each 8x8"); e se corridas do Nemesis podem passar da fronteira de tile (o código aceita, o fim exato é checado). A comparação com o oráculo só pode esclarecer os casos que ocorrerem na entrada testada.

## Código

- `crates/core/src/descompressao/` (`kosinski.rs`, `enigma.rs`, `nemesis.rs`). Lints do núcleo valem, sem `#[allow]`. Nemesis é uma estrutura retomável (`executar_ate(n_tiles)`), decisão D3, porque o progresso da arte fica na memória comparada no original. Os passos exatos por quadro ficam para a Etapa 5.
- `crates/teste-descompressao/`: compressores de teste e testes sintéticos. Crate separado porque os lints do núcleo (aritmética sem estouro explícito) tornariam os compressores ilegíveis.
- `xtask/src/descompressao.rs`: `cargo xtask descompressao-relatorio`.
- `descompressao/manifesto.txt`: 174 blocos (151 Nemesis, 17 Enigma, 6 Kosinski). Só nomes de rótulo e formato, tirados dos nomes dos arquivos incluídos pelos `.asm` de texto. Rótulos de ramos REV00 saem como `AUSENTE`.
- `docs/pedidos/descomprimir-oraculo.patch`: subcomando `oraculo descomprimir` (oracle/ é congelado).

## Evidência (06/11/2026, IA, dados sintéticos)

- `cargo test -p sonic1-teste-descompressao`: 11 passam. Ida e volta dos três formatos (com e sem XOR no Nemesis, três tiles iniciais no Enigma), fronteiras de 16 bits da descrição Kosinski, distância 1 e 8192, cópia longa, vetor manual com contagem 1, erros, Nemesis retomável igual ao inteiro, 3000 entradas aleatórias, todos os prefixos e todo bit invertido de quatro fluxos válidos: nunca pânico, saída dentro do limite, consumo dentro da entrada, determinismo.
- `cargo clippy --workspace --all-targets -- -D warnings`: sem aviso. `cargo test --workspace`: sem falha.
- `cargo test -p xtask`: 21 passam (relatório com ROM sintética: `IGUAL`, `DIFERE`, `ERRO`, `AUSENTE`, bloco que passa do próximo rótulo, manifesto ruim; mapa de rótulos na base 16 e trava de sanidade).
- Oráculo com o patch aplicado numa cópia: 14 testes passam (13 antigos e `descomprimir_chama_a_rotina_certa_e_mede_o_tamanho`, com rotinas falsas de 68000 que demonstram a configuração de registradores pelo runner e a medida de tamanho por duplo preenchimento para rotinas sintéticas).
- **Não rodado:** `wasm32-wasip1` (o host não tem o alvo, como na Etapa 1) e tudo com a ROM real.

## Revisão R3.03 (28/11/2026)

- `cargo test -p sonic1-teste-descompressao` passou em 28/11/2026: 11 testes de formatos, sem falhas. Há outros dois testes em `crates/teste-descompressao/tests/cobertura.rs`, habilitados pela feature `cobertura` e não executados nesse comando. A contagem de 13 exige essa feature.
- A prova da abertura relatada em `docs/conhecimento/abertura.md`, seções de título e critério da Etapa 7, inclui chamadas `NemDec` e registra igualdade da ordem e conteúdo das escritas de vídeo até `Level_StartGame`, no quadro 1166. É evidência indireta para as chamadas exercitadas, não uma prova isolada de todos os blocos ou modos da rotina. A comparação de imagem e memórias de vídeo abrange 1166 quadros completos.
- R3.01 e R3.02 seguem pendentes na conciliação. O manifesto desta base não inclui `Blk256_MZ`, `Blk256_SBZ`, `Nem_GhzUnkBlock` e `Nem_LzSpikeBall`, apontados no plano de revisão. A rodada histórica não cobre esses quatro itens. A correção de referência congelada e uma nova prova são necessárias antes de afirmar sua igualdade.

## Como o oráculo mede o "carregado"

`oraculo descomprimir` parte do estado de ligar, põe a origem (rótulo do bloco) e o destino (`$FF0000`) nos registradores, chama a rotina do jogo isolada, e lê a RAM. O tamanho da saída vem de duas execuções com a área preenchida de `00` e de `FF`: o que a rotina escreveu é o prefixo em que as duas terminam iguais. Imprime rótulo, formato, tile, endereço, tamanho e SHA-1. Limite: o jogo usa `NemDec` (porta da VDP) e o oráculo chama `NemDecToRAM`; a decodificação é a mesma, só a rotina de escrita da linha muda. Conferir a rotina de escrita da VDP fica no backlog.

## Limites

Os compressores de teste e os descompressores foram escritos pela mesma sessão. Um mal-entendido do formato pode estar nos dois. O relatório contra o oráculo (ROM real, pelo Marcelo) sustenta a fidelidade apenas nos casos executados e nas propriedades comparadas.

## Prova com a ROM real (06/11/2026, Marcelo): 185 de 185 IGUAL (primeira rodada 184)

Comandos: `sh oracle/scripts/monta-disasm.sh montar s1built.bin sonic.lst 16` (ROM montada `IDENTICA`, `simbolos=12437 rotinas=5512 variaveis=947`, `v_plc_ptrnemcode` em `fffff6e0`) e `sh descompressao/prova.sh <ROM REV01>`. Relatório com `sha1_do_relatorio` `4d43a48c4e2e68a5a107168080f5f61795d400f5`.

- 191 itens: **184 IGUAL**, 6 AUSENTE (rótulos de ramos REV00: `Nem_Goggle`, `Nem_LzSonic`, `Nem_Smoke`, `Nem_SyzSparkle`, `Nem_UnkFire`, `Nem_Warp`), 1 falha.
- IGUAL em todos os formatos: Nemesis (rotina `NemDecToRAM`), Enigma (tiles iniciais `0000` e `2345`, incluindo os blocos de 16x16 de cinco zonas e os layouts da special stage) e Kosinski (blocos de 256x256, flores do final e o programa do Z80). Tamanho e SHA-1 da saída iguais aos do oráculo em cada um. A igualdade de tamanho e SHA-1 sustenta os resultados dos casos executados. Ela não prova o terceiro byte 1 do Kosinski, que não apareceu, nem confirma isoladamente quais modos do Enigma ou corridas do Nemesis ocorreram.
- A única falha, `Nem_Burrobot`, tem hash e tamanho iguais ao do oráculo. Quem acusou foi a checagem secundária "não ler além do próximo rótulo": o mapa tem `PSG_Sample_Rate` (valor `369e9`) caindo no meio dos dados desse bloco. Era defeito da checagem, não do descompressor. Corrigido: o limite agora é o próximo bloco do manifesto. Rodado de novo pelo Marcelo em 06/11/2026: `iguais=185 falhas=0 ausentes=6 total=191`, `sha1_do_relatorio` `98bdc85bb15c683eb46c8acf2319bf38e1e755ab`.
- O mapa de rótulos agora lê certo: a tabela do assembler traz a RAM com extensão de sinal em 64 bits (`FFFFFFFFFFFFF6E0`); o parser antigo rejeitava. `GameProgram` vale `300` (hexadecimal). Corrigido em `xtask/src/rotulos.rs` (commit a571f14). A trava de sanidade (mínimo 50 variáveis) pegou o erro na primeira tentativa com a base 16.
- Aviso do script: `refs/rotulos.txt` tem 444475 bytes, acima do limite do hook (262144). Precisa de exceção em `refs/excecoes-extensoes.txt` (item do Marcelo).
- `consumidos` é só informativo (o oráculo não o mede).
