use super::*;
fn format(id: &str, text: &str) -> String {
    let profile = crate::by_id(id).unwrap();
    let edits = plan(profile, text.as_bytes(), None).unwrap();
    let mut bytes = text.as_bytes().to_vec();
    for edit in edits.into_iter().rev() {
        bytes.splice(edit.range, vec![b' '; edit.spaces]);
    }
    String::from_utf8(bytes).unwrap()
}
#[test]
fn every_supported_profile_has_an_idempotent_leading_whitespace_policy() {
    let cases = [
        (
            "abl",
            "PROCEDURE Test:\nMESSAGE \"hola\".\nEND PROCEDURE.\n",
            "PROCEDURE Test:\n    MESSAGE \"hola\".\nEND PROCEDURE.\n",
        ),
        (
            "csharp",
            "class Test {\nvoid Run() {\nRunOther();\n}\n}\n",
            "class Test {\n    void Run() {\n        RunOther();\n    }\n}\n",
        ),
        (
            "php",
            "<?php\nfunction run() {\necho 'hola';\n}\n",
            "<?php\nfunction run() {\n    echo 'hola';\n}\n",
        ),
        (
            "java",
            "class Test {\nvoid run() {\nreturn;\n}\n}\n",
            "class Test {\n    void run() {\n        return;\n    }\n}\n",
        ),
        (
            "rust",
            "fn test() {\nlet value = 123;\n}\n",
            "fn test() {\n    let value = 123;\n}\n",
        ),
        (
            "javascript",
            "function run() {\nreturn 123;\n}\n",
            "function run() {\n    return 123;\n}\n",
        ),
        (
            "typescript",
            "function run(): number {\nreturn 123;\n}\n",
            "function run(): number {\n    return 123;\n}\n",
        ),
        (
            "python",
            "def run():\n  if True:\n    return 123\n  return 0\n",
            "def run():\n    if True:\n        return 123\n    return 0\n",
        ),
        (
            "html",
            "<main>\n<div>\n<input>\n</div>\n</main>\n",
            "<main>\n    <div>\n        <input>\n    </div>\n</main>\n",
        ),
        (
            "css",
            "main {\ncolor: red;\n}\n",
            "main {\n    color: red;\n}\n",
        ),
        (
            "sql",
            "BEGIN\nSELECT\nid,\nname\nFROM\ncustomer;\nEND;\n",
            "BEGIN\n    SELECT\n        id,\n        name\n    FROM\n        customer;\nEND;\n",
        ),
        (
            "xml",
            "<root>\n<item>\n<value />\n</item>\n</root>\n",
            "<root>\n    <item>\n        <value />\n    </item>\n</root>\n",
        ),
        (
            "json",
            "{\n\"value\": [\n123\n]\n}\n",
            "{\n    \"value\": [\n        123\n    ]\n}\n",
        ),
        (
            "jsonc",
            "{\n// comment\n\"value\": 123\n}\n",
            "{\n    // comment\n    \"value\": 123\n}\n",
        ),
        (
            "markdown",
            "# Title\n- first\n\t- child\n",
            "# Title\n- first\n\t- child\n",
        ),
        (
            "toml",
            "[test]\nvalues = [\n1,\n2,\n]\n",
            "[test]\nvalues = [\n    1,\n    2,\n]\n",
        ),
        (
            "yaml",
            "root:\n  child:\n    value: 123\n",
            "root:\n  child:\n    value: 123\n",
        ),
        (
            "powershell",
            "function Test {\nWrite-Output 'ok'\n}\n",
            "function Test {\n    Write-Output 'ok'\n}\n",
        ),
        (
            "shell",
            "if true; then\necho 'ok'\nelse\necho 'no'\nfi\n",
            "if true; then\n    echo 'ok'\nelse\n    echo 'no'\nfi\n",
        ),
        ("text", "\ttext\n", "    text\n"),
    ];
    assert_eq!(cases.len(), crate::PROFILES.len());
    for (id, source, expected) in cases {
        let formatted = format(id, source);
        assert_eq!(formatted, expected, "{id}");
        assert_eq!(format(id, &formatted), formatted, "idempotence {id}");
    }
}
#[test]
fn literals_comments_includes_regex_and_raw_text_are_not_reindented() {
    for (id, source, expected) in [
        ("rust", "fn test() {\nlet s = r##\"{\n  raw }\nend\"##;\nlet x = 1;\n}\n", "fn test() {\n    let s = r##\"{\n  raw }\nend\"##;\n    let x = 1;\n}\n"),
        ("javascript", "function test() {\nconst s = \x60{\n raw }\n\x60;\nconst re = /[{}]/;\n}\n", "function test() {\n    const s = \x60{\n raw }\n\x60;\n    const re = /[{}]/;\n}\n"),
        ("abl", "PROCEDURE Test:\n{inc/file.i &value=\"}\"}\n/* {\n    raw comment }\n*/\nMESSAGE \"}\".\nEND.\n", "PROCEDURE Test:\n    {inc/file.i &value=\"}\"}\n    /* {\n    raw comment }\n*/\n    MESSAGE \"}\".\nEND.\n"),
        ("shell", "if true; then\ncat <<EOF\n  exact value {\nEOF\necho ok\nfi\n", "if true; then\n    cat <<EOF\n  exact value {\nEOF\n    echo ok\nfi\n"),
        ("sql", "BEGIN\nSELECT $$\n literal {\n$$;\nEND;\n", "BEGIN\n    SELECT $$\n literal {\n$$;\nEND;\n"),
        ("html", "<main>\n<pre>\n  exact value\n</pre>\n</main>\n", "<main>\n    <pre>\n  exact value\n</pre>\n</main>\n"),
        ("python", "def run():\n  value = \"\"\"first\n  literal\nlast\"\"\"\n  return value\n", "def run():\n    value = \"\"\"first\n  literal\nlast\"\"\"\n    return value\n"),
        ("yaml", "root:\n  body: |\n    keep these spaces\n  enabled: true\n", "root:\n  body: |\n    keep these spaces\n  enabled: true\n"),
        ("yaml", "root:\n  body: |\n    \tkeep literal tab\n  enabled: true\n", "root:\n  body: |\n    \tkeep literal tab\n  enabled: true\n"),
        ("markdown", "\x60\x60\x60python\n\tprint('keep tab')\n\x60\x60\x60\n", "\x60\x60\x60python\n\tprint('keep tab')\n\x60\x60\x60\n"),
    ] {
        assert_eq!(format(id, source), expected, "{id}");
    }
}
#[test]
fn abl_continuations_labels_and_single_statement_control_bodies() {
    let source = "PROCEDURE Test:\nDEFINE TEMP-TABLE tt NO-UNDO\nFIELD id AS INTEGER.\nLoop:\nDO i = 1 TO 3:\nIF TRUE THEN\nMESSAGE i.\nEND.\nEND.\n";
    let expected = "PROCEDURE Test:\n    DEFINE TEMP-TABLE tt NO-UNDO\n        FIELD id AS INTEGER.\n    Loop:\n    DO i = 1 TO 3:\n        IF TRUE THEN\n            MESSAGE i.\n    END.\nEND.\n";
    assert_eq!(format("abl", source), expected);
    assert_eq!(
        format("java", "void run()\n{\nif (true)\nrunOther();\n}\n"),
        "void run()\n{\n    if (true)\n        runOther();\n}\n"
    );
}
#[test]
fn selection_uses_enclosing_context_without_changing_other_lines_and_limits_are_atomic() {
    let source = b"{\r\none();\r\ntwo();\r\n}\r\n";
    let edits = plan(crate::by_id("rust").unwrap(), source, Some(3..11)).unwrap();
    assert_eq!(
        edits,
        vec![IndentEdit {
            range: 3..3,
            spaces: 4
        }]
    );
    let deep = "{\n".repeat(MAX_DEPTH + 1);
    assert!(plan(crate::by_id("rust").unwrap(), deep.as_bytes(), None).is_err());
    assert!(plan(
        crate::by_id("text").unwrap(),
        &vec![b'a'; MAX_SOURCE + 1],
        None
    )
    .is_err());
}
