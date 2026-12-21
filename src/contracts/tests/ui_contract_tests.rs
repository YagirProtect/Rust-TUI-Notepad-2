use crate::contracts::{
    UiColor, UiCommand, UiContent, UiEvent, UiLayout, UiNode, UiNodeId, UiParent, UiRegion, UiSize,
    UiStyle,
};
use std::sync::mpsc;
use std::thread;

#[test]
fn public_contracts_support_command_and_event_queues_between_threads() {
    // Compile-time requirements for sharing the protocol across components.
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<UiCommand>();
    assert_send_sync::<UiEvent>();

    let (command_sender, command_receiver) = mpsc::channel::<UiCommand>();
    let (event_sender, event_receiver) = mpsc::channel::<UiEvent>();
    let worker = thread::spawn(move || {
        let command = command_receiver.recv().unwrap();
        let UiCommand::Create { parent, node } = command else {
            panic!("Expected a create command");
        };
        assert_eq!(parent, UiParent::Node(UiNodeId(1)));
        assert_eq!(node.layout.width, UiSize::Auto);
        let UiContent::Button { action } = node.content else {
            panic!("Expected button content");
        };
        event_sender
            .send(UiEvent::ActionInvoked {
                id: node.id,
                action,
            })
            .unwrap();
    });

    command_sender
        .send(UiCommand::Create {
            parent: UiParent::Node(UiNodeId(1)),
            node: UiNode {
                z_index: 0,
                id: UiNodeId(2),
                layout: UiLayout::default(),
                style: UiStyle::default(),
                visible: true,
                content: UiContent::Button {
                    action: "status.settings".to_owned(),
                },
            },
        })
        .unwrap();

    worker.join().unwrap();
    assert_eq!(
        event_receiver.recv().unwrap(),
        UiEvent::ActionInvoked {
            id: UiNodeId(2),
            action: "status.settings".to_owned(),
        }
    );
}

#[test]
fn plugin_can_send_status_creation_updates_and_cleanup_without_ui_input() {
    let (sender, receiver) = mpsc::channel::<UiCommand>();
    let id = UiNodeId(10);
    let producer = thread::spawn(move || {
        sender
            .send(UiCommand::Create {
                parent: UiParent::Region(UiRegion::Bottom),
                node: UiNode {
                    z_index: 0,
                    id,
                    layout: UiLayout {
                        position: Default::default(),
                        width: UiSize::Fill,
                        height: UiSize::Cells(1),
                        gap: 0,
                    },
                    style: UiStyle {
                        foreground: Some(UiColor::Indexed(3)),
                        background: Some(UiColor::Default),
                        bold: false,
                        ..UiStyle::default()
                    },
                    visible: true,
                    content: UiContent::Text {
                        text: "12:00:00".to_owned(),
                        wrap: false,
                    },
                },
            })
            .unwrap();
        for text in ["12:00:01", "12:00:02"] {
            sender
                .send(UiCommand::SetContent {
                    id,
                    content: UiContent::Text {
                        text: text.to_owned(),
                        wrap: false,
                    },
                })
                .unwrap();
        }
        sender.send(UiCommand::Remove { id }).unwrap();
    });

    producer.join().unwrap();
    let commands: Vec<UiCommand> = receiver.into_iter().collect();
    assert_eq!(commands.len(), 4);
    assert!(matches!(
        &commands[0],
        UiCommand::Create {
            parent: UiParent::Region(UiRegion::Bottom),
            ..
        }
    ));
    assert_eq!(
        &commands[1..],
        &[
            UiCommand::SetContent {
                id,
                content: UiContent::Text {
                    text: "12:00:01".to_owned(),
                    wrap: false
                },
            },
            UiCommand::SetContent {
                id,
                content: UiContent::Text {
                    text: "12:00:02".to_owned(),
                    wrap: false
                },
            },
            UiCommand::Remove { id },
        ]
    );
}
