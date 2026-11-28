use sonic1_audio::{MCLK_POR_QUADRO_NTSC, Sintetizador};
use sonic1_audio_saida::MisturadorSaida;

#[test]
fn fila_do_dispositivo_permanece_estavel_no_ritmo_ntsc() {
    for taxa in [44_100.0, 48_000.0] {
        let mut sintetizador = Sintetizador::novo();
        let mut misturador = MisturadorSaida::novo(taxa);
        let mut fm = Vec::new();
        let mut psg = Vec::new();
        let mut fila = 0usize;
        let mut iniciada = false;
        let mut consumo_fracionario = 0.0;
        let por_quadro = taxa * MCLK_POR_QUADRO_NTSC as f64 / 53_693_175.0;
        let alvo = (por_quadro * 3.0).ceil() as usize;
        for quadro in 1..=600 {
            if quadro % 5 == 1 {
                misturador.definir_ocupacao_externa(fila);
            }
            fm.clear();
            psg.clear();
            sintetizador.avancar_ate(quadro * MCLK_POR_QUADRO_NTSC, &mut fm, &mut psg);
            misturador.alimentar_quadro(&fm, &psg);
            let produzidos = misturador.ocupacao_buffer();
            let mut saida = vec![0.0; produzidos * 2];
            misturador.extrair_bloco_worklet(&mut saida);
            fila += produzidos;
            iniciada |= fila >= alvo;
            if iniciada {
                consumo_fracionario += por_quadro;
                let consumo = consumo_fracionario.floor() as usize;
                consumo_fracionario -= consumo as f64;
                assert!(fila >= consumo, "falta no quadro {quadro}, taxa {taxa}");
                fila -= consumo;
            }
            assert!(fila < 16_384, "fila cheia no quadro {quadro}, taxa {taxa}");
        }
        assert!(iniciada);
    }
}

#[test]
fn controle_conduz_fila_acima_e_abaixo_do_alvo() {
    const TAXA: usize = 48_000;
    const ALVO: usize = TAXA / 60 * 3;
    const CONSUMO: usize = TAXA / 60;
    const RELOGIO: usize = 53_693_175;

    for inicial in [ALVO - CONSUMO, ALVO + CONSUMO] {
        let mut misturador = MisturadorSaida::novo(TAXA as f64);
        let mut fila = inicial;
        let mut fm_anterior = 0;
        let mut psg_anterior = 0;
        let mut fila_apos_100 = 0;

        for quadro in 1..=900 {
            misturador.definir_ocupacao_externa(fila);
            let fm_total = quadro * RELOGIO / (60 * 1008);
            let psg_total = quadro * RELOGIO / (60 * 240);
            let fm = vec![(0, 0); fm_total - fm_anterior];
            let psg = vec![0xffff; psg_total - psg_anterior];
            fm_anterior = fm_total;
            psg_anterior = psg_total;
            misturador.alimentar_quadro_compacto(&fm, &psg);
            let produzidos = misturador.ocupacao_buffer();
            let mut saida = vec![0.0; produzidos * 2];
            misturador.extrair_bloco_worklet(&mut saida);
            fila += produzidos;
            assert!(fila >= CONSUMO, "falta de áudio no quadro {quadro}");
            fila -= CONSUMO;
            if quadro == 100 {
                fila_apos_100 = fila;
            }
        }

        if inicial < ALVO {
            assert!(fila_apos_100 > inicial, "fila baixa não aumentou");
        } else {
            assert!(fila_apos_100 < inicial, "fila alta não diminuiu");
        }
        assert!(
            fila.abs_diff(ALVO) < CONSUMO / 2,
            "fila inicial {inicial}, fila final {fila}, alvo {ALVO}"
        );
    }
}
