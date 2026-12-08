// Copyright 2026 The Glyde Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! On Windows, `glyde.exe` must be a window app. A console program gets a
//! black console window next to it every time the user double-clicks it.
//!
//! The release `.exe`, the installer and this test all use the same
//! `src/main.rs`, so checking the test build checks what users get.

#![cfg(windows)]

/// "Windows GUI" in the PE format's Subsystem field: no console window.
const IMAGE_SUBSYSTEM_WINDOWS_GUI: u16 = 2;
/// "Windows character": a console program.
const IMAGE_SUBSYSTEM_WINDOWS_CUI: u16 = 3;

/// Reads the Subsystem field of a Windows executable, as laid out in
/// Microsoft's "PE Format" (Optional Header Windows-Specific Fields).
fn pe_subsystem(exe: &[u8]) -> u16 {
    let u16_at = |at: usize| u16::from_le_bytes([exe[at], exe[at + 1]]);
    let u32_at = |at: usize| u32::from_le_bytes([exe[at], exe[at + 1], exe[at + 2], exe[at + 3]]);

    assert_eq!(&exe[..2], b"MZ", "not a Windows executable");
    // The DOS header gives the offset of the PE signature at 0x3C.
    let pe = u32_at(0x3C) as usize;
    assert_eq!(&exe[pe..pe + 4], b"PE\0\0", "no PE signature");
    // Then the 20-byte COFF header, then the optional header, whose
    // Subsystem field sits at offset 68 in both PE32 and PE32+.
    u16_at(pe + 4 + 20 + 68)
}

#[test]
fn glyde_exe_is_a_window_app_so_windows_opens_no_console() {
    let path = env!("CARGO_BIN_EXE_glyde");
    let exe = std::fs::read(path).unwrap_or_else(|err| panic!("read {path}: {err}"));
    let subsystem = pe_subsystem(&exe);
    assert_ne!(
        subsystem, IMAGE_SUBSYSTEM_WINDOWS_CUI,
        "glyde.exe is a console program: Windows opens a console window next to it. \
         Keep `#![windows_subsystem = \"windows\"]` in crates/glyde-app/src/main.rs."
    );
    assert_eq!(
        subsystem, IMAGE_SUBSYSTEM_WINDOWS_GUI,
        "unexpected PE subsystem"
    );
}
