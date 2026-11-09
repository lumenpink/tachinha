//! Motor SSG Tachinha

use pulldown_cmark::{html, Options, Parser};
use std::fs;
use std::path::{Path, PathBuf};

/// Arquétipos canônicos de aplicação do ecossistema GOST
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppArchetype {
    #[default]
    Binary,
    Manifesto,
    Web,
    Hybrid,
}

impl AppArchetype {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "web" | "webapp" => Self::Web,
            "hybrid" => Self::Hybrid,
            "manifesto" | "doc" | "docs" => Self::Manifesto,
            _ => Self::Binary,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Binary => "binary",
            Self::Manifesto => "manifesto",
            Self::Web => "web",
            Self::Hybrid => "hybrid",
        }
    }

    pub fn theme_class(&self) -> &'static str {
        match self {
            Self::Binary => "theme-constructivist",
            Self::Manifesto => "theme-editorial",
            Self::Web => "theme-authorial",
            Self::Hybrid => "theme-hybrid",
        }
    }
}

/// Localiza o binário do motor Joaju no ambiente
fn find_joaju_bin() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("JOAJU_BIN") {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(output) = std::process::Command::new("which").arg("joaju").output() {
        if output.status.success() {
            let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    let candidates = [
        "/home/lumen/.local/bin/joaju",
        "/home/lumen/src/joaju/target/debug/joaju",
        "/home/lumen/src/joaju/target/release/joaju",
    ];
    for c in &candidates {
        let p = PathBuf::from(c);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Verifica se o binário do motor Joaju está disponível no ambiente
#[must_use]
pub fn is_joaju_available() -> bool {
    find_joaju_bin().is_some()
}

/// Compila texto Markdown bruto para HTML semântico utilizando o motor Joaju
pub fn compile_markdown(input: &str) -> String {
    if let Some(bin) = find_joaju_bin() {
        if let Ok(mut child) = std::process::Command::new(bin)
            .arg("render-html")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write;
                let _ = stdin.write_all(input.as_bytes());
            }
            if let Ok(output) = child.wait_with_output() {
                if output.status.success() {
                    return String::from_utf8_lossy(&output.stdout).into_owned();
                }
            }
        }
    }

    compile_markdown_fallback(input)
}

fn compile_markdown_fallback(input: &str) -> String {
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

/// Transpila links relativos Markdown (.md) para rotas HTTP limpas (.html)
pub fn resolve_markdown_links(input: &str, current_route: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start_bracket) = rest.find('[') {
        result.push_str(&rest[..start_bracket]);
        let after_bracket = &rest[start_bracket..];

        if let Some(end_bracket) = after_bracket.find(']') {
            let label = &after_bracket[1..end_bracket];
            let after_label = &after_bracket[end_bracket + 1..];

            if after_label.starts_with('(') {
                if let Some(end_paren) = after_label.find(')') {
                    let url = &after_label[1..end_paren];
                    let resolved_url = resolve_single_url(url, current_route);
                    result.push('[');
                    result.push_str(label);
                    result.push_str("](");
                    result.push_str(&resolved_url);
                    result.push(')');
                    rest = &after_label[end_paren + 1..];
                    continue;
                }
            }
        }

        result.push('[');
        rest = &after_bracket[1..];
    }
    result.push_str(rest);
    result
}

fn resolve_single_url(url: &str, current_route: &str) -> String {
    // Preserva links externos e âncoras puras
    if url.contains("://") || url.starts_with('#') || url.starts_with("mailto:") {
        return url.to_string();
    }

    let (path_part, anchor_part) = match url.find('#') {
        Some(idx) => (&url[..idx], &url[idx..]),
        None => (url, ""),
    };

    if let Some(base_no_ext) = path_part.strip_suffix(".md") {
        if path_part == "SPEC.md" || path_part.ends_with("/SPEC.md") {
            return format!("/spec.html{}", anchor_part);
        }

        if base_no_ext.starts_with('/') {
            return format!("{}.html{}", base_no_ext, anchor_part);
        }

        if base_no_ext.starts_with("../") {
            let clean = base_no_ext.trim_start_matches("../");
            return format!("/{}.html{}", clean, anchor_part);
        }

        // Relativo à rota atual
        let parent = Path::new(current_route)
            .parent()
            .and_then(|p| p.to_str())
            .unwrap_or("");
        if parent.is_empty() {
            format!("/{}.html{}", base_no_ext, anchor_part)
        } else {
            format!("/{}/{}.html{}", parent, base_no_ext, anchor_part)
        }
    } else {
        url.to_string()
    }
}

/// Resolve links relativos e compila o documento Markdown para HTML
pub fn compile_document(input: &str, current_route: &str) -> String {
    let resolved = resolve_markdown_links(input, current_route);
    compile_markdown(&resolved)
}

/// Detecta o arquétipo canônico da aplicação inspecionando o arquivo GOSTVER na raiz
pub fn detect_app_archetype(root: &Path) -> AppArchetype {
    let gostver_path = root.join("GOSTVER");
    if gostver_path.is_file() {
        if let Ok(content) = fs::read_to_string(&gostver_path) {
            for line in content.lines() {
                let trimmed = line.trim();
                if let Some(val) = trimmed.strip_prefix("APP_TYPE=") {
                    let clean = val.trim_matches('"').trim_matches('\'').trim();
                    return AppArchetype::from_str_loose(clean);
                }
            }
        }
    }
    AppArchetype::Binary
}

/// Envolve o conteúdo HTML compilado em um template de página padrão com base no arquétipo
pub fn render_page_for_archetype(title: &str, body_html: &str, archetype: AppArchetype) -> String {
    let archetype_str = archetype.as_str();
    let theme_class = archetype.theme_class();
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR" data-archetype="{archetype_str}">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{title}</title>
    <link rel="stylesheet" href="/assets/style.css">
</head>
<body class="{theme_class}">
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

/// Envolve o conteúdo HTML compilado em um template de página padrão
pub fn render_page(title: &str, body_html: &str) -> String {
    render_page_for_archetype(title, body_html, AppArchetype::Binary)
}

/// Compila todos os documentos de documentação para o diretório de saída
pub fn build_site(root: &Path, out_dir: &Path) -> Result<usize, String> {
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let mut count = 0;
    let archetype = detect_app_archetype(root);

    let candidates = [("docs/user", "user"), ("docs/dev", "dev"), ("docs", "docs")];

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
                        let route_str = format!("{}/{}", target_rel, rel.display());
                        let body_html = compile_document(&content, &route_str);
                        let title = file
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Documentação");
                        let full_page = render_page_for_archetype(title, &body_html, archetype);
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
            let body_html = compile_document(&content, "spec");
            let full_page = render_page_for_archetype("Especificação", &body_html, archetype);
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

    // Copia pasta de ativos se existir em docs/assets ou assets
    let assets_candidates = [root.join("docs/assets"), root.join("assets")];
    for assets_src in &assets_candidates {
        if assets_src.is_dir() {
            let assets_dest = out_dir.join("assets");
            let _ = fs::create_dir_all(&assets_dest);
            copy_dir_recursive(assets_src, &assets_dest);
        }
    }

    Ok(count)
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    if let Ok(entries) = fs::read_dir(src) {
        for entry in entries.flatten() {
            let p = entry.path();
            let target = dst.join(entry.file_name());
            if p.is_dir() {
                let _ = fs::create_dir_all(&target);
                copy_dir_recursive(&p, &target);
            } else if p.is_file() {
                let _ = fs::copy(&p, &target);
            }
        }
    }
}

fn collect_markdown_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                files.extend(collect_markdown_files(&p));
            } else if p.is_file() && p.extension().is_some_and(|ext| ext == "md") {
                files.push(p);
            }
        }
    }
    files
}
