use super::{TextReplacement, Workbench, WorkbenchError};
use jc_files::FileError;

impl Workbench {
    /// Plan using the complete lexical context, publish only selected lines.
    /// Reuse the shared revision-checked batch and selection-aware undo path.
    pub fn auto_indent(&mut self) -> Result<(), WorkbenchError> {
        self.require_linear_selection()?;
        let document = self.active_document().ok_or(WorkbenchError::NoDocument)?;
        if document.session.encoding().is_none() {
            return Err(FileError::EncodingRequired.into());
        }
        if document.session.document().is_paged()
            || document.session.document().len() > jc_languages::indentation::MAX_SOURCE
        {
            return Err(WorkbenchError::LineCommand(
                "Autoindentar requiere un documento residente de hasta 8 MiB; no se modificó el archivo".into(),
            ));
        }
        let id = document.id;
        let revision = document.session.document().revision();
        let profile = jc_languages::detect(&document.session.path().to_string_lossy());
        let selection = self.active_editor().and_then(|editor| editor.selection());
        let bytes = document
            .session
            .document()
            .read_range(0..document.session.document().len())
            .map_err(FileError::from)?;
        let plan = jc_languages::indentation::plan(profile, &bytes, selection)
            .map_err(|message| WorkbenchError::LineCommand(message.into()))?;
        if plan.is_empty() {
            return Ok(());
        }
        self.apply_text_edits(
            id,
            revision,
            plan.into_iter()
                .map(|edit| TextReplacement {
                    range: edit.range,
                    text: " ".repeat(edit.spaces),
                })
                .collect(),
        )
    }
}
