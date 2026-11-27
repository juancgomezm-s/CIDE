use jc_app::{CommandId, PaneId, Workbench};
use jc_text::{encode, TextEncoding};

const ORIGINAL: &str = "PROCEDURE Test:\r\nMESSAGE \"niño { }\".\r\nEND PROCEDURE.\r\n";
const FORMATTED: &str = "PROCEDURE Test:\r\n    MESSAGE \"niño { }\".\r\nEND PROCEDURE.\r\n";

#[test]
fn auto_indent_preserves_encodings_bom_eols_shared_document_and_one_undo() {
    for encoding in [
        TextEncoding::Utf8,
        TextEncoding::Windows1252,
        TextEncoding::Iso8859_1,
        TextEncoding::Ibm850,
    ] {
        let mut b = Workbench::default();
        b.new_file("auto-indent.p", encoding);
        let bom = if encoding == TextEncoding::Utf8 {
            "\u{feff}"
        } else {
            ""
        };
        let before = format!("{bom}{ORIGINAL}");
        let after = format!("{bom}{FORMATTED}");
        b.insert_text(&before).unwrap();
        let caret = b.active_editor().unwrap().cursor;
        let id = b.active_document().unwrap().id;
        b.split_editor_right();
        b.execute(CommandId::EditAutoIndent).unwrap();
        assert_eq!(b.active_bytes().unwrap(), encode(&after, encoding).unwrap());
        assert_eq!(b.active_document().unwrap().id, id);
        let revision = b.active_document().unwrap().session.document().revision();
        b.execute(CommandId::EditAutoIndent).unwrap();
        assert_eq!(
            b.active_document().unwrap().session.document().revision(),
            revision
        );
        b.focus_editor_pane(PaneId::Secondary);
        assert_eq!(b.active_bytes().unwrap(), encode(&after, encoding).unwrap());
        b.focus_editor_pane(PaneId::Primary);
        b.undo().unwrap();
        assert_eq!(
            b.active_bytes().unwrap(),
            encode(&before, encoding).unwrap()
        );
        assert_eq!(b.active_editor().unwrap().cursor, caret);
        b.redo().unwrap();
        assert_eq!(b.active_bytes().unwrap(), encode(&after, encoding).unwrap());
    }
}

#[test]
fn auto_indent_selection_uses_full_context_and_restores_oriented_selection() {
    let mut b = Workbench::default();
    b.new_file("selection.ts", TextEncoding::Utf8);
    let original = "function run() {\nfirst();\nsecond();\n}\n";
    b.insert_text(original).unwrap();
    let first = original.find("first").unwrap();
    let second = original.find("second").unwrap();
    b.set_linear_selection_bytes(second, first).unwrap();
    b.execute(CommandId::EditAutoIndent).unwrap();
    assert_eq!(
        b.active_bytes().unwrap(),
        b"function run() {\n    first();\nsecond();\n}\n"
    );
    b.undo().unwrap();
    assert_eq!(b.active_bytes().unwrap(), original.as_bytes());
    assert_eq!(b.active_editor().unwrap().cursor, first);
    assert_eq!(b.active_editor().unwrap().anchor, Some(second));
}

#[test]
fn auto_indent_rejects_deep_sources_and_rectangles_without_partial_edits() {
    let mut b = Workbench::default();
    b.new_file("deep.rs", TextEncoding::Utf8);
    let original = "{\n".repeat(129);
    b.insert_text(&original).unwrap();
    let revision = b.active_document().unwrap().session.document().revision();
    assert!(b.auto_indent().is_err());
    assert_eq!(b.active_bytes().unwrap(), original.as_bytes());
    assert_eq!(
        b.active_document().unwrap().session.document().revision(),
        revision
    );
    b.start_rectangle().unwrap();
    assert!(b.auto_indent().is_err());
    assert_eq!(b.active_bytes().unwrap(), original.as_bytes());
}
