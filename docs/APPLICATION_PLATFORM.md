# Native Application Integration Framework & SDK

## 1. Purpose

Traditional desktop automation relies on pixel scraping and synthetic clicks—fragile, slow, and insecure. SAM OS treats applications as **first-class semantic citizens** via `sam-appd` and a **4-tier Application Interaction Hierarchy**.

---

## 2. Four-Tier Interaction Hierarchy

```mermaid
flowchart TD
    Req["Authorized Action Request (with Capability Token)"] --> T1
    T1{"Tier 1: Native Capability API (sam-app-sdk / D-Bus)"}
    T1 -->|Available| Exec1["Typed RPC (e.g. document.save)"]
    T1 -->|Unavailable| T2
    T2{"Tier 2: Accessibility Tree (AT-SPI2)"}
    T2 -->|Available| Exec2["Semantic Widget Query & Action"]
    T2 -->|Unavailable| T3
    T3{"Tier 3: Structured Desktop Interfaces (XDG Portal / KWin / EIS)"}
    T3 -->|Available| Exec3["Window Focus, File Chooser, Clipboard, Shortcuts"]
    T3 -->|Unavailable| T4
    T4["Tier 4: Visual Fallback (Scoped PipeWire Screencast + EIS Input)"]
```

- **Tier 1 (Native API):** Zero-ambiguity, schema-validated RPCs registered by SAM-aware apps.
- **Tier 2 (AT-SPI2):** Works out-of-the-box for Qt6, GTK4, Electron/Chromium (with a11y flag), and LibreOffice.
- **Tier 3 (Structured System APIs):** KWin D-Bus scripting, `xdg-desktop-portal`, and PipeWire/EIS for window management and media.
- **Tier 4 (Visual Fallback):** Used *only* when Tiers 1–3 cannot express the task; requires explicit user approval for PipeWire screen capture.

---

## 3. Application Capability Manifest (`sam-app.toml` / JSON)

Applications (native Nix packages, Flatpaks, or AppImages) ship a manifest in `/usr/share/sam/manifests/` or `~/.local/share/sam/manifests/`:

```toml
[application]
id = "org.samos.notes"
name = "SAM Notes"
version = "1.0.0"
api_version = "sam.app/v1"
dbus_service = "org.samos.notes"
sandbox = "flatpak" # or "bubblewrap", "systemd-user"

[[capabilities]]
name = "document.create"
description = "Create a new note document"
risk_tier = 1
params_schema = "schemas/document_create.json"

[[capabilities]]
name = "document.open"
description = "Open an existing document by path"
risk_tier = 1
requires_fs_scope = "read"

[[capabilities]]
name = "document.save"
description = "Save active document"
risk_tier = 2

[[events]]
name = "document.saved"
payload_schema = "schemas/document_saved_evt.json"
```

---

## 4. Application Runtime & Compatibility

- **Supported Formats:**
  - **Declarative Native Apps:** Nix packages wrapped with `systemd --user` cgroup slices.
  - **Sandboxed GUI Apps:** **Flatpak** (with `xdg-desktop-portal-kde` and Bubblewrap) as the primary third-party GUI distribution format.
  - **Portable Binaries:** **AppImage** via `appimage-run` inside a `systemd-run --user` / Bubblewrap sandbox.
- **SDK Bindings (`sam-app-sdk`):** Thin, typed libraries for **Rust**, **TypeScript/Node**, **Python**, and **C++/Qt6** that auto-register D-Bus endpoints, validate capability tokens with `sam-policyd`, and emit structured events to `sam-eventd`.
- **Versioning Policy:** Semantic versioning (`sam.app/v1`); `sam-appd` negotiates major versions and rejects incompatible schema calls with `ERR_API_VERSION_MISMATCH`.
