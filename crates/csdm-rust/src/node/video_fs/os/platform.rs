// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/is-windows.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/is-mac.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/is-linux.ts

//! Operating system platform detection helpers.

/// Compile-time check matching `process.platform === 'win32'`.
pub const IS_WINDOWS: bool = cfg!(target_os = "windows");

/// Compile-time check matching `process.platform === 'darwin'`.
pub const IS_MAC: bool = cfg!(target_os = "macos");

/// Compile-time check matching `!isMac && !isWindows`.
pub const IS_LINUX: bool = !IS_MAC && !IS_WINDOWS;

/// Compile-time check matching `process.arch === 'x64'`.
pub const IS_X64: bool = cfg!(target_arch = "x86_64");

/// Explicit target platform descriptor enabling deterministic cross-OS command generation and testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetPlatform {
    Windows,
    MacOs,
    Linux,
}

impl TargetPlatform {
    /// Returns the host platform compiled into this binary.
    pub const fn current() -> Self {
        if IS_WINDOWS {
            Self::Windows
        } else if IS_MAC {
            Self::MacOs
        } else {
            Self::Linux
        }
    }

    pub const fn is_windows(self) -> bool {
        matches!(self, Self::Windows)
    }

    pub const fn is_mac(self) -> bool {
        matches!(self, Self::MacOs)
    }

    pub const fn is_linux(self) -> bool {
        matches!(self, Self::Linux)
    }
}

/// Returns `true` when compiled for Windows.
pub const fn is_windows() -> bool {
    IS_WINDOWS
}

/// Returns `true` when compiled for macOS.
pub const fn is_mac() -> bool {
    IS_MAC
}

/// Returns `true` when compiled for Linux (or non-Windows/non-macOS Unix).
pub const fn is_linux() -> bool {
    IS_LINUX
}
