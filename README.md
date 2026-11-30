NOTE: This demo relies on `--json-schema` which as of November 30th 2026 is
unreleased. It will be in the following nightly and next stable release.

---

# `but --json-schema` demo

This contains a small demo of a tool that wraps the `but` CLI and uses its
`--json-schema` option to safely parse command output.

`build.rs` runs `but commit --json-schema` to get the schema and generate rust
types, which are then used when parsing the output at runtime.
