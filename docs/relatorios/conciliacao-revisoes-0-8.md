# Conciliação das revisões das etapas 0 a 8

Base: plano e registro em `docs/arquivo/planos/`, plano geral e DP1 em `docs/estado.md`. Esta é uma classificação inicial, não uma prova de conclusão. As etapas [R] continuam condicionadas ao Portão R. A DP1 permite a execução no host, mas não ativa o detector, não altera o manifesto e não assina referências.

| Item | Encaminhamento e dependência |
| --- | --- |
| R0.01 | X12 [R]: detector independente. Patch preparado, aplicação e controles pendentes. |
| R0.02 | X12 [R]: detector e lock no host. A exigência específica do contêiner deixa de ser o alvo, sem dispensar a prova. |
| R0.03 | X12 [R]: cobrir formatos de dados e controles com ROM; patches preparados não provam ativação. |
| R0.04 | X12 [R]: decidir e provar proteção de conteúdo no pre-push. |
| R0.05 | X15 [R]: atualizar documentação depois de conferir R0.06. |
| R0.06 | Y1: conferir interface e prova; existe uso de `textContent`, conclusão ainda não comprovada. |
| R0.07 | Y1: avaliar e adaptar scripts ao host conforme uso real. |
| R0.08 | Y1: CI verde já observada; conferir Pages. Ambiente novo segue em X9 a X11 [R]. |
| R1.01 | Y1: conferir mapa de rótulos e documentação. |
| R1.02 | Y1: decisão sobre risco e proteção do manifesto; não presumir escolha. |
| R2.01 | Y1: conferir geração de inventário sem traces. |
| R2.02 | Y1: inventários, após R0.07 e R2.01. |
| R2.03 | Y1: gerar inventários após R2.02, sujeito ao oráculo disponível. |
| R2.04 | Y5, PR congelado: conferir patch e testes ocultos. Mudança dos ocultos espera X13 [R]. |
| R2.05 | Y1: conferir fluxo de assinatura, sem acessar a chave. |
| R2.06 | X15 [R]: atualizar estado e base após R1.01. |
| R2.07 | Y5: aplicar referências aprovadas e deixar assinatura para Marcelo. |
| R3.01 | Y5, PR congelado: conferir manifesto e correção. |
| R3.02 | Y2: provar descompressão após R3.01; assinatura externa quando necessária. |
| R3.03 | Y2: revisar documentação com evidência. |
| R4.01 | Y2: verificar falhas do comando de vídeo e o alcance do congelamento. |
| R4.02 | Y2: quatro casos de vídeo após R0.07 e R4.01. |
| R4.03 | Y2: rodar os casos no oráculo após R4.02. |
| R5.01 | Y2: instrumentar descompressão sem mudar comportamento e provar. |
| R5.02 | Y5, PR congelado: referências de rotinas e assinatura pendentes. |
| R5.03 | Y2: prova após R5.01 e R5.02; exclusões exigem aprovação. |
| R5.04 | Y2: conferir testes de rotinas de VDP. |
| R5.05 | Y2: conferir memória e provar com guardas e oráculo. |
| R5.06 | X15 [R]: documentação após R2.06 e R5.02. |
| R6.01 | Y3: decisão sobre máquina Z80, não presumida. |
| R6.02 | Y3: revisar origem dos bytes, detector X12 [R] e decisão pendente. |
| R6.03 | Y3: depende da decisão R6.01. |
| R6.04 | Y3: conferir driver e prova no oráculo. |
| R6.05 | Y5, PR congelado: exclusões e assinatura dependem de Marcelo. |
| R7.01 | Y3: conferir tabelas e prova no oráculo. |
| R7.02 | Y3: depende de R7.01. |
| R7.03 | Y3: decidir o bloco opcional O7. |
| R7.04 | Y5, PR congelado: comparador de abertura. |
| R7.05 | Y3: diagnóstico, após conferir R0.06. |
| R8.01 | X14 [R]: apurar origem e licença do FM, sem presumir conclusão. |
| R8.02 | X14 e X15 [R]: documentar conforme resultado de R8.01. |
| R8.03 | Y5, PR congelado: conferir patches de CI e manifesto com X9 e X10. |
| R8.04 | Y4: ocupação externa existe; provar sinal e convergência. |
| R8.05 | Y4: ocupação existe no console e web; provar taxa, pré-carga e navegador após R8.04 e R7.05. |
| R8.06 | Y4: documentação após conferir implementação e R5.06. |
| R8.07 | Y4: conferir existência e eficácia dos testes FM e PSG. |
| R8.08 | Y5, PR congelado: comparador de síntese, após adaptar R0.07. |
| R8.09 | Y5, PR congelado: teste do comparador e suas referências. |
| R8.10 | Y5, PR congelado: comparador e filtro após R8.04 e R8.08. |
| R8.11 | Y4: compatibilidade PCM e worklet ainda depende de decisão ou requisito atualizado. |
| R8.12 | Y4: escuta, assinatura e prova wasm, após R8.03 e R8.05. |

Os cinco itens opcionais R7.06 a R7.10 ficam fora dos 51. Dependem de R7.03, R7.01 e R7.02 e podem ser conciliados com Z3.

## Ordem

Y1 a Y4 seguem as dependências acima e os portões da DP1. Alterações em referências congeladas ficam em PRs próprios de Y5, fora da pilha. As assinaturas são feitas por Marcelo ao final. A divergência da guarda de imagem observada na main precisa ser resolvida ou explicada antes de usar a guarda para provar preservação do comportamento.
