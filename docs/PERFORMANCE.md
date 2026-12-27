# Performance

The Device window scans once at startup and on request. The worker blocks on its channel while idle. HID reads run off the UI thread. Receiver report collection has a 1.5-second reply deadline per query.

An early release build of the open Device window showed 32.10 MiB working set, 6.48 MiB private memory and 0.15% of one CPU core during a 10.04-second idle sample on the development machine. Startup, frame rate and background-only performance remain unmeasured.

Measure startup from process creation to a responsive window and capture working set and CPU over a defined idle interval. Repeat with an active tray runtime and with audio-driven RGB once those modules exist. Track reconnect and frame latency separately for each link. Report cold and warm startup independently.
