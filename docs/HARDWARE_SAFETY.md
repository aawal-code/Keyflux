# Hardware safety

The current allowlist contains the wired model query, five documented wired bank read selectors, and the receiver settings and palette reads. Outbound feature or output reports carry read requests. The program has no configuration-write, reset or firmware operation.

Close other configuration tools before probing. HID metadata alone does not establish the wired model. The model bytes must match before reading its configuration. An ambiguous match stops the operation. If a cable is pulled during a backup, reconnect and retry with a fresh destination.

Future persistent changes must verify effective hardware identity and firmware compatibility, preserve the affected settings from live read-back, save the backup to disk, send one supported transaction, and validate read-back. Wireless persistent changes require independent verification. Volatile RGB streaming uses a different command path from persistent configuration. Factory reset, firmware flashing and undocumented experimental commands are outside the current tool.
