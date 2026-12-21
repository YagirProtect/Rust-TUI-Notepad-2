local create = require("syntax_delimiters.controller")
editor.plugins.export("syntax_delimiters", create(editor, editor.plugins.require("default")))
