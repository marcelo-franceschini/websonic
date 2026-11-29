//! Executa as duas guardas com a ROM fornecida pelo jogador.
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

const ROM_REV01: &str = "Sonic The Hedgehog (W) (REV01) [!].gen";

fn caminho_rom(
    explicita: Option<OsString>,
    pasta_externa: Option<OsString>,
) -> Result<PathBuf, String> {
    let caminho = if let Some(caminho) = explicita {
        PathBuf::from(caminho)
    } else {
        let pasta = pasta_externa.ok_or("defina SONIC1_ROM ou SONIC1_EXT_DIR")?;
        PathBuf::from(pasta).join("rom").join(ROM_REV01)
    };
    if !caminho.is_file() {
        return Err(format!("ROM não encontrada: {}", caminho.display()));
    }
    std::fs::canonicalize(&caminho)
        .map_err(|e| format!("não foi possível resolver {}: {e}", caminho.display()))
}

pub fn executar() -> Result<(), String> {
    let rom = caminho_rom(
        std::env::var_os("SONIC1_ROM"),
        std::env::var_os("SONIC1_EXT_DIR"),
    )?;
    let mut falhas = Vec::new();
    // Executar separadamente garante que a falha de uma guarda não esconda a outra.
    for teste in ["guarda_rom", "guarda_sintese"] {
        let status = Command::new("cargo")
            .current_dir(super::raiz())
            .env("SONIC1_ROM", &rom)
            .args([
                "test",
                "--release",
                "-p",
                "sonic1-console",
                "--test",
                teste,
                "--",
                "--ignored",
            ])
            .status()
            .map_err(|e| format!("não foi possível executar {teste}: {e}"))?;
        if !status.success() {
            falhas.push(teste);
        }
    }
    if falhas.is_empty() {
        Ok(())
    } else {
        Err(format!("guardas com falha: {}", falhas.join(", ")))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn exige_rom_existente() {
        assert!(caminho_rom(None, None).is_err());
        let diretorio = std::env::temp_dir();
        assert!(caminho_rom(Some(diretorio.into_os_string()), None).is_err());
    }

    #[test]
    fn aceita_caminho_explicito_existente() {
        let atual = std::env::current_exe().unwrap();
        assert_eq!(
            caminho_rom(Some(atual.clone().into_os_string()), None).unwrap(),
            atual
        );
    }

    #[test]
    fn caminho_relativo_e_resolvido_antes_de_trocar_diretorio() {
        let relativo = PathBuf::from("Cargo.toml");
        let esperado = std::fs::canonicalize(&relativo).unwrap();
        assert_eq!(
            caminho_rom(Some(relativo.into_os_string()), None).unwrap(),
            esperado
        );
    }
}
