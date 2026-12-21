use crate::contracts::{
    UiColor, UiCommand, UiContent, UiLayout, UiNode, UiNodeId, UiParent, UiRegion, UiSize, UiStyle,
};
use crate::tui::ui_tree::c_ui_tree::UiTree;
use crate::tui::ui_tree::e_ui_tree_error::UiTreeError;

// Mouse, button, and rendering test fixture. Runtime UI is created by Lua.
pub(super) fn create_initial_ui() -> Result<UiTree, UiTreeError> {
    let mut tree = UiTree::new();
    let bottom_row = UiNodeId(1);

    tree.apply(UiCommand::Create {
        parent: UiParent::Region(UiRegion::Bottom),
        node: UiNode {
            z_index: 0,
            id: bottom_row,
            layout: UiLayout {
                position: Default::default(),
                width: UiSize::Fill,
                height: UiSize::Cells(1),
                gap: 2,
            },
            style: UiStyle {
                foreground: Some(UiColor::Rgb(245, 245, 245)),
                background: Some(UiColor::Rgb(30, 80, 150)),
                bold: false,
                ..UiStyle::default()
            },
            visible: true,
            content: UiContent::Row,
        },
    })?;

    for (id, content) in [
        (
            UiNodeId(2),
            UiContent::Text {
                text: "Esc — выход".to_owned(),
                wrap: false,
            },
        ),
        (
            UiNodeId(3),
            UiContent::Button {
                action: "settings.open".to_owned(),
            },
        ),
    ] {
        tree.apply(UiCommand::Create {
            parent: UiParent::Node(bottom_row),
            node: UiNode {
                z_index: 0,
                id,
                layout: UiLayout::default(),
                style: if id == UiNodeId(3) {
                    UiStyle {
                        foreground: Some(UiColor::Rgb(20, 20, 20)),
                        background: Some(UiColor::Rgb(220, 170, 40)),
                        bold: true,
                        ..UiStyle::default()
                    }
                } else {
                    UiStyle::default()
                },
                visible: true,
                content,
            },
        })?;
    }

    tree.apply(UiCommand::Create {
        parent: UiParent::Region(UiRegion::Center),
        node: UiNode {
            z_index: 0,
            id: UiNodeId(4),
            layout: UiLayout { position: Default::default(), width: UiSize::Fill, height: UiSize::Fill, gap: 0 },
            style: UiStyle {
                foreground: Some(UiColor::Rgb(230, 235, 245)),
                background: Some(UiColor::Rgb(24, 28, 36)),
                bold: false,
            ..UiStyle::default()
},
            visible: true,
            content: UiContent::Text {
                text: "Центральная область\n\nИнтерфейс работает.\n\nИзмени размер окна для проверки раскладки.\nНажми Esc для выхода.".to_owned(),
                wrap: true,
            },
        },
    })?;

    tree.apply(UiCommand::Create {
        parent: UiParent::Region(UiRegion::Top),
        node: UiNode {
            z_index: 0,
            id: UiNodeId(5),
            layout: UiLayout {
                position: Default::default(),
                width: UiSize::Fill,
                height: UiSize::Cells(2),
                gap: 0,
            },
            style: UiStyle {
                foreground: Some(UiColor::Rgb(255, 255, 255)),
                background: Some(UiColor::Rgb(30, 80, 150)),
                bold: true,
                ..UiStyle::default()
            },
            visible: true,
            content: UiContent::Text {
                text: "NOTEPAD2 — проверка интерфейса".to_owned(),
                wrap: false,
            },
        },
    })?;

    tree.apply(UiCommand::Create {
        parent: UiParent::Region(UiRegion::Left),
        node: UiNode {
            z_index: 0,
            id: UiNodeId(6),
            layout: UiLayout {
                position: Default::default(),
                width: UiSize::Cells(20),
                height: UiSize::Fill,
                gap: 0,
            },
            style: UiStyle {
                foreground: Some(UiColor::Rgb(210, 220, 235)),
                background: Some(UiColor::Rgb(36, 44, 58)),
                bold: false,
                ..UiStyle::default()
            },
            visible: true,
            content: UiContent::Text {
                text: "Панель слева\n\nДокументы\nПлагины\nНастройки".to_owned(),
                wrap: false,
            },
        },
    })?;

    tree.apply(UiCommand::Create {
        parent: UiParent::Node(UiNodeId(3)),
        node: UiNode {
            z_index: 0,
            id: UiNodeId(7),
            layout: UiLayout::default(),
            style: UiStyle {
                bold: true,
                ..UiStyle::default()
            },
            visible: true,
            content: UiContent::Text {
                text: "[Настройки]".to_owned(),
                wrap: false,
            },
        },
    })?;
    Ok(tree)
}
