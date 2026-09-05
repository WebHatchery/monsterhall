# Toolkit migration

Native saves retain the per-user WebHatchery path, explicit path overrides, and
the adjacent `.bak` filename. Toolkit `FileSaveStore`, `BackupChain`, and
`load_with_legacy_keys` now own atomic raw writes, valid-copy rotation, recovery
selection, and byte-preserving legacy imports. Monsterhall retains schema and
content-ID migration, recovery messages, and the decision to promote a validated
backup. Future primaries are rejected before recovery or overwrite; invalid
primaries must be recovered before saving. Import failures retain the original.

Browser imports use the shared explicit legacy-key allowlist with validation
before copy, qualified-primary precedence, propagated write failures and import
status. Version/existence probes do not copy or rewrite data. No historical save
bytes are relabeled as a newer schema during rotation or import.

Game catalogues already use toolkit data loading. Local compact-text functions
produce short prose excerpts for list entries, rather than laying out wrapped
text, and remain game presentation policy. Domain content-ID transformations and
typed save decoding remain local.

Validation covers legacy IDs, backup recovery, corrupt saves, read-only legacy
originals, native paths, future primary protection and malformed save schemas.
Full tests, strict all-feature Clippy and the default Windows/WebGL Preview
publisher are run before the migration commit.
