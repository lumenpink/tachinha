# Especificação Técnica — Ticket #2: Topologia de Rotas e Resolução de Links

## 1. Topologia de Rotas
O Tachinha mapeia os arquivos canônicos do repositório para rotas web limpas:
- `docs/user/<slug>.md` $\rightarrow$ `/user/<slug>.html` (ou `/user/<slug>/index.html`)
- `docs/dev/<slug>.md` $\rightarrow$ `/dev/<slug>.html` (ou `/dev/<slug>/index.html`)
- `SPEC.md` $\rightarrow$ `/spec.html`
- A página `docs/user/index.md` (ou `docs/user/inicio.md` ou `README.md`) assume a rota raiz `/index.html`.

## 2. Resolução de Links Relativos Markdown
Durante a compilação, qualquer link relativo que aponte para um arquivo Markdown é reescrito:
1. Links terminados em `.md` são transformados em links correspondentes para a rota web (ex.: `../user/inicio.md` $\rightarrow$ `/user/inicio.html`).
2. Fragmentos e âncoras são preservados (ex.: `guia.md#secao` $\rightarrow$ `guia.html#secao`).
3. Links absolutos ou URLs externas (`http://`, `https://`, `mailto:`) não sofrem alteração.
4. Referências cruzadas unidirecionais de `dev` para `user` funcionam transparentemente tanto na visualização pura de repositório Git quanto no site gerado.
