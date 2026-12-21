use crate::contracts::{
    UiColor, UiHorizontalAlign, UiLayout, UiNodeId, UiParent, UiRegion, UiSize, UiStyle,
    UiVerticalAlign,
};

pub(super) fn layout(options: Option<&mlua::Table>) -> mlua::Result<UiLayout> {
    Ok(UiLayout {
        position: position(options)?,
        width: size(options, "width", UiSize::Fill)?,
        height: size(options, "height", UiSize::Cells(1))?,
        gap: match options {
            Some(options) => options.get::<Option<u16>>("gap")?.unwrap_or(0),
            None => 0,
        },
    })
}

pub(super) fn z_index(options: Option<&mlua::Table>) -> mlua::Result<i32> {
    Ok(match options {
        Some(options) => options.get::<Option<i32>>("z_index")?.unwrap_or(0),
        None => 0,
    })
}

pub(super) fn position(
    options: Option<&mlua::Table>,
) -> mlua::Result<crate::contracts::UiPosition> {
    use crate::contracts::{UiPlacement, UiPosition};
    let Some(options) = options else {
        return Ok(UiPosition::Flow);
    };
    let position = options.get::<Option<mlua::Table>>("position")?;
    let anchor = options.get::<Option<u64>>("anchor")?;
    if position.is_some() && anchor.is_some() {
        return Err(mlua::Error::external(
            "Specify position or anchor, not both",
        ));
    }
    if let Some(target) = anchor {
        let placement = match options
            .get::<Option<String>>("placement")?
            .as_deref()
            .unwrap_or("below_start")
        {
            "below_start" => UiPlacement::BelowStart,
            "above_start" => UiPlacement::AboveStart,
            _ => return Err(mlua::Error::external("Unknown anchor placement")),
        };
        return Ok(UiPosition::Anchored {
            target: UiNodeId(target),
            placement,
        });
    }
    match position {
        Some(position) => Ok(UiPosition::Absolute {
            x: position.get("x")?,
            y: position.get("y")?,
        }),
        None => Ok(UiPosition::Flow),
    }
}

fn size(options: Option<&mlua::Table>, key: &str, default: UiSize) -> mlua::Result<UiSize> {
    let value = match options {
        Some(options) => options.get::<mlua::Value>(key)?,
        None => mlua::Value::Nil,
    };
    match value {
        mlua::Value::Nil => Ok(default),
        mlua::Value::Integer(value) => u16::try_from(value)
            .map(UiSize::Cells)
            .map_err(|_| mlua::Error::external(format!("{key} must be between 0 and 65535"))),
        mlua::Value::String(value) => match value.to_str()?.as_ref() {
            "auto" => Ok(UiSize::Auto),
            "fill" => Ok(UiSize::Fill),
            _ => Err(mlua::Error::external(format!(
                "{key} must be a size, 'auto' or 'fill'"
            ))),
        },
        _ => Err(mlua::Error::external(format!("Invalid {key}"))),
    }
}

pub(super) fn parent(
    options: Option<&mlua::Table>,
    current_parent: Option<UiNodeId>,
) -> mlua::Result<UiParent> {
    if let Some(options) = options
        && options.get::<Option<bool>>("root")?.unwrap_or(false)
    {
        if options.contains_key("parent")? || options.contains_key("region")? {
            return Err(mlua::Error::external(
                "root cannot be combined with parent or region",
            ));
        }
        return Ok(UiParent::Root);
    }
    if let Some(options) = options
        && let Some(id) = options.get::<Option<u64>>("parent")?
    {
        if options.contains_key("region")? {
            return Err(mlua::Error::external("Specify parent or region, not both"));
        }
        return Ok(UiParent::Node(UiNodeId(id)));
    }
    let region = match options {
        Some(options) => options.get::<Option<String>>("region")?,
        None => None,
    };
    if region.is_none()
        && let Some(id) = current_parent
    {
        return Ok(UiParent::Node(id));
    }
    let region = match region.as_deref().unwrap_or("top") {
        "top" => UiRegion::Top,
        "bottom" => UiRegion::Bottom,
        "left" => UiRegion::Left,
        "right" => UiRegion::Right,
        "center" => UiRegion::Center,
        other => return Err(mlua::Error::external(format!("Unknown region: {other}"))),
    };
    Ok(UiParent::Region(region))
}

pub(super) fn style(options: Option<&mlua::Table>) -> mlua::Result<UiStyle> {
    let Some(options) = options else {
        return Ok(UiStyle::default());
    };
    Ok(UiStyle {
        foreground: color(options.get("foreground")?)?,
        background: color(options.get("background")?)?,
        selection_foreground: color(options.get("selection_foreground")?)?,
        selection_background: color(options.get("selection_background")?)?,
        bold: options.get::<Option<bool>>("bold")?.unwrap_or(false),
        horizontal_align: match options
            .get::<Option<String>>("align")?
            .as_deref()
            .unwrap_or("left")
        {
            "left" => UiHorizontalAlign::Left,
            "center" => UiHorizontalAlign::Center,
            "right" => UiHorizontalAlign::Right,
            other => return Err(mlua::Error::external(format!("Unknown align: {other}"))),
        },
        vertical_align: match options
            .get::<Option<String>>("vertical_align")?
            .as_deref()
            .unwrap_or("top")
        {
            "top" => UiVerticalAlign::Top,
            "center" => UiVerticalAlign::Center,
            "bottom" => UiVerticalAlign::Bottom,
            other => {
                return Err(mlua::Error::external(format!(
                    "Unknown vertical_align: {other}"
                )));
            }
        },
    })
}

pub(super) fn color(value: mlua::Value) -> mlua::Result<Option<UiColor>> {
    match value {
        mlua::Value::Nil => Ok(None),
        mlua::Value::Integer(value) => u8::try_from(value)
            .map(|index| Some(UiColor::Indexed(index)))
            .map_err(|_| mlua::Error::external("Indexed color must be between 0 and 255")),
        mlua::Value::String(value) if value.to_str()?.as_ref() == "default" => {
            Ok(Some(UiColor::Default))
        }
        mlua::Value::Table(rgb) => Ok(Some(UiColor::Rgb(
            rgb.get("r")?,
            rgb.get("g")?,
            rgb.get("b")?,
        ))),
        _ => Err(mlua::Error::external(
            "Color must be {r, g, b}, an index, or 'default'",
        )),
    }
}
