# Contributing

Thank you for your interest in contributing to **Evolution Strategies Visualization**!

## Development Setup

1. **Install Rust (Cargo + rustc)** via [rustup](https://rustup.rs/).
2. **Windows prerequisites**: Install Visual Studio Build Tools with the *Desktop development with C++* (MSVC) workload so `link.exe` is available.
3. **Verify the build locally**:
   ```bash
   cargo test
   cargo clippy --all-targets -- -D warnings
   ```
   Or on Windows PowerShell:
   ```powershell
   .\build.ps1 test
   .\build.ps1 clippy
   ```

## Common Commands

| Task | Command (macOS / Linux / Cargo) | Command (Windows PowerShell) |
| :--- | :--- | :--- |
| Build & run GUI | `cargo run --release` | `.\build.ps1` |
| Build release binary | `cargo build --release` | `.\build.ps1 build` |
| Run unit & integration tests | `cargo test` | `.\build.ps1 test` |
| Run Clippy lints | `cargo clippy --all-targets -- -D warnings` | `.\build.ps1 clippy` |
| Generate API docs | `cargo doc --no-deps --open` | `.\build.ps1 doc` |
| Clean build artifacts | `cargo clean` | `.\build.ps1 clean` |

## Extending the Application

### Adding a New Benchmark Function

1. Add a new enum variant to `TestFunctionType` in `src/functions.rs`, and include it in `TestFunctionType::ALL`.
2. Implement its `display_name`, `id`, `formula`, `optimum_info`, `recommended_bound`, `global_minima`, and `evaluate(x, y)` match arms in `src/functions.rs`.
3. The GUI radio buttons in `src/gui/app.rs` iterate over `TestFunctionType::ALL` automatically, so no manual UI wiring is needed.
4. Add unit test coverage in `tests/integration_tests.rs` verifying its known global minimum(a) and sample evaluations.

### Adjusting Default Evolution Strategies Parameters

Default ES hyperparameters are defined in `EsConfig::default()` in `src/es/engine.rs`:
- `pop_size`: `100`
- `no_parents`: `5`
- `mutation_strength`: `2.5`
- `selection_mode`: `SelectionMode::Elitist`
- `recombination_mode`: `RecombinationMode::Intermediate`
- `adaptation_mode`: `AdaptationMode::Rechenberg1Fifth`
- `keep_parents`: `true`
- `clamp_to_bounds`: `true`

## Code Quality Guidelines

- Ensure `cargo test` and `cargo clippy --all-targets -- -D warnings` pass with **zero** warnings.
- Keep core ES logic (`src/es/`, `src/functions.rs`, `src/spatial.rs`, `src/rng.rs`) free of global mutable state and independent of GUI state so tests stay deterministic and parallel-safe.
- Add or update integration tests in `tests/integration_tests.rs` for any behavioral or rendering changes.
- Keep `README.md`, `ARCHITECTURE.md`, and `CHANGELOG.md` updated when adding user-facing features.
- CI & Releases: Pushing non-documentation changes to `master`/`main` triggers `.github/workflows/release.yml`, which runs `cargo test`, `cargo clippy --all-targets -- -D warnings`, builds the Windows release `.exe`, creates a Git tag (`v<version>`), and publishes a GitHub Release with the executable and its SHA-256 checksum. Documentation-only changes (`*.md`, `docs/**`, `assets/**`, `LICENSE`, `.gitignore`) do not trigger the pipeline.
