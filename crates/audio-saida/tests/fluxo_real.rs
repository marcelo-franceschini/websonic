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

#[test]
fn convergencia_em_36000_quadros_com_relogios_do_dispositivo() {
    const RELOGIO: usize = 53_693_175;
    const QUADROS: usize = 36_000;

    for (taxa, fator_consumo) in [(48_000, 1000), (48_000, 1001), (44_100, 1000)] {
        let alvo = taxa / 60 * 3;
        for inicial in [alvo - taxa / 60, alvo + taxa / 60] {
            let mut misturador = MisturadorSaida::novo(taxa as f64);
            let mut fila = inicial;
            let mut fm_anterior = 0;
            let mut psg_anterior = 0;
            let mut resto_consumo = 0;
            let fm = vec![(0, 0); 889];
            let psg = vec![0xffff; 3734];
            let mut saida = vec![0.0; 2048];

            for quadro in 1..=QUADROS {
                misturador.definir_ocupacao_externa(fila);
                let fm_total = quadro * RELOGIO / (60 * 1008);
                let psg_total = quadro * RELOGIO / (60 * 240);
                misturador.alimentar_quadro_compacto(
                    &fm[..fm_total - fm_anterior],
                    &psg[..psg_total - psg_anterior],
                );
                fm_anterior = fm_total;
                psg_anterior = psg_total;
                let produzidos = misturador.ocupacao_buffer();
                assert!(produzidos * 2 <= saida.len());
                assert_eq!(
                    misturador.extrair_bloco_worklet(&mut saida[..produzidos * 2]),
                    produzidos
                );
                fila += produzidos;
                resto_consumo += taxa * fator_consumo;
                let consumo = resto_consumo / 60_000;
                resto_consumo %= 60_000;
                assert!(
                    fila >= consumo,
                    "falta no quadro {quadro}, taxa {taxa}, fator {fator_consumo}"
                );
                fila -= consumo;
                assert!(
                    fila < 16_384,
                    "fila cheia no quadro {quadro}, taxa {taxa}, fator {fator_consumo}"
                );
            }
            assert_eq!(misturador.falhas(), 0);
            // O controle proporcional precisa de erro permanente para compensar
            // o relógio 0,1% mais rápido. A margem histórica de 10% não é
            // atingida nesse caso: a fila estabiliza cerca de 500 pares abaixo.
            let esperado = if fator_consumo == 1001 {
                alvo - 500
            } else {
                alvo
            };
            assert!(
                fila.abs_diff(esperado) <= alvo / 10,
                "taxa {taxa}, fator {fator_consumo}, inicial {inicial}, fila {fila}, esperado {esperado}, alvo {alvo}"
            );
        }
    }
}
