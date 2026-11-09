# Integração do Motor de Renderização Joaju no Tachinha

## Objetivo
Refatorar o motor de compilação de páginas do Tachinha para delegar a renderização do conteúdo Markdown ao compilador Joaju (`joaju render-html`), assegurando compatibilidade tipográfica absoluta e fidelidade total com a visualização do Forgejo.

## Especificação Técnica
1. **Compilação de Documentos (`compile_markdown` / `compile_document`):**
   - Transpila links Markdown (.md -> .html) mantendo links e âncoras intactos.
   - Envia o documento pré-processado para o motor Joaju via subcomando `render-html` (lendo via `stdin` e capturando `stdout`).
   - Resolução do executável: busca a variável de ambiente `JOAJU_BIN`, executável no `PATH` (`joaju`) ou paths conhecidos (`~/.local/bin/joaju`, `../joaju/target/debug/joaju`).
   - Caso o Joaju não esteja disponível no ambiente ou ocorra erro de execução, aplica fallback seguro para geração de HTML CommonMark/GFM básico.

2. **Benefícios Arquiteturais:**
   - **Zero Recompilação Pesada:** O Tachinha permanece extremamente leve e rápido sem precisar compilar diretamente as árvores do Typst/C-ABI do Joaju.
   - **SSOT Universal:** Tabelas ricas, pedigrees, diagramas e fórmulas renderizados de forma idêntica tanto no site estático quanto no Forgejo.
