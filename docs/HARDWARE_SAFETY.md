# Hardware safety

The write allowlist contains one persistent operation for effect 11 brightness over wired USB. Supported read operations include the wired model query, five wired configuration banks, and the receiver settings and palette banks.

Close other configuration tools before probing. HID metadata alone does not establish the wired model. The model bytes must match before reading its configuration. An ambiguous match stops the operation. If a cable is pulled during a backup, reconnect and retry with a fresh destination.

Keyflux holds the cross-process hardware lease from device open through read-back or restoration. Windows shares the HID interface with other applications, so close competing configuration software and avoid keyboard lighting shortcuts during a transaction. Keyflux saves all five wired banks before sending a configuration write and checks the current page again after saving.

If a write fails, Keyflux restores brightness only when the current page exactly matches the attempted change. If it cannot read the page or finds unrelated changes, it stops and identifies the backup file. Reconnect in wired mode and run `keyflux inspect-lighting` to confirm the effect and brightness. If the reading matches the attempted state, restore the previous brightness with `keyflux set-brightness --confirm-write <current> <previous> <new-backup.json>`. That command saves a fresh pre-write backup and verifies the resulting settings. If other settings differ, retain the backups for diagnosis.

Wireless persistent writes require independent hardware verification. Volatile RGB streaming remains a separate, unimplemented command path. Factory reset, firmware flashing and undocumented experimental commands are outside the current tool.
