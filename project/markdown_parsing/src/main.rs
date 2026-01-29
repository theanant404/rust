use clap::Parser;
use maud::{html, Markup, PreEscaped, DOCTYPE};
use pulldown_cmark::{html, Options, Parser as MarkdownParser};
use std::{fs, path::PathBuf};

#[derive(Parser, Debug)]
struct Args {
    /// input markdown file path
    #[arg(short, long)]
    input: String,

    /// output HTML file path (defaults to output.html)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// include CSS styling
    #[arg(short, long, default_value_t = true)]
    style: bool,
}

fn get_default_css() -> &'static str {
    r#"
    body {
        font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
        line-height: 1.6;
        color: #333;
        max-width: 900px;
        margin: 0 auto;
        padding: 20px;
        background-color: #f5f5f5;
    }
    
    h1, h2, h3, h4, h5, h6 {
        color: #2c3e50;
        margin-top: 24px;
        margin-bottom: 12px;
        font-weight: 600;
    }
    
    h1 {
        border-bottom: 2px solid #3498db;
        padding-bottom: 10px;
        font-size: 2.5em;
    }
    
    h2 {
        border-bottom: 1px solid #3498db;
        padding-bottom: 8px;
        font-size: 2em;
    }
    
    h3 {
        font-size: 1.5em;
    }
    
    h4, h5, h6 {
        font-size: 1.2em;
    }
    
    p {
        margin: 12px 0;
    }
    
    a {
        color: #3498db;
        text-decoration: none;
    }
    
    a:hover {
        text-decoration: underline;
    }
    
    code {
        background-color: #f0f0f0;
        padding: 2px 6px;
        border-radius: 3px;
        font-family: 'Courier New', monospace;
        font-size: 0.9em;
    }
    
    pre {
        background-color: #2c3e50;
        color: #ecf0f1;
        padding: 15px;
        border-radius: 5px;
        overflow-x: auto;
        font-family: 'Courier New', monospace;
        font-size: 0.95em;
        line-height: 1.5;
    }
    
    pre code {
        background-color: transparent;
        padding: 0;
        color: #ecf0f1;
    }
    
    blockquote {
        border-left: 4px solid #3498db;
        padding-left: 15px;
        margin: 15px 0;
        color: #666;
        font-style: italic;
    }
    
    ul, ol {
        margin: 12px 0;
        padding-left: 30px;
    }
    
    li {
        margin: 8px 0;
    }
    
    table {
        border-collapse: collapse;
        width: 100%;
        margin: 15px 0;
    }
    
    table th {
        background-color: #34495e;
        color: white;
        padding: 12px;
        text-align: left;
        font-weight: 600;
    }
    
    table td {
        border: 1px solid #bdc3c7;
        padding: 10px;
    }
    
    table tr:nth-child(even) {
        background-color: #f9f9f9;
    }
    
    table tr:hover {
        background-color: #ecf0f1;
    }
    
    hr {
        border: none;
        height: 2px;
        background-color: #bdc3c7;
        margin: 30px 0;
    }
    
    img {
        max-width: 100%;
        height: auto;
        border-radius: 5px;
        margin: 15px 0;
    }
    
    em, i {
        font-style: italic;
    }
    
    strong, b {
        font-weight: 600;
        color: #2c3e50;
    }
    
    del, s {
        text-decoration: line-through;
        color: #999;
    }
    "#
}

fn render_html_page(content: &str, include_style: bool) -> Markup {
    if include_style {
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1.0";
                    meta name="description" content="Markdown to HTML converted document";
                    title { "Markdown Document" }
                    style {
                        (PreEscaped(get_default_css()))
                    }
                }
                body {
                    (PreEscaped(content.to_string()))
                }
            }
        }
    } else {
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1.0";
                    title { "Markdown Document" }
                }
                body {
                    (PreEscaped(content.to_string()))
                }
            }
        }
    }
}

fn main() {
    let args = Args::parse();

    // Read markdown file
    let markdown_input = fs::read_to_string(&args.input).unwrap_or_else(|err| {
        eprintln!("Error reading markdown file '{}': {}", args.input, err);
        std::process::exit(1);
    });

    // Configure markdown parsing options
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_TASKLISTS);

    // Parse markdown to HTML
    let parser = MarkdownParser::new_ext(&markdown_input, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    // Render full HTML page with styling
    let full_html_output = render_html_page(&html_output, args.style).into_string();

    // Determine output path
    let output_path = args.output.unwrap_or_else(|| PathBuf::from("output.html"));

    // Write to file
    fs::write(&output_path, &full_html_output).unwrap_or_else(|err| {
        eprintln!(
            "Error writing HTML file '{}': {}",
            output_path.display(),
            err
        );
        std::process::exit(1);
    });

    println!(
        "✓ Successfully converted '{}' to '{}'",
        args.input,
        output_path.display()
    );
}
