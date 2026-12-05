---
name: objc2-debug-encoding-checks
description: cast uses raw objc2 0.6 msg_send!; in debug builds every send is encoding-verified and nil receivers panic — check return/arg types exactly when reviewing FFI
metadata:
  type: project
---

cast's macOS shell (apps/desktop/src/macos_*.rs) talks to AppKit via raw `objc2 0.6` `msg_send!` with `*mut AnyObject`. Only `relax-sign-encoding` is enabled (no `relax-void-encoding`, no `disable-encoding-assertions`).

**Why:** with debug_assertions, objc2 verifies each send's encoding against the runtime and panics on mismatch (e.g. `-[NSData bytes]` read as `*const u8` → "expected '^v', found '*'"), and also panics when messaging nil. Release builds skip this, so bugs only crash `cargo run` builds. Confirmed 2026-12-06 with a scratch repro during clipboard-history review.

**How to apply:** when reviewing new msg_send! code, check: `void*` returns typed `*const c_void`, BOOL as `Bool`, NSInteger `isize`, NSUInteger `usize`, and every receiver null-checked before sending. A tiny scratch crate in /tmp (objc2 =0.6.5, objc2-foundation features ["std","NSString"], `--offline`) can confirm a suspect selector in seconds.
