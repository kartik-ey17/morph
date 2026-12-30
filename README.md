# MORPH

**A procedural, interactive wallpaper engine for Linux.**

MORPH is an experimental desktop wallpaper engine built around the idea that a wallpaper should be more than a static image.

Instead of displaying pre-rendered images or looping videos, MORPH aims to generate visual compositions programmatically, render them in real time, and let them respond to the environment around them.

Characters, symbols, geometry, motion, and sound become the building blocks of a continuously evolving desktop.

The goal is simple: **turn the desktop background into a living canvas.**

---

## Vision

MORPH explores a different approach to desktop personalization: procedural visuals that can evolve, interact, and react.

The long-term direction includes:

- **Procedural compositions** — Generate artwork from geometry, mathematical functions, symbols, and custom rendering logic.
- **Interactive environments** — Let cursor movement and user interaction influence elements of the wallpaper.
- **Dynamic transitions** — Transform one composition into another through fluid, character-by-character or pixel-by-pixel transitions.
- **Music reactivity** — Use currently playing music and its characteristics to influence visual themes, motion, and atmosphere.
- **Multiple visual worlds** — Build a collection of distinct compositions rather than relying on a single wallpaper or visual style.
- **Real-time rendering** — Keep everything responsive while maintaining low resource usage.

MORPH is intended to be an extensible visual engine, not a collection of wallpaper presets.

---

## Current Development

MORPH is in its early development stages.

The initial prototype focuses on establishing the rendering foundation and getting procedural character-based artwork onto the actual desktop.

### Implemented

- Wayland layer-shell integration.
- Full-screen background surface on KDE Plasma.
- Shared-memory pixel buffer rendering.
- Logical character canvas with Unicode-aware cell handling.
- Basic drawing primitives and geometric sampling.
- Initial procedural composition rendered directly onto the desktop.

### In Progress

- Improving the procedural geometry system.
- Developing a richer character and symbol rendering pipeline.
- Building reusable composition primitives.
- Separating visual composition, rendering, and platform-specific functionality.

### Planned

- GPU-accelerated rendering.
- Smooth real-time animation.
- Cursor-aware interactions.
- Music integration through MPRIS.
- Dynamic visual transitions.
- Multiple procedural compositions and themes.
- Multi-monitor support.
- Configuration and customization.
- Efficient background operation and automatic startup.

---

## Technical Direction

MORPH is being developed in Rust, with an emphasis on understanding and controlling the rendering pipeline rather than depending on pre-rendered assets.

| Component | Technology |
|---|---|
| Core language | Rust |
| Window system | Wayland |
| Desktop integration | Layer Shell |
| Initial rendering | Wayland SHM |
| Character handling | Unicode-aware canvas |
| Planned GPU backend | wgpu |
| Planned shader language | WGSL |
| Planned music integration | MPRIS |
| Planned configuration | TOML |

The architecture is being developed with a separation between:

- **Core:** Composition state, geometry, interactions, and transitions.
- **Rendering:** Translating compositions into visual output.
- **Platform:** Communicating with the compositor and handling desktop integration.

The intention is to keep the visual engine as independent as possible from any particular desktop environment.

---

## Design Philosophy

A few principles guide the project:

**Generated, not displayed.**  
Visuals should be produced by the engine, not merely loaded from a folder of images.

**Interaction over decoration.**  
The desktop should be able to respond to its surroundings and the person using it.

**Experimentation over presets.**  
MORPH should make unusual visual ideas possible, not just offer another collection of wallpaper styles.

**Performance matters.**  
A visually interesting desktop experience shouldn't come at the cost of making the system feel slower.

**Build the engine, not just the effect.**  
Individual compositions are experiments built on top of a reusable rendering system.

---

## Platform Support

Development currently targets Linux running Wayland, with KDE Plasma as the initial testing environment.

Layer-shell support depends on the compositor implementing the relevant protocol. Compatibility with other Wayland compositors will be explored as development progresses.

X11 and desktop environments without the required layer-shell support are not currently targeted.

---

## Building

**Prerequisites**

- Rust toolchain (stable)
- Cargo
- A Wayland session
- A compositor supporting the wlr-layer-shell protocol

Clone the repository:

```bash
git clone https://github.com/kartik-ey17/morph.git
cd morph
```

Build:

```bash
cargo build --release
```

Run:

```bash
cargo run --release --bin morph
```

*Build and runtime requirements may change as development progresses.*

---

## Project Status

MORPH is an experimental project under active development. APIs, architecture, rendering techniques, and visual systems are expected to evolve.

The current prototype is only the beginning. The objective is to build a system capable of producing entirely different visual experiences through the same underlying engine.

---

**MORPH — A desktop that doesn't have to stay still.**