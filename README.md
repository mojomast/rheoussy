# Rheo

Rheo is a Rust terminal app for diagnosing cooking consistency problems with a practical rheology model. It translates texture failures such as lumpy sauce, broken emulsions, tough dough, gummy starches, and weeping gels into viscosity bands, flow behavior, and concrete correction plans.

The app is intentionally terminal-first:

- In a real TTY, running `rheo` opens a simple prompt-driven TUI-style workflow.
- In CI, pipes, or other non-TTY contexts, running `rheo` prints useful demo reports instead of panicking or waiting for input.
- `demo`, `sample`, and `analyze` subcommands support smoke tests and scripted use.

## Features

- **Recipe texture profile** for sauce, dough, batter, custard, emulsion, foam, and gel families.
- **Symptom diagnosis** for runny, stiff, broken/separated, gummy, grainy, lumpy, tough, and weeping failures.
- **Viscosity / consistency band estimation** in centipoise (cP), including hydration, flour protein, temperature, shear history, and ingredient effects.
- **Correction plan engine** with ingredient fixes and technique changes.
- **Shear / rest / temperature advice** based on Newtonian, shear-thinning, shear-thickening, viscoelastic, and yield-stress behavior.
- **Hydrocolloid calculator** for low-dose xanthan ranges when weak yield stress can help.

## Install / build

```bash
cargo install --path .
# or
cargo build --release
```

## Usage

Interactive terminal workflow:

```bash
rheo
```

Built-in demonstrations:

```bash
rheo demo
```

Print example commands:

```bash
rheo sample
```

Analyze a lumpy sauce:

```bash
rheo analyze \
  --recipe sauce \
  --symptom lumpy \
  --technique whisked \
  --temp 82 \
  --ingredients "milk 500g, flour 35g, butter 35g"
```

Analyze a tough bread dough:

```bash
rheo analyze \
  --recipe dough \
  --symptom tough \
  --technique kneaded \
  --ingredients "bread flour 500g, water 325g, salt 10g, yeast 4g" \
  --hydration 65 \
  --protein 12.7
```

## CLI reference

```text
rheo demo
rheo sample
rheo analyze [--recipe <family>] [--symptom <symptom>] [--technique <technique>]
             [--ingredients <comma-list>] [--temp <celsius>]
             [--hydration <percent>] [--protein <percent>]
```

Recipe families: `sauce`, `dough`, `batter`, `custard`, `emulsion`, `foam`, `gel`.

Symptoms: `runny`, `stiff`, `broken`, `gummy`, `grainy`, `lumpy`, `tough`, `weeping`.

Techniques: `whisked`, `folded`, `kneaded`, `rested`, `heated`, `blended`, `stirred`.

Ingredient lists are comma-separated. Each item can end with a gram amount, e.g. `flour 120g`. If no amount is supplied, Rheo assumes 100 g so the item still participates in classification.

## Development

Core domain logic is in `src/lib.rs`; `src/main.rs` contains only CLI/TUI orchestration.

Run formatting, tests, and release build:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt
cargo test
cargo build --release
```

## Scientific note

Rheo is an educational expert system, not a lab rheometer. The cP values are estimates designed to support cooking decisions. They combine target bands, ingredient ratios, hydration/protein heuristics, temperature effects, and shear behavior to explain why a correction is likely to work.
