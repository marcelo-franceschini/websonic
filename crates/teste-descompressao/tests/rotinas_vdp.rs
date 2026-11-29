//! Testes de equivalência entre NemDec (porta de dados da VDP) e NemDecToRAM.
//!
//! Verifica que a descompressão Nemesis enviada para a porta de dados da VDP
//! produz a mesma sequência de palavras, os mesmos bytes e a mesma tabela em
//! v_ngfx_buffer que a rotina NemDecToRAM, cobrindo de 1 a 300 tiles com e sem XOR.
//! Também valida a exigência de agrupamento em longas big-endian na VDP.

use sonic1_core::memoria::{Memoria, PortaVdp, Saida, Tamanho};
use sonic1_core::rotinas::{nem_dec, nem_dec_to_ram};
use sonic1_teste_descompressao::{Gerador, nemesis as cn};

const DESTINO_RAM: u32 = 0xFF_0000;
const V_NGFX_BUFFER: u32 = 0xFF_AA00;

fn gerar_tiles(g: &mut Gerador, n_tiles: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(n_tiles * 32);
    for _ in 0..n_tiles {
        let modo = g.ate(5);
        for _ in 0..8 {
            match modo {
                0 => {
                    let b = (g.ate(16) as u8) * 0x11;
                    v.extend(std::iter::repeat_n(b, 4));
                }
                1 => {
                    let b0 = ((g.ate(16) as u8) << 4) | (g.ate(16) as u8);
                    let b1 = ((g.ate(16) as u8) << 4) | (g.ate(16) as u8);
                    let b2 = ((g.ate(16) as u8) << 4) | (g.ate(16) as u8);
                    let b3 = ((g.ate(16) as u8) << 4) | (g.ate(16) as u8);
                    v.extend_from_slice(&[b0, b1, b2, b3]);
                }
                2 => {
                    let w = (g.ate(16) as u8) * 0x10;
                    v.extend_from_slice(&[
                        w,
                        w.wrapping_add(1),
                        w.wrapping_add(2),
                        w.wrapping_add(3),
                    ]);
                }
                3 => v.extend_from_slice(&[0, 0, 0, 0]),
                _ => v.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]),
            }
        }
    }
    v
}

fn conferir_equivalencia(tiles: &[u8], xor: bool) {
    let comprimido = cn::comprimir(tiles, xor);

    // 1. Executa nem_dec (transmissao de longas para a porta de dados da VDP)
    let mut mem_vdp = Memoria::nova(comprimido.clone());
    nem_dec(&mut mem_vdp, 0).expect("nem_dec deve ter sucesso com fluxo valido");

    // 2. Executa nem_dec_to_ram (gravacao sequencial na RAM)
    let mut mem_ram = Memoria::nova(comprimido);
    let fim = nem_dec_to_ram(&mut mem_ram, 0, DESTINO_RAM)
        .expect("nem_dec_to_ram deve ter sucesso com fluxo valido");

    assert_eq!(
        fim.wrapping_sub(DESTINO_RAM) as usize,
        tiles.len(),
        "extensao dos dados escritos na RAM deve corresponder ao numero de tiles"
    );

    // 3. Coleta e confere saidas emitidas para a porta de dados da VDP
    let saidas_vdp = mem_vdp.saidas();
    let mut palavras_vdp = Vec::with_capacity(saidas_vdp.len());
    for s in saidas_vdp {
        match s {
            Saida::Vdp {
                porta: PortaVdp::Dados,
                valor,
                tamanho: Tamanho::Word,
            } => palavras_vdp.push(*valor),
            outro => panic!("saida inesperada na VDP durante nem_dec: {outro:?}"),
        }
    }

    assert_eq!(
        palavras_vdp.len() * 2,
        tiles.len(),
        "quantidade de bytes na VDP deve coincidir com o total de bytes dos tiles"
    );

    // 4. Compara palavra a palavra da VDP com os valores armazenados na RAM
    for (i, &palavra) in palavras_vdp.iter().enumerate() {
        let end = DESTINO_RAM.wrapping_add((i * 2) as u32);
        let palavra_ram = mem_ram
            .ler(end, Tamanho::Word)
            .expect("leitura de palavra na RAM valida") as u16;
        assert_eq!(
            palavra, palavra_ram,
            "palavra de VDP no indice {i} diverge da palavra na RAM"
        );
    }

    // 5. Reconstroi bytes da VDP e confere contra os tiles originais
    let mut bytes_vdp = Vec::with_capacity(palavras_vdp.len() * 2);
    for p in &palavras_vdp {
        bytes_vdp.extend_from_slice(&p.to_be_bytes());
    }
    assert_eq!(
        bytes_vdp, tiles,
        "bytes emitidos para a VDP devem reproduzir os tiles originais"
    );

    // 6. Confere integridade e paridade da tabela de codigos em v_ngfx_buffer (512 bytes)
    for offset in 0..512u32 {
        let end = V_NGFX_BUFFER.wrapping_add(offset);
        let b_vdp = mem_vdp
            .ler(end, Tamanho::Byte)
            .expect("leitura de byte da tabela VDP");
        let b_ram = mem_ram
            .ler(end, Tamanho::Byte)
            .expect("leitura de byte da tabela RAM");
        assert_eq!(
            b_vdp, b_ram,
            "tabela em v_ngfx_buffer diverge no deslocamento {offset}"
        );
    }
}

#[test]
fn nem_dec_equivale_a_nem_dec_to_ram_amostras_expressivas() {
    let mut g = Gerador::novo(42);
    let contagens = [1, 2, 3, 4, 7, 16, 31, 32, 64, 100, 150, 200, 256, 300];
    for n in contagens {
        for xor in [false, true] {
            let tiles = gerar_tiles(&mut g, n);
            conferir_equivalencia(&tiles, xor);
        }
    }
}

#[test]
fn nem_dec_varredura_continua_de_1_a_300_tiles() {
    let mut g = Gerador::novo(101);
    for n in 1..=300 {
        let xor = (n % 2) == 0;
        let tiles = gerar_tiles(&mut g, n);
        conferir_equivalencia(&tiles, xor);
    }
}

#[test]
fn nem_dec_exige_agrupamento_big_endian_em_longas() {
    let mut g = Gerador::novo(777);
    // Gera tiles garantindo que linhas tenham palavras distintas
    let mut tiles = Vec::with_capacity(64);
    for _ in 0..2 {
        for _ in 0..8 {
            let b0 = ((g.ate(16) as u8) << 4) | (g.ate(16) as u8);
            let b1 = ((g.ate(16) as u8) << 4) | (g.ate(16) as u8);
            let b2 = b0 ^ 0x5A;
            let b3 = b1 ^ 0xA5;
            tiles.extend_from_slice(&[b0, b1, b2, b3]);
        }
    }

    let comprimido = cn::comprimir(&tiles, false);

    let mut mem_vdp = Memoria::nova(comprimido);
    nem_dec(&mut mem_vdp, 0).expect("nem_dec deve ter sucesso");

    let saidas_vdp = mem_vdp.saidas();
    let palavras: Vec<u16> = saidas_vdp
        .iter()
        .filter_map(|s| match s {
            Saida::Vdp {
                porta: PortaVdp::Dados,
                valor,
                tamanho: Tamanho::Word,
            } => Some(*valor),
            _ => None,
        })
        .collect();

    assert_eq!(palavras.len(), 32);

    // Se as palavras dentro de cada longa fossem trocadas (ordem incorreta dentro do chunk de 4 bytes)
    let mut palavras_trocadas = palavras.clone();
    let (chunks, _) = palavras_trocadas.as_chunks_mut::<2>();
    for chunk in chunks {
        chunk.swap(0, 1);
    }
    assert_ne!(
        palavras, palavras_trocadas,
        "a ordem big-endian de palavras dentro das longas e obrigatoria"
    );
}
