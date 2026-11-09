# Especificação Técnica — Ticket #3: Sistema de Temas por Arquétipo

## 1. Arquétipos Canônicos (`AppArchetype`)
O Tachinha implementa temas sob medida para os 4 arquétipos do ecossistema GOST:
1. `Binary`:
   - Tema construtivista padronizado para CLIs e daemons de infraestrutura.
   - Tipografia sem serifa geométrica, contraste marcante, badge de versão e comandos rápidos de terminal (`$ curl ...` ou `$ cargo install ...`).
2. `Manifesto`:
   - Tema editorial voltado para normas e manifestos textuais.
   - Tipografia serifada de alta densidade e legibilidade, largura de leitura confortável ($\le 70\text{ch}$), sumário e índice remissivo.
3. `Web`:
   - Modo autoral flexível para webapps como *Navalha* e *Lírica*.
   - Renderização limpa dos blocos de documentação sem aplicar classes rígidas, respeitando assets e estilos autorais do projeto.
4. `Hybrid`:
   - Layout misto com apresentação do binário e botão de lançamento rápido da aplicação web (`/app/` ou interface interativa).

## 2. API do Renderizador
- `render_page_for_archetype(title: &str, body_html: &str, archetype: AppArchetype) -> String`
- `build_site_with_archetype(root: &Path, out_dir: &Path, archetype: AppArchetype) -> Result<usize, String>`
