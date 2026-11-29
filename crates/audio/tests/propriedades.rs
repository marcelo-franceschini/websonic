//! Testes de propriedades do sintetizador de áudio (FM e PSG).
//!
//! Verifica limites numéricos, ausência de pânico sob entradas aleatórias,
//! determinismo estrito e restauração de estado por reset.

use sonic1_audio::fm::Fm;
use sonic1_audio::psg::Psg;
use sonic1_audio::{Chip, EscritaSom, Sintetizador};

/// Gerador pseudoaleatório determinístico linear congruente simples.
struct Rng(u64);

impl Rng {
    fn novo(semente: u64) -> Self {
        Self(semente)
    }

    fn proximo(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }

    fn ate(&mut self, limite: u64) -> u64 {
        if limite == 0 {
            0
        } else {
            self.proximo().checked_rem(limite).unwrap_or(0)
        }
    }

    fn u8(&mut self) -> u8 {
        self.proximo().to_le_bytes()[0]
    }

    fn u32(&mut self) -> u32 {
        let b = self.proximo().to_le_bytes();
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
}

#[test]
fn propriedades_fm_escritas_aleatorias_e_limites_9_bits() {
    let mut rng = Rng::novo(0x1234_5678_9ABC);
    let mut fm = Fm::novo();

    // 200.000 ciclos internos com escritas aleatórias distribuídas em todas as portas
    for ciclo in 0..200_000u32 {
        if rng.ate(5) == 0 {
            let porta = rng.u32() & 3;
            let valor = rng.u8();
            fm.escreve(porta, valor);
        }

        let (esq, dir) = fm.ciclo();

        // A saída misturada é a soma de até 6 canais com ganho unitário
        // Cada canal é limitado a 9 bits com sinal [-256, 255]
        assert!(
            (-1536..=1536).contains(&esq),
            "Ciclo {ciclo}: saída esquerda fora do limite: {esq}"
        );
        assert!(
            (-1536..=1536).contains(&dir),
            "Ciclo {ciclo}: saída direita fora do limite: {dir}"
        );

        let canais = fm.diag_saida_canal();
        for (i, &ch) in canais.iter().enumerate() {
            assert!(
                (-256..=255).contains(&ch),
                "Ciclo {ciclo}, canal {i}: saída individual fora de 9 bits: {ch}"
            );
        }
    }
}

#[test]
fn propriedades_psg_escritas_aleatorias_e_limites_volume() {
    let mut rng = Rng::novo(0x5EED_CAFE_BABE);
    let mut psg = Psg::novo();

    // 500.000 ciclos de PSG com escritas aleatórias
    for ciclo in 0..500_000u32 {
        if rng.ate(7) == 0 {
            let dado = rng.u8();
            psg.escreve(dado);
        }

        psg.ciclo();

        let saida = psg.saida();
        for (i, &vol) in saida.iter().enumerate() {
            assert!(
                vol <= 15,
                "Ciclo {ciclo}, canal {i}: atenuação PSG fora de 0..15: {vol}"
            );
        }

        let empacotada = psg.saida_empacotada();
        for i in 0..4 {
            let nibble = ((empacotada >> (i * 4)) & 0x0F) as u8;
            assert!(
                nibble <= 15,
                "Ciclo {ciclo}, nibble {i}: valor empacotado fora de 0..15: {nibble}"
            );
        }
    }
}

#[test]
fn propriedades_determinismo_fm_e_psg() {
    let mut rng1 = Rng::novo(0xABCD_EF01_2345);
    let mut rng2 = Rng::novo(0xABCD_EF01_2345);

    let mut fm1 = Fm::novo();
    let mut fm2 = Fm::novo();
    let mut psg1 = Psg::novo();
    let mut psg2 = Psg::novo();

    for _ in 0..50_000 {
        if rng1.ate(4) == 0 {
            let porta = rng1.u32() & 3;
            let val = rng1.u8();
            fm1.escreve(porta, val);
        }
        if rng2.ate(4) == 0 {
            let porta = rng2.u32() & 3;
            let val = rng2.u8();
            fm2.escreve(porta, val);
        }

        if rng1.ate(6) == 0 {
            let dado = rng1.u8();
            psg1.escreve(dado);
        }
        if rng2.ate(6) == 0 {
            let dado = rng2.u8();
            psg2.escreve(dado);
        }

        let out_fm1 = fm1.ciclo();
        let out_fm2 = fm2.ciclo();
        assert_eq!(out_fm1, out_fm2, "Divergência de FM detectada");

        psg1.ciclo();
        psg2.ciclo();
        assert_eq!(
            psg1.saida_empacotada(),
            psg2.saida_empacotada(),
            "Divergência de PSG detectada"
        );
    }
}

#[test]
fn propriedades_sintetizador_2_milhoes_de_ciclos_determinismo_e_reset() {
    let mut rng = Rng::novo(0xCAFE_BABE_0042);
    let mut sint1 = Sintetizador::novo();
    let mut sint2 = Sintetizador::novo();

    let mut escritas = Vec::new();
    let mut mclk_atual = 0u64;

    // Gera lote de escritas distribuídas por 2.000.000 de ciclos MCLK
    while mclk_atual < 2_000_000 {
        let delta = rng.ate(500).saturating_add(50);
        mclk_atual = mclk_atual.saturating_add(delta);
        if mclk_atual >= 2_000_000 {
            break;
        }

        let chip = if rng.ate(2) == 0 { Chip::Fm } else { Chip::Psg };
        let porta = rng.u32() & 3;
        let valor = rng.u8();

        escritas.push(EscritaSom {
            mclk: mclk_atual,
            chip,
            porta,
            valor,
        });
    }

    sint1.agendar_lote(&escritas);
    sint2.agendar_lote(&escritas);

    let mut fm_out1 = Vec::new();
    let mut psg_out1 = Vec::new();
    sint1.avancar_ate(2_000_000, &mut fm_out1, &mut psg_out1);

    let mut fm_out2 = Vec::new();
    let mut psg_out2 = Vec::new();
    sint2.avancar_ate(2_000_000, &mut fm_out2, &mut psg_out2);

    assert_eq!(fm_out1, fm_out2, "Sintetizadores independentes divergiram");
    assert_eq!(psg_out1, psg_out2, "Saídas de PSG independentes divergiram");

    // Testa reset e reprodução idêntica
    sint1.reset();
    assert_eq!(sint1.mclk(), 0);
    sint1.agendar_lote(&escritas);

    let mut fm_reset = Vec::new();
    let mut psg_reset = Vec::new();
    sint1.avancar_ate(2_000_000, &mut fm_reset, &mut psg_reset);

    assert_eq!(
        fm_out1, fm_reset,
        "Saída de FM após reset difere da original"
    );
    assert_eq!(
        psg_out1, psg_reset,
        "Saída de PSG após reset difere da original"
    );
}
