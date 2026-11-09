use std::fs;
use tempfile::tempdir;

#[test]
fn test_compile_markdown_to_html_basic() {
    let md = "# Olá Mundo\n\nEste é o motor **Tachinha**.";
    let html = tachinha::compile_markdown(md);
    assert!(html.contains("<h1>Olá Mundo</h1>"));
    assert!(html.contains("<strong>Tachinha</strong>"));
}

#[test]
fn test_build_site_from_docs() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();

    // Cria docs/user/inicio.md
    fs::create_dir_all(root.join("docs/user")).unwrap();
    fs::write(
        root.join("docs/user/inicio.md"),
        "# Guia do Usuário\n\nBem-vinda.",
    )
    .unwrap();

    let out_dir = root.join("dist/site");
    let count = tachinha::build_site(root, &out_dir).expect("build_site");
    assert!(count >= 1, "Pelo menos um documento deve ser compilado");
    assert!(out_dir.join("user/inicio.html").is_file() || out_dir.join("index.html").is_file());

    // Teste de mutação: diretório vazio não deve emitir arquivos espúrios
    let empty_dir = dir.path().join("empty_workspace");
    fs::create_dir_all(&empty_dir).unwrap();
    let empty_out = dir.path().join("empty_out");
    let empty_count = tachinha::build_site(&empty_dir, &empty_out).expect("empty_build");
    assert_eq!(
        empty_count, 0,
        "Diretório vazio não deve compilar documentos"
    );
}

#[test]
fn test_resolve_markdown_relative_links() {
    let md = "Consulte o [Guia do Usuário](../user/inicio.md) e a [Norma](SPEC.md#secao) ou [Externo](https://gost.2lp.in).";
    let resolved = tachinha::resolve_markdown_links(md, "dev/internals");
    assert!(
        resolved.contains("/user/inicio.html"),
        "Link relativo user deve ser resolvido para rota web: got '{}'",
        resolved
    );
    assert!(
        resolved.contains("/spec.html#secao"),
        "SPEC.md deve ser resolvido para /spec.html#secao: got '{}'",
        resolved
    );
    assert!(
        resolved.contains("https://gost.2lp.in"),
        "Link externo deve ser preservado intacto"
    );

    let html = tachinha::compile_document(md, "dev/internals");
    assert!(html.contains("href=\"/user/inicio.html\""));
    assert!(html.contains("href=\"/spec.html#secao\""));

    // Teste de mutação: links não-markdown (ex: imagens, âncoras locais) não devem virar .html
    let md_mut = "Veja a imagem ![Logo](assets/logo.png) e vá para [#intro](#intro).";
    let resolved_mut = tachinha::resolve_markdown_links(md_mut, "user/guia");
    assert!(
        resolved_mut.contains("(assets/logo.png)"),
        "Imagens não devem ser alteradas para html"
    );
    assert!(
        resolved_mut.contains("(#intro)"),
        "Âncoras puras devem ser preservadas"
    );
}

#[test]
fn test_archetype_themes_rendering() {
    use tachinha::AppArchetype;

    let binary_html =
        tachinha::render_page_for_archetype("App CLI", "<p>Binário</p>", AppArchetype::Binary);
    assert!(binary_html.contains("data-archetype=\"binary\""));
    assert!(binary_html.contains("theme-constructivist"));

    let manifesto_html =
        tachinha::render_page_for_archetype("Norma GOST", "<p>Texto</p>", AppArchetype::Manifesto);
    assert!(manifesto_html.contains("data-archetype=\"manifesto\""));
    assert!(manifesto_html.contains("theme-editorial"));

    let web_html = tachinha::render_page_for_archetype("Webapp", "<p>App</p>", AppArchetype::Web);
    assert!(web_html.contains("data-archetype=\"web\""));
    assert!(web_html.contains("theme-authorial"));

    let hybrid_html =
        tachinha::render_page_for_archetype("Híbrido", "<p>Misto</p>", AppArchetype::Hybrid);
    assert!(hybrid_html.contains("data-archetype=\"hybrid\""));
    assert!(hybrid_html.contains("theme-hybrid"));

    // Testes de mutação: fallback de arquétipo desconhecido para Binary
    let parsed_unknown = AppArchetype::from_str_loose("unknown-app");
    assert_eq!(parsed_unknown, AppArchetype::Binary);
    assert_eq!(parsed_unknown.theme_class(), "theme-constructivist");

    let parsed_web = AppArchetype::from_str_loose("  WEBAPP \n");
    assert_eq!(parsed_web, AppArchetype::Web);
    assert_eq!(parsed_web.theme_class(), "theme-authorial");

    let parsed_doc = AppArchetype::from_str_loose("doc");
    assert_eq!(parsed_doc, AppArchetype::Manifesto);
    assert_eq!(parsed_doc.theme_class(), "theme-editorial");
}

#[test]
fn test_detect_app_archetype_from_gostver() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();

    // Sem GOSTVER deve retornar Binary por padrão
    assert_eq!(
        tachinha::detect_app_archetype(root),
        tachinha::AppArchetype::Binary
    );

    // Com GOSTVER contendo APP_TYPE="manifesto"
    let gostver_path = root.join("GOSTVER");
    std::fs::write(&gostver_path, "APP_TYPE=\"manifesto\"\nVERSION=\"1.0.0\"\n").unwrap();
    assert_eq!(
        tachinha::detect_app_archetype(root),
        tachinha::AppArchetype::Manifesto
    );

    // Com GOSTVER contendo APP_TYPE=web
    std::fs::write(&gostver_path, "APP_TYPE=web\n").unwrap();
    assert_eq!(
        tachinha::detect_app_archetype(root),
        tachinha::AppArchetype::Web
    );

    // Testes de mutação: linhas malformadas, comentários e múltiplos campos
    std::fs::write(
        &gostver_path,
        "# Comentário\nNAME=app\n\nAPP_TYPE='hybrid'\nVERSION=2.0\n",
    )
    .unwrap();
    assert_eq!(
        tachinha::detect_app_archetype(root),
        tachinha::AppArchetype::Hybrid
    );

    std::fs::write(&gostver_path, "MALFORMED_LINE\nAPP_TYPE_OTHER=something\n").unwrap();
    assert_eq!(
        tachinha::detect_app_archetype(root),
        tachinha::AppArchetype::Binary
    );
}

#[test]
fn test_build_site_with_gostver_archetype() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let docs = root.join("docs");
    std::fs::create_dir_all(&docs).unwrap();

    std::fs::write(root.join("GOSTVER"), "APP_TYPE=\"manifesto\"\n").unwrap();
    std::fs::write(docs.join("intro.md"), "# Manifesto\nTexto livre.").unwrap();

    let out_dir = root.join("site");
    let count = tachinha::build_site(root, &out_dir).unwrap();
    assert_eq!(count, 1);

    let html = std::fs::read_to_string(out_dir.join("docs/intro.html")).unwrap();
    assert!(html.contains("data-archetype=\"manifesto\""));
    assert!(html.contains("theme-editorial"));

    // Teste de mutação: cópia recursiva de assets
    let assets_dir = root.join("assets");
    std::fs::create_dir_all(&assets_dir).unwrap();
    std::fs::write(assets_dir.join("style.css"), "body { color: red; }").unwrap();

    let _ = tachinha::build_site(root, &out_dir).unwrap();
    assert!(out_dir.join("assets/style.css").exists());
}

#[test]
fn test_compile_markdown_via_joaju_engine() {
    let md = "# Documento Joaju\n\n```table\ncol1,col2\nval1,val2\n```\n";
    let html = tachinha::compile_markdown(md);

    assert!(html.contains("<h1>Documento Joaju</h1>"));
    if tachinha::is_joaju_available() {
        assert!(
            html.contains("joaju-academic-table"),
            "O HTML compilado deve conter tabela estilizada pelo motor Joaju"
        );
    } else {
        assert!(
            html.contains("col1") && html.contains("col2"),
            "Fallback CommonMark deve renderizar as colunas da tabela"
        );
    }

    // Teste de mutação: fallback limpo quando JOAJU_BIN é inválido
    std::env::set_var("JOAJU_BIN", "/caminho/inexistente/para/joaju_fake");
    let fallback_html = tachinha::compile_markdown("# Fallback Semântico");
    assert!(fallback_html.contains("<h1>Fallback Semântico</h1>"));
    std::env::remove_var("JOAJU_BIN");
}
