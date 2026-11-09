//! Motor SSG Tachinha

use pulldown_cmark::{html, Options, Parser};
use std::fs;
use std::path::{Path, PathBuf};

/// Compila texto Markdown bruto para HTML semântico
pub fn compile_markdown(input: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(input, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

/// Envolve o conteúdo HTML compilado em um template de página padrão
pub fn render_page(title: &str, body_html: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{title}</title>
    <link rel="stylesheet" href="/assets/style.css">
</head>
<body>
    <main class="content">
{body_html}
    </main>
    <footer class="footer">
        <p>Desenvolvido com o motor canônico Tachinha</p>
    </footer>
</body>
</html>"#
    )
}

/// Compila todos os documentos de documentação para o diretório de saída
pub fn build_site(root: &Path, out_dir: &Path) -> Result<usize, String> {
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let mut count = 0;

    let candidates = [
        ("docs/user", "user"),
        ("docs/dev", "dev"),
        ("docs", "docs"),
    ];

    for (src_rel, target_rel) in &candidates {
        let src_path = root.join(src_rel);
        if src_path.is_dir() {
            let files = collect_markdown_files(&src_path);
            for file in files {
                if let Ok(rel) = file.strip_prefix(&src_path) {
                    let out_file = out_dir.join(target_rel).join(rel).with_extension("html");
                    if let Some(parent) = out_file.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    if let Ok(content) = fs::read_to_string(&file) {
                        let body_html = compile_markdown(&content);
                        let title = file
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Documentação");
                        let full_page = render_page(title, &body_html);
                        if fs::write(&out_file, full_page).is_ok() {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    // Se houver SPEC.md na raiz, compila
    let spec_path = root.join("SPEC.md");
    if spec_path.is_file() {
        if let Ok(content) = fs::read_to_string(&spec_path) {
            let body_html = compile_markdown(&content);
            let full_page = render_page("Especificação", &body_html);
            let _ = fs::write(out_dir.join("spec.html"), full_page);
            count += 1;
        }
    }

    // Se gerou user/inicio.html ou docs/inicio.html e não há index.html, copia para index.html
    let index_file = out_dir.join("index.html");
    if !index_file.exists() {
        let user_inicio = out_dir.join("user/inicio.html");
        if user_inicio.exists() {
            let _ = fs::copy(&user_inicio, &index_file);
        }
    }

    Ok(count)
}

fn collect_markdown_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                files.extend(collect_markdown_files(&p));
            } else if p.is_file() && p.extension().map_or(false, |ext| ext == "md") {
                files.push(p);
            }
        }
    }
    files
}
