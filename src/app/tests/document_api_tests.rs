use super::new_document_tests::{edit, pump, temporary, with_tabs};
use super::tab_overflow_tests::run;
use crate::{app::App, contracts::UiContent, platform::FileDialogChoice};

#[test]
fn watchers_report_initial_changed_path_and_closed_documents_and_reads_are_consistent() {
    let path = temporary("document-api.lua");
    let (mut app, _, doc, _) = with_tabs(vec![FileDialogChoice::Selected(path.clone())]);
    app.plugins_system.execute_test_script(r#"
        events={}
        owner=editor.create_text('Observer',{region='bottom'})
        editor.documents.watch(owner,function(event)
            events[#events+1]=event
            if event.kind ~= 'closed' then
                editor.documents.read(owner,event.document_id,function(snapshot,error)
                    assert(not error)
                    assert(snapshot.document_id==event.document_id and snapshot.version==event.version)
                    last_snapshot=snapshot
                end)
            end
        end)
    "#).unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script(
            "assert(#events==1 and events[1].kind=='opened' and last_snapshot.text=='')",
        )
        .unwrap();
    edit(&mut app, "local имя = '🦀'");
    pump(&mut app);
    app.plugins_system.execute_test_script("assert(#events==2 and events[2].kind=='changed' and last_snapshot.text==\"local имя = '🦀'\")").unwrap();
    run(&mut app, "file.save");
    app.plugins_system.execute_test_script("assert(#events==3 and events[3].kind=='path_changed' and events[3].path:match('%.lua$'))").unwrap();
    app.workspace.close_document(doc);
    app.sync_ui_controls();
    pump(&mut app);
    app.plugins_system.execute_test_script("assert(#events==4 and events[4].kind=='closed'); editor.documents.read(owner, events[4].document_id, function(snapshot,error) assert(snapshot==nil and error); missing=true end)").unwrap();
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(missing); editor.documents.watch(owner,nil)")
        .unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn removing_owner_or_failing_container_discards_watchers_reads_and_decorations() {
    let mut app = App::with_source(
        r#"
        calls=0
        assert(not pcall(function()
            editor.row({region='bottom'},function(owner)
                editor.documents.watch(owner,function() calls=calls+1 end)
                editor.documents.read(owner,1,function() calls=calls+1 end)
                editor.set_text_decorations(owner,1,0,{})
                error('rollback')
            end)
        end))
        owner=editor.create_text('Observer',{region='bottom'})
        view=editor.create_editor({region='center',width='fill',height='fill'})
        editor.documents.watch(owner,function(event)
            editor.documents.read(owner,event.document_id,function() calls=calls+1 end)
            editor.remove(owner)
        end)
    "#,
    )
    .unwrap();
    pump(&mut app);
    // The first read callback is delivered before applying the queued owner removal.
    app.plugins_system
        .execute_test_script("assert(calls==1)")
        .unwrap();
    edit(&mut app, "No observer");
    pump(&mut app);
    app.plugins_system
        .execute_test_script("assert(calls==1)")
        .unwrap();
    assert_eq!(
        app.ui_tree
            .nodes()
            .filter(|node| matches!(node.content, UiContent::Editor { .. }))
            .count(),
        1
    );
}
