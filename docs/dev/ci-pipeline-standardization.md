# Padronização da Esteira de CI do Tachinha

## Objetivo
Corrigir e padronizar o pipeline de CI do Tachinha em `.forgejo/workflows/ci.yml` para execução hermética no contêiner `gost-ci-cross` com runner `ubuntu-latest`, e garantir resiliência dos testes de integração quando o motor Joaju não estiver instalado no ambiente.

## Especificação Técnica
1. **Pipeline de Automação (`.forgejo/workflows/ci.yml`):**
   - Substituição do arquivo com sintaxe e indentação inválidas `.forgejo/workflows/ci.yaml` por `.forgejo/workflows/ci.yml`.
   - Utilização do executor canônico `runs-on: ubuntu-latest`.
   - Execução dentro da imagem soberana e padronizada `gambi.2lp.in/lumen/gost-ci-cross:latest`.
   - Passos estritos de qualidade:
     - `cargo fmt -- --check`
     - `cargo clippy --all-targets -- -D warnings`
     - `cargo test --all-targets`
     - `cccp check --strict`

2. **Resiliência de Integração (`tests/ssg_test.rs`):**
   - Expor função pública `tachinha::is_joaju_available() -> bool` para consulta limpa do estado do motor no ambiente.
   - No teste `test_compile_markdown_via_joaju_engine`, verificar a disponibilidade do Joaju antes de validar a saída rica de tabelas acadêmicas, garantindo que o fallback semântico gracioso funcione sem quebras em ambientes mínimos de CI.
