use openidea_plugin::{Position, Range};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommentTokens {
    pub line: Option<&'static str>,
    pub block: Option<(&'static str, &'static str)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub name: String,
    pub start_line: u32,
    pub end_line: u32,
}

enum Marker {
    Start(String),
    End,
}

fn base_comment_tokens(language: &str) -> CommentTokens {
    match language {
    "arduino" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "arkts" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "asciidoc" => CommentTokens { line: Some("//"), block: None },
    "asm" => CommentTokens { line: None, block: None },
    "astro" => CommentTokens { line: None, block: Some(("<!--", "-->")) },
    "axaml" => CommentTokens { line: None, block: Some(("<!--", "-->")) },
    "bat" => CommentTokens { line: Some("@REM"), block: None },
    "blade" => CommentTokens { line: None, block: Some(("{{--", "--}}")) },
    "c" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "cfml" => CommentTokens { line: Some("//"), block: Some(("<!---", "--->")) },
    "cfscript" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "clojure" => CommentTokens { line: Some(";"), block: None },
    "cmake" => CommentTokens { line: Some("#"), block: Some(("#[[", "]]")) },
    "cpp" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "csharp" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "css" => CommentTokens { line: None, block: Some(("/*", "*/")) },
    "d" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "dart" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "diff" => CommentTokens { line: None, block: None },
    "django-html" => CommentTokens { line: None, block: Some(("{#", "#}")) },
    "dockerfile" => CommentTokens { line: Some("#"), block: None },
    "dotenv" => CommentTokens { line: Some("#"), block: None },
    "elixir" => CommentTokens { line: Some("#"), block: None },
    "erb" => CommentTokens { line: None, block: Some(("<%#", "%>")) },
    "erlang" => CommentTokens { line: Some("%"), block: None },
    "fish" => CommentTokens { line: Some("#"), block: None },
    "freemarker" => CommentTokens { line: None, block: Some(("<#--", "-->")) },
    "fsharp" => CommentTokens { line: Some("//"), block: Some(("(*", "*)")) },
    "fsharp.signature" => CommentTokens { line: Some("//"), block: Some(("(*", "*)")) },
    "gdscript" => CommentTokens { line: Some("#"), block: None },
    "gdshader" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "gherkin" => CommentTokens { line: Some("#"), block: None },
    "gitattributes" => CommentTokens { line: Some("#"), block: None },
    "gleam" => CommentTokens { line: Some("//"), block: None },
    "go" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "go.mod" => CommentTokens { line: Some("//"), block: None },
    "go.work" => CommentTokens { line: Some("//"), block: None },
    "godot-resource" => CommentTokens { line: Some(";"), block: None },
    "gohtml" => CommentTokens { line: None, block: Some(("{{/*", "*/}}")) },
    "gotmpl" => CommentTokens { line: None, block: Some(("{{/*", "*/}}")) },
    "graphql" => CommentTokens { line: Some("#"), block: None },
    "groovy" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "gsp" => CommentTokens { line: None, block: Some(("%{--", "--}%")) },
    "haskell" => CommentTokens { line: Some("--"), block: Some(("{-", "-}")) },
    "hcl" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "helm-template" => CommentTokens { line: Some("#"), block: Some(("{{/*", "*/}}")) },
    "hlsl" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "html" => CommentTokens { line: None, block: Some(("<!--", "-->")) },
    "http" => CommentTokens { line: Some("#"), block: None },
    "ignore" => CommentTokens { line: Some("#"), block: None },
    "ini" => CommentTokens { line: Some(";"), block: None },
    "java" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "javascript" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "javascriptreact" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "jinja" => CommentTokens { line: None, block: Some(("{#", "#}")) },
    "jinja-html" => CommentTokens { line: None, block: Some(("{#", "#}")) },
    "json" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "jsonc" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "jsp" => CommentTokens { line: None, block: Some(("<%--", "--%>")) },
    "julia" => CommentTokens { line: Some("#"), block: Some(("#=", "=#")) },
    "kotlin" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "latex" => CommentTokens { line: Some("%"), block: None },
    "less" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "log" => CommentTokens { line: None, block: None },
    "lua" => CommentTokens { line: Some("--"), block: Some(("--[[", "]]")) },
    "makefile" => CommentTokens { line: Some("#"), block: None },
    "markdown" => CommentTokens { line: None, block: Some(("<!--", "-->")) },
    "mdx" => CommentTokens { line: None, block: Some(("{/*", "*/}")) },
    "nix" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "objective-c" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "objective-cpp" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "ocaml" => CommentTokens { line: None, block: Some(("(*", "*)")) },
    "ocaml.interface" => CommentTokens { line: None, block: Some(("(*", "*)")) },
    "odin" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "perl" => CommentTokens { line: Some("#"), block: None },
    "php" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "plaintext" => CommentTokens { line: None, block: None },
    "powershell" => CommentTokens { line: Some("#"), block: Some(("<#", "#>")) },
    "prisma" => CommentTokens { line: Some("//"), block: None },
    "properties" => CommentTokens { line: Some("#"), block: None },
    "proto" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "python" => CommentTokens { line: Some("#"), block: None },
    "r" => CommentTokens { line: Some("#"), block: None },
    "razor" => CommentTokens { line: None, block: Some(("@*", "*@")) },
    "restructuredtext" => CommentTokens { line: Some(".."), block: None },
    "ruby" => CommentTokens { line: Some("#"), block: Some(("=begin", "=end")) },
    "rust" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "sass" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "scala" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "scss" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "shaderlab" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "shellscript" => CommentTokens { line: Some("#"), block: None },
    "slint" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "sql" => CommentTokens { line: Some("--"), block: Some(("/*", "*/")) },
    "strings" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "svelte" => CommentTokens { line: None, block: Some(("<!--", "-->")) },
    "swift" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "t4" => CommentTokens { line: None, block: None },
    "terraform" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "terraform-deploy" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "terraform-mock" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "terraform-search" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "terraform-stack" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "terraform-test" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "terraform-vars" => CommentTokens { line: Some("#"), block: Some(("/*", "*/")) },
    "textproto" => CommentTokens { line: Some("#"), block: None },
    "toml" => CommentTokens { line: Some("#"), block: None },
    "twig" => CommentTokens { line: None, block: Some(("{#", "#}")) },
    "typescript" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "typescriptreact" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "typst" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "unity-yaml" => CommentTokens { line: Some("#"), block: None },
    "uss" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "uxml" => CommentTokens { line: None, block: Some(("<!--", "-->")) },
    "vue" => CommentTokens { line: None, block: Some(("<!--", "-->")) },
    "wgsl" => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
    "xcconfig" => CommentTokens { line: Some("//"), block: None },
    "xml" => CommentTokens { line: None, block: Some(("<!--", "-->")) },
    "yaml" => CommentTokens { line: Some("#"), block: None },
    "zig" => CommentTokens { line: Some("//"), block: None },
        _ => CommentTokens::default(),
    }
}

fn candidate_tokens(language: &str) -> Vec<CommentTokens> {
    let mut sets = vec![base_comment_tokens(language)];
    match language {
        "vue" | "svelte" | "astro" => {
            sets.push(CommentTokens { line: Some("//"), block: Some(("/*", "*/")) });
        }
        "php" => {
            sets.push(CommentTokens { line: Some("#"), block: Some(("/*", "*/")) });
        }
        _ => {}
    }
    sets
}

pub fn find_regions(text: &str, language: &str) -> Vec<Region> {
    let tokens = candidate_tokens(language);
    let mut regions: Vec<Region> = Vec::new();
    let mut open: Vec<usize> = Vec::new();

    for (idx, raw) in text.split('\n').enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        match parse_marker(line, &tokens) {
            Some(Marker::Start(name)) => {
                open.push(regions.len());
                regions.push(Region {
                    name,
                    start_line: idx as u32,
                    end_line: u32::MAX,
                });
            }
            Some(Marker::End) => {
                if let Some(start_idx) = open.pop() {
                    regions[start_idx].end_line = idx as u32;
                }
            }
            None => {}
        }
    }

    regions.into_iter().filter(|r| r.end_line != u32::MAX).collect()
}

pub fn fold_ranges(text: &str, regions: &[Region]) -> Vec<Range> {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    regions
        .iter()
        .filter_map(|r| {
            let start = lines.get(r.start_line as usize)?;
            let end = lines.get(r.end_line as usize)?;
            let indent = start.len() - start.trim_start().len();
            let from_col = start[..indent].encode_utf16().count() as u32;
            let to_col = end.encode_utf16().count() as u32;
            Some(Range::new(Position::new(r.start_line, from_col), Position::new(r.end_line, to_col)))
        })
        .collect()
}

pub fn unfold_carets(text: &str, regions: &[Region]) -> Vec<Range> {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    regions
        .iter()
        .filter_map(|r| {
            let start = lines.get(r.start_line as usize)?;
            let indent_bytes = start.len() - start.trim_start().len();
            let indent = start[..indent_bytes].encode_utf16().count() as u32;
            let p = Position::new(r.start_line, indent + 1);
            Some(Range::new(p, p))
        })
        .collect()
}

pub fn selections_outside_folds(saved: &[Range], folds: &[Range]) -> Vec<Range> {
    saved
        .iter()
        .map(|r| {
            let head = outside_folds(r.end, folds);
            if head == r.end {
                *r
            } else {
                Range::new(head, head)
            }
        })
        .collect()
}

fn outside_folds(mut pos: Position, folds: &[Range]) -> Position {
    for _ in 0..=folds.len() {
        let mut moved = false;
        for f in folds {
            if f.start < pos && pos < f.end {
                pos = Position::new(f.start.line, 0);
                moved = true;
                break;
            }
        }
        if !moved {
            return pos;
        }
    }
    pos
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn word_boundary_at(s: &str, byte_pos: usize) -> bool {
    match s.as_bytes().get(byte_pos) {
        Some(&b) => !is_word_byte(b),
        None => true,
    }
}

fn starts_with_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let bytes = s.as_bytes();
    if bytes.len() >= prefix.len() && bytes[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes()) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    haystack
        .as_bytes()
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

fn strip_keyword<'a>(text: &'a str, word: &str, hash: bool) -> Option<&'a str> {
    let mut i = 0;
    if hash {
        if text.as_bytes().first() != Some(&b'#') {
            return None;
        }
        i = 1;
    }
    let rest = starts_with_ci(text.get(i..)?, word)?;
    let end = i + word.len();
    if !word_boundary_at(text, end) {
        return None;
    }
    Some(rest)
}

fn parse_marker(line: &str, token_sets: &[CommentTokens]) -> Option<Marker> {
    for tokens in token_sets {
        if let Some(m) = parse_marker_with(line, *tokens) {
            return Some(m);
        }
    }
    None
}

fn parse_marker_with(line: &str, tokens: CommentTokens) -> Option<Marker> {
    if !contains_ci(line, "region") && !contains_ci(line, "editor-fold") {
        return None;
    }
    let text = line.trim();
    let body: &str = if strip_keyword(text, "region", true).is_some()
        || strip_keyword(text, "endregion", true).is_some()
    {
        text
    } else if let Some((open, close)) = tokens.block {
        if !text.starts_with(open) {
            return fallback_line_marker(text, tokens.line);
        }
        let after_open = text[open.len()..].trim_end();
        let Some(stripped) = after_open.strip_suffix(close) else {
            return None;
        };
        if open == "/*" {
            stripped.trim_start_matches('*')
        } else {
            stripped
        }
    } else {
        return fallback_line_marker(text, tokens.line);
    };

    marker_from_body(body.trim())
}

fn fallback_line_marker(text: &str, line_token: Option<&'static str>) -> Option<Marker> {
    let token = line_token?;
    let after = text.strip_prefix(token)?;
    let body = if token == "//" {
        after.trim_start_matches('/')
    } else if token == ";" {
        after.trim_start_matches(';')
    } else {
        after
    };
    marker_from_body(body.trim())
}

fn marker_from_body(body: &str) -> Option<Marker> {
    if body.is_empty() || body.contains('\r') || body.contains('\n') {
        return None;
    }
    if strip_keyword(body, "endregion", true).is_some()
        || strip_keyword(body, "endregion", false).is_some()
        || is_editor_fold_close(body)
    {
        return Some(Marker::End);
    }
    if let Some(rest) = starts_with_ci(body, "<editor-fold") {
        if word_boundary_at(body, "<editor-fold".len()) {
            if let Some(gt) = rest.find('>') {
                let name = find_desc(&rest[..gt]);
                return Some(Marker::Start(name));
            }
        }
    }
    if let Some(rest) = strip_keyword(body, "region", false).or_else(|| strip_keyword(body, "region", true)) {
        let name_part = rest.trim();
        let cleaned = if name_part.len() >= 2 && name_part.starts_with('"') && name_part.ends_with('"') {
            name_part[1..name_part.len() - 1].trim()
        } else {
            name_part
        };
        return Some(Marker::Start(cleaned.to_owned()));
    }
    None
}

fn is_editor_fold_close(body: &str) -> bool {
    starts_with_ci(body, "</editor-fold").is_some_and(|rest| rest.trim() == ">")
}

fn find_desc(attrs: &str) -> String {
    let bytes = attrs.as_bytes();
    for i in 0..bytes.len() {
        if i > 0 && is_word_byte(bytes[i - 1]) {
            continue;
        }
        let Some(after_desc) = attrs.get(i..).and_then(|s| starts_with_ci(s, "desc")) else {
            continue;
        };
        let mut rest = after_desc.as_bytes();
        while rest.first().is_some_and(|b| b.is_ascii_whitespace()) {
            rest = &rest[1..];
        }
        if rest.first() != Some(&b'=') {
            continue;
        }
        rest = &rest[1..];
        while rest.first().is_some_and(|b| b.is_ascii_whitespace()) {
            rest = &rest[1..];
        }
        if rest.first() != Some(&b'"') {
            continue;
        }
        let value_bytes = &rest[1..];
        if let Some(end) = value_bytes.iter().position(|&b| b == b'"') {
            let value_start = attrs.len() - rest.len() + 1;
            let value = &attrs[value_start..value_start + end];
            return value.trim().to_owned();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_slash_regions_and_fold_geometry() {
        let text = "class A {\n  //region First\n  void a() {}\n  //endregion\n}\n";
        let regions = find_regions(text, "java");
        assert_eq!(
            regions,
            vec![Region {
                name: "First".into(),
                start_line: 1,
                end_line: 3,
            }]
        );
        let ranges = fold_ranges(text, &regions);
        assert_eq!(ranges[0].start, Position::new(1, 2));
        assert_eq!(ranges[0].end, Position::new(3, 13));
        let carets = unfold_carets(text, &regions);
        assert_eq!(carets[0], Range::new(Position::new(1, 3), Position::new(1, 3)));
    }

    #[test]
    fn restore_selection_moves_hidden_carets_outside_folds() {
        let text = "  //region A\n  let a = 1;\n  //endregion\n  let keep = 2;\n";
        let regions = find_regions(text, "java");
        let folds = fold_ranges(text, &regions);
        let saved = [
            Range::new(Position::new(1, 6), Position::new(1, 6)),
            Range::new(Position::new(3, 2), Position::new(3, 2)),
        ];
        let adjusted = selections_outside_folds(&saved, &folds);
        assert_eq!(adjusted[0], Range::new(Position::new(0, 0), Position::new(0, 0)));
        for f in &folds {
            assert!(adjusted.iter().all(|r| !(f.start < r.end && r.end < f.end)));
        }
        assert_eq!(adjusted[1], saved[1]);
    }

    #[test]
    fn csharp_hash_region_and_case_insensitive() {
        let text = "#region Alpha\r\nint x;\r\n#endregion\r\n//REGION Beta\nint y;\n//ENDREGION\n";
        let regions = find_regions(text, "csharp");
        assert_eq!(regions.len(), 2);
        assert_eq!(regions[0].name, "Alpha");
        assert_eq!(regions[1].name, "Beta");
    }

    #[test]
    fn block_comments_and_javadoc_stars() {
        let text = "/* region A */\nint a;\n/* endregion */\n/** region Doc */\nint b;\n/** endregion */\n";
        let regions = find_regions(text, "java");
        assert_eq!(regions.len(), 2);
        assert_eq!(regions[0].name, "A");
        assert_eq!(regions[1].name, "Doc");
    }

    #[test]
    fn editor_fold_tags_and_desc_quotes() {
        let text = "// <editor-fold desc=\"My fold\">\nint a;\n// </editor-fold>\n// <editor-fold desc= \"spaced\" >\nint b;\n// </editor-fold>\n";
        let regions = find_regions(text, "java");
        assert_eq!(regions.len(), 2);
        assert_eq!(regions[0].name, "My fold");
        assert_eq!(regions[1].name, "spaced");
    }

    #[test]
    fn python_hash_and_multiline_ignores_strings() {
        let text = "# region P\nx = 1\n# endregion\ns = 'region fake'\n";
        let regions = find_regions(text, "python");
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].name, "P");
        assert_eq!(regions[0].start_line, 0);
    }

    #[test]
    fn nested_and_unmatched_regions() {
        let text = "//endregion\n//region outer\n//region inner\n//endregion\n//region unclosed\n";
        let regions = find_regions(text, "rust");
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].name, "inner");
        assert_eq!((regions[0].start_line, regions[0].end_line), (2, 3));
    }

    #[test]
    fn word_boundaries_and_extra_slashes() {
        assert!(find_regions("//regionFoo\n//endregion\n", "java").is_empty());
        let regions = find_regions("////region Extra\n//endregion\n", "java");
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].name, "Extra");
    }

    #[test]
    fn utf16_columns_count_emoji_as_two_units() {
        let text = "//region A\nx\n//endregion 😀\n";
        let regions = find_regions(text, "rust");
        let ranges = fold_ranges(text, &regions);
        assert_eq!(ranges[0].end.character, 11 + 1 + 2);
    }

    #[test]
    fn vue_html_comment_and_python_unknown_fallback() {
        let html = "<!-- region view -->\n<div/>\n<!-- endregion -->\n";
        assert_eq!(find_regions(html, "vue").len(), 1);
        assert_eq!(find_regions("#region A\n#endregion\n", "some-unknown").len(), 1);
    }

    #[test]
    fn vue_script_js_hash_regions_and_template_regions_both_match() {
        let text = "<template>\n  <!-- region tpl -->\n  <div />\n  <!-- endregion -->\n</template>\n<script setup lang=\"jsx\">\n// #region 筛选条件与列表查询\nconst a = 1\n// #endregion\n// #region 弹窗与操作\nconst b = 2\n// #endregion\n</script>\n";
        let regions = find_regions(text, "vue");
        assert_eq!(regions.len(), 3);
        assert_eq!(regions[0].name, "tpl");
        assert_eq!(regions[1].name, "筛选条件与列表查询");
        assert_eq!((regions[1].start_line, regions[1].end_line), (6, 8));
        assert_eq!(regions[2].name, "弹窗与操作");
    }
}
