# SaifCord performance protocol

Targets are goals, not measured results. Do not publish performance claims until reproduced on a named machine and build.

## Startup tracing

Run:

~~~powershell
$env:SAIFCORD_STARTUP_TRACE = "1"
cargo run
~~~

The trace records process entry, framework initialization, first UI render, and application exit. These are application-side milestones, not proof that the desktop compositor has presented visible pixels or that the app is fully interactive.

## Comparable measurements

1. Use a release build for published numbers.
2. Record Windows version, CPU, GPU, RAM, storage, power mode, and display scale.
3. Repeat cold and warm starts at least five times.
4. Measure idle memory after a fixed settling period.
5. Measure UI responsiveness separately from network latency.
6. Test network services disabled and enabled as separate cases.

## Design constraints

- No network work on the UI thread.
- No unnecessary continuous repaint.
- Bounded caches and queues.
- Lazy loading for channel history and media.
- Keep optional services off the initial window path.
- Never trade correctness or accessibility for a synthetic benchmark.
