# Arquitetura do Motor SSG Tachinha

## 1. Propósito
O Tachinha é o gerador canônico de sites estáticos e landing pages para repositórios do ecossistema Gosplan/GOST, garantindo que `docs/` e `SPEC.md` componham uma SSOT única sem duplicações manuais.

## 2. Comandos Canônicos da CLI
- `tachinha build [--input <DIR>] [--output <DIR>]`: Compila os arquivos Markdown e metadados gerando a projeção estática em `site/` ou `dist/site/`.
- `tachinha serve [--dir <DIR>] [--port <PORT>]`: Executa servidor HTTP estático local para pré-visualização.

## 3. Modelo de Compilação
1. **Parser de Documentos:** Lê `SPEC.md`, `README.md`, `docs/user/` e `docs/dev/`.
2. **Resolução de Links:** Transpila referências Markdown relativas para URLs web limpas.
3. **Template e Layout:** Renderiza páginas com tema canônico e rodapé de duas linhas conforme o perfil GOST.
