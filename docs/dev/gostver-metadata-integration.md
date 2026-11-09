# Integração Determinística com GOSTVER e Geração de Artefatos

## Objetivo
Prover ao motor Tachinha a capacidade de inspecionar a raiz do projeto em busca do arquivo `GOSTVER` (e opcionalmente `Cargo.toml`/`VERSION`), extraindo os metadados de execução:
- `APP_TYPE`: define o arquétipo canônico (`binary`, `manifesto`, `web`, `hybrid`).
- `VERSION`: versão semântica da aplicação.
- Geração de metadados embutidos no rodapé ou cabeçalho HTML determinístico.

## Especificação Técnica
1. Função `pub fn detect_app_archetype(root: &Path) -> AppArchetype`:
   - Lê `root.join("GOSTVER")`.
   - Se encontrar `APP_TYPE="<tipo>"`, faz o parse via `AppArchetype::from_str_loose`.
   - Caso `GOSTVER` não exista ou não contenha `APP_TYPE`, retorna `AppArchetype::Binary` como padrão canônico seguro.

2. Função `pub fn build_site(root: &Path, out_dir: &Path) -> Result<usize, String>`:
   - Utiliza automaticamente o arquétipo detectado de `root` para compilar todas as páginas com os devidos atributos `data-archetype` e classes de tema (`theme-constructivist`, `theme-editorial`, `theme-authorial`, `theme-hybrid`).
   - Copia ativos estáticos caso a pasta `docs/assets` ou `assets` exista para `out_dir/assets`.
