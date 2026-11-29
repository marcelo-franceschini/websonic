# Comparação da cópia externa

A cópia interna `sonic1-ext/` e `$SONIC1_EXT_DIR` foram comparadas em 28/11/2026. Nenhum conteúdo de arquivo é reproduzido neste relatório.

- Dos arquivos regulares fora de `ocultos/`, 70.098 pares tiveram SHA-1 igual; 1.147 só existiam na cópia interna; nenhum par diferiu e não houve erro de leitura.
- Os 1.147 arquivos ausentes e seis arquivos de `ocultos/` foram copiados sem sobrescrita para `$SONIC1_EXT_DIR/importado-da-copia-interna/`. Os 1.153 arquivos copiados foram conferidos por SHA-1. Os ocultos foram tratados como arquivos opacos.
- Os quatro links simbólicos foram copiados para a mesma pasta e os destinos conferidos. Foram criados também os 318 diretórios que estavam vazios na cópia interna.
- A cópia interna tinha 16.643 caminhos com hard links, em 8.295 grupos. Uma cópia adicional em `$SONIC1_EXT_DIR/importado-da-copia-interna-hardlinks/` preservou os grupos. Uma conferência comparou os grupos e o SHA-1 de cada conteúdo, sem erros.
- Uma segunda comparação não encontrou alteração em relação ao levantamento inicial. A conferência dos arquivos importados e dos links também passou de novo.

Antes da remoção, conferência adicional na cópia interna `sonic1-ext/` confirmou 71.255 entradas de arquivos e links e todos os diretórios vazios presentes em `$SONIC1_EXT_DIR` e `$SONIC1_EXT_DIR/importado-da-copia-interna/`, com zero ausências. A cópia interna `sonic1-ext/` na raiz do repositório principal foi removida pelo coordenador em 28/11/2026. A verificação com `sh .github/checa-core.sh` passou com `checa-core: OK` tanto na árvore principal quanto no worktree de integração. A comparação abrange arquivos regulares, diretórios e links simbólicos, sem outros tipos de entrada.
