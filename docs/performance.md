# SaifCord V2 performance protocol

Performance targets are goals, not measured results. Do not publish a performance
claim until it has been reproduced on a named machine and build.

## Startup milestones

Run a development build with tracing enabled:

```powershell
$env:SAIFCORD_STARTUP_TRACE = "1"
cargo run
```

The trace currently records:

- `process_start`: entry into SaifCord's main function.
- `gpui_initialization`: immediately before GPUI application initialization.
- `application_ready`: GPUI's run closure begins.
- `window_open_requested`: the initial window has been requested.
- `first_render`: the first UI render pass reaches the application view.

These milestones are not identical to time-to-interactive or time-to-visible-pixels.
Measure those separately with an external screen recording or Windows performance
tool. The first-render marker is an application-side milestone, not proof that the
desktop compositor has presented the frame.

## Rules for comparable measurements

1. Use a release build for published numbers.
2. Record Windows version, CPU, GPU, RAM, storage, power mode, and display scale.
3. Close unrelated applications and repeat each run at least five times.
4. Report cold-start and warm-start results separately.
5. Measure idle memory after the same fixed settling period.
6. Keep optional services and features disabled unless the test explicitly covers them.

## Design constraints

- No startup worker threads until a real background task exists.
- No runtime configuration parsing on the initial window path.
- Keep diagnostics opt-in and dependency-free.
- Load network data and optional features only when their owning screens need them.
- Never trade correctness or accessibility for a synthetic benchmark.
