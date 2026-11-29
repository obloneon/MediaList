use std::env;
use std::fs;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use media_list_core::text::Text;

const EDITOR_ENV_VARS: &[&str] = &["VISUAL", "EDITOR"];
const DEFAULT_EDITORS: &[&str] = &["vi", "nano", "vim", "nvim"];

fn get_editor(override_command: Option<&str>) -> String {
    if let Some(command) = override_command
        && !command.trim().is_empty()
    {
        return command.to_string();
    }
    for var in EDITOR_ENV_VARS {
        if let Ok(editor) = env::var(var)
            && !editor.is_empty()
        {
            return editor;
        }
    }
    for editor in DEFAULT_EDITORS {
        if which::which(editor).is_ok() {
            return editor.to_string();
        }
    }
    DEFAULT_EDITORS[0].to_string()
}

fn is_interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

fn build_template(
    title: &str,
    media_type: &str,
    status: &str,
    template: &str,
    text: &Text,
) -> String {
    let mut content = String::new();
    content.push_str(&format!(
        "# {}\n",
        text.message_with_args("editor-note-for", &[("title", title), ("type", media_type)])
    ));
    content.push_str(&format!(
        "# {}: {}\n",
        text.message("editor-status"),
        status
    ));
    content.push_str("# \n");
    for line in template.lines() {
        content.push_str(&format!("# {line}\n"));
    }
    content.push_str("# \n");
    content.push_str(&format!("# {}\n", text.message("editor-write-below")));
    content.push_str(&format!("# {}\n", text.message("editor-lines-ignored")));
    content.push_str("# \n");
    content
}

fn extract_note(content: &str) -> Option<String> {
    let mut in_user_section = false;
    let mut note_lines = Vec::new();

    for line in content.lines() {
        if line.starts_with('#') && line.contains("---") {
            in_user_section = true;
            continue;
        }
        if in_user_section && !line.starts_with('#') {
            note_lines.push(line);
        }
    }

    let note = note_lines.join("\n").trim_end().to_string();
    if note.is_empty() { None } else { Some(note) }
}

/// Editor note params.
pub struct EditorNoteParams {
    /// Title.
    pub title: String,
    /// Media type.
    pub media_type: String,
    /// Status.
    pub status: String,
    /// Template.
    pub template: String,
    /// Existing note.
    pub existing_note: Option<String>,
    /// Editor command.
    pub editor_command: Option<String>,
    /// Text.
    pub text: Text,
}

/// Open editor for note.
pub fn open_editor_for_note(params: EditorNoteParams) -> Result<Option<String>, String> {
    // If not in an interactive terminal, return error so caller can fall back
    if !is_interactive() {
        return Err("Not in an interactive terminal".to_string());
    }

    let editor = get_editor(params.editor_command.as_deref());
    let mut initial_content = build_template(
        &params.title,
        &params.media_type,
        &params.status,
        &params.template,
        &params.text,
    );

    if let Some(note) = params.existing_note {
        initial_content.push_str(&note);
        if !note.ends_with('\n') {
            initial_content.push('\n');
        }
    }

    // Write the temp file under $HOME (not /tmp) so sandboxed editors such as
    // Flatpak VSCodium can access it.
    let base = env::var_os("HOME").map_or_else(env::temp_dir, PathBuf::from);
    let dir = base.join(".cache").join("media_list");
    fs::create_dir_all(&dir).map_err(|error| format!("Failed to create cache dir: {error}"))?;
    let mut temp_file = tempfile::NamedTempFile::new_in(&dir)
        .map_err(|error| format!("Failed to create temp file: {error}"))?;
    temp_file
        .write_all(initial_content.as_bytes())
        .map_err(|error| format!("Failed to write temp file: {error}"))?;
    temp_file
        .flush()
        .map_err(|error| format!("Failed to flush temp file: {error}"))?;
    let temp_path = temp_file.path().to_path_buf();

    let mut parts = editor.split_whitespace();
    let program = parts.next().unwrap_or("vi");
    let mut command = Command::new(program);
    command.args(parts).arg(&temp_path);
    let status = command
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();

    // If editor fails to launch (e.g., no TTY available), fall back
    let exit_status = match status {
        Ok(exit_status) => exit_status,
        Err(e) => {
            return Err(format!("Failed to launch editor: {e}"));
        }
    };

    if !exit_status.success() {
        return Err(format!("Editor exited with status: {exit_status}"));
    }

    let content = std::fs::read_to_string(&temp_path)
        .map_err(|error| format!("Failed to read temp file: {error}"))?;
    Ok(extract_note(&content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_note_empty() {
        let content = "# Note for \"Test\" (Film)\n# Status: Planned\n# \n# Concept: ...\n# \n# --- Write your note below this line ---\n# Lines starting with # are ignored\n# \n";
        assert_eq!(extract_note(content), None);
    }

    #[test]
    fn test_extract_note_with_content() {
        let content = "# Note for \"Test\" (Film)\n# Status: Planned\n# \n# Concept: ...\n# \n# --- Write your note below this line ---\n# Lines starting with # are ignored\n# \nMy note line 1\nMy note line 2\n";
        assert_eq!(
            extract_note(content),
            Some("My note line 1\nMy note line 2".to_string())
        );
    }

    #[test]
    fn test_extract_note_with_comment_lines_in_user_section() {
        let content = "# Note for \"Test\" (Film)\n# Status: Planned\n# \n# Concept: ...\n# \n# --- Write your note below this line ---\n# Lines starting with # are ignored\n# \nMy note line 1\n# This is a comment in user section\nMy note line 2\n";
        assert_eq!(
            extract_note(content),
            Some("My note line 1\nMy note line 2".to_string())
        );
    }

    #[test]
    fn test_extract_note_preserves_whitespace() {
        let content = "# Note for \"Test\" (Film)\n# Status: Planned\n# \n# Concept: ...\n# \n# --- Write your note below this line ---\n# Lines starting with # are ignored\n# \n  Indented line\n\nEmpty line above\n";
        assert_eq!(
            extract_note(content),
            Some("  Indented line\n\nEmpty line above".to_string())
        );
    }

    #[test]
    fn test_build_template() {
        let template = "Concept: Test\nComposition: Test";
        let text = Text::new("en-US");
        let result = build_template("Test Title", "Film", "Planned", template, &text);
        assert!(result.contains("Test Title"));
        assert!(result.contains("Film"));
        assert!(result.contains("Planned"));
        assert!(result.contains("Concept: Test"));
        assert!(result.contains("Composition: Test"));
        assert!(result.contains("--- Write your note below this line ---"));
    }
}
