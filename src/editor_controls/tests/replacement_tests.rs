use super::support::EditorTest;
use crate::{
    contracts::{UiCommand, UiNodeId},
    editor_controls::ReplaceRequest,
};
use ratatui::layout::Rect;

fn setup() -> (EditorTest, ReplaceRequest) {
    let mut app=EditorTest::with_source("owner=editor.create_text('Owner',{region='bottom'}); editor.create_editor({region='center'})").unwrap();
    let rectangles = app
        .layout_engine
        .compute(&app.ui_tree, Rect::new(0, 0, 40, 6));
    app.handle_editor_paste("aa aa", &rectangles);
    let doc = app.controls.editors[&UiNodeId(2)].view.document_id();
    let version = app.workspace.document(doc).unwrap().version();
    (
        app,
        ReplaceRequest {
            token: 0,
            owner: UiNodeId(1),
            view: UiNodeId(2),
            document_id: doc,
            version,
            query: "aa".into(),
            replacement: "b".into(),
            match_case: true,
            range: None,
        },
    )
}

#[test]
fn replacement_rejects_stale_versions_bindings_invalid_ranges_and_removed_ui_before_mutation() {
    for invalid in ["version", "view", "owner", "range", "hidden", "document"] {
        let (mut app, mut request) = setup();
        let original = request.document_id;
        match invalid {
            "version" => request.version -= 1,
            "view" => request.view = UiNodeId(1),
            "owner" => request.owner = UiNodeId(u64::MAX),
            "range" => request.range = Some(1..3),
            "hidden" => app
                .ui_tree
                .apply(UiCommand::SetVisible {
                    id: request.view,
                    visible: false,
                })
                .unwrap(),
            "document" => {
                request.document_id = app.workspace.create_document_with_text("aa aa");
                request.version = 0;
            }
            _ => unreachable!(),
        }
        assert!(
            app.controls
                .replace_matches(&request, &mut app.workspace, &app.ui_tree)
                .is_err(),
            "{invalid}"
        );
        assert_eq!(
            app.workspace.document(original).unwrap().text().join("\n"),
            "aa aa",
            "{invalid}"
        );
        assert_eq!(app.workspace.document(original).unwrap().version(), 1);
    }
}

#[test]
fn replacements_do_not_reprocess_inserted_matches_and_noops_do_not_pollute_history() {
    let (mut app, mut request) = setup();
    request.replacement = "aaa".into();
    let result = app
        .controls
        .replace_matches(&request, &mut app.workspace, &app.ui_tree)
        .unwrap();
    assert_eq!(result.count, 2);
    assert_eq!(
        app.workspace
            .document(request.document_id)
            .unwrap()
            .text()
            .join("\n"),
        "aaa aaa"
    );
    app.workspace
        .document_mut(request.document_id)
        .unwrap()
        .transaction_undo()
        .unwrap();
    request.version = app
        .workspace
        .document(request.document_id)
        .unwrap()
        .version();
    request.replacement = "aa".into();
    let result = app
        .controls
        .replace_matches(&request, &mut app.workspace, &app.ui_tree)
        .unwrap();
    assert_eq!(result.version, request.version);
    app.workspace
        .document_mut(request.document_id)
        .unwrap()
        .transaction_undo()
        .unwrap();
    assert_eq!(
        app.workspace
            .document(request.document_id)
            .unwrap()
            .char_count(),
        0
    );
}

#[test]
fn generated_documents_reject_replacement_and_missing_matches_keep_version_unchanged() {
    let (mut app, mut request) = setup();
    request.query = "absent".into();
    let result = app
        .controls
        .replace_matches(&request, &mut app.workspace, &app.ui_tree)
        .unwrap();
    assert_eq!((result.count, result.version), (0, request.version));
    let generated = app.workspace.create_generated_document();
    app.workspace
        .document_mut(generated)
        .unwrap()
        .replace_generated_text("aa aa")
        .unwrap();
    app.ui_tree
        .apply(UiCommand::SetContent {
            id: request.view,
            content: crate::contracts::UiContent::Editor {
                document_id: Some(generated),
            },
        })
        .unwrap();
    app.sync_editor_controls();
    request.document_id = generated;
    request.version = app.workspace.document(generated).unwrap().version();
    request.query = "aa".into();
    let error = app
        .controls
        .replace_matches(&request, &mut app.workspace, &app.ui_tree)
        .err()
        .unwrap();
    assert_eq!(error.to_string(), "Document is read-only");
    assert_eq!(
        app.workspace.document(generated).unwrap().text().join("\n"),
        "aa aa"
    );
}
