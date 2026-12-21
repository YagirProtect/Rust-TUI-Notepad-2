local create_controller = require("syntax.controller")
local controller = create_controller(editor, editor.plugins.require("default"))
editor.plugins.export("syntax", controller)
