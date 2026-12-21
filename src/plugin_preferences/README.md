# Flat plugin preferences

`PluginPreferences` stores a `BTreeMap<String, PreferenceValue>` independently of the
editor configuration schema, UI tree, and interpreter. Dots in keys are literal;
namespacing is a plugin convention, not enforced isolation.

Values are text, boolean, integer, or finite float. Missing keys can use a caller default;
a stored false is not treated as absent. Set/delete build a candidate map, persist it,
then commit memory. A write error preserves the previous in-memory values. Loading a
corrupt file preserves a backup and recovers defaults through the filesystem helper.

The catalog layer compares overrides against manifest defaults and validates declared
types for its settings API. Raw preferences intentionally do not enforce a plugin manifest.
See [plugin settings contract](../../docs/plugins/settings.md).
