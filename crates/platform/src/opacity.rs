//! Window opacity from `Main_Window::apply_transparency` (LGPL-3.0-only).
//! The macOS adapter uses `NSWindow`. Linux has separate X11 and Wayland paths.
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod native;

/// The two opacity settings for a native window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowOpacity {
    #[default]
    /// Full opacity.
    Opaque,
    /// Translucent window at 75% opacity.
    Transparent,
}

impl WindowOpacity {
    /// Normalized alpha used by floating-point native APIs.
    pub const fn alpha(self) -> f64 {
        match self {
            Self::Opaque => 1.0,
            Self::Transparent => 0.75,
        }
    }

    /// Win32 alpha in the range 0 to 255. At 75%, `floor(alpha * 255)` gives 191.
    pub const fn alpha8(self) -> u8 {
        match self {
            Self::Opaque => u8::MAX,
            Self::Transparent => 191,
        }
    }

    /// X11 CARDINAL or Wayland multiplier, equal to `floor(alpha * UINT32_MAX)`.
    pub const fn alpha32(self) -> u32 {
        match self {
            Self::Opaque => u32::MAX,
            Self::Transparent => 0xbfff_ffff,
        }
    }
}

#[derive(Debug, thiserror::Error)]
/// Failure to set window opacity. The caller keeps the last state that the system accepted.
pub enum OpacityError {
    #[error(
        "Wayland opacity must be dispatched through the window's native connection and event queue"
    )]
    /// Use the window's current winit connection and queue on Wayland.
    WaylandProtocolRequired,
    #[error("Native window handle unavailable: {0}")]
    /// A borrowed window or display handle is unavailable.
    Handle(#[from] raw_window_handle::HandleError),
    #[error("{0}")]
    /// This platform or handle type has no supported opacity implementation.
    Unsupported(&'static str),
    #[error("Could not set window opacity: {0}")]
    /// The native interface rejected the request and supplied a diagnostic message.
    Native(String),
}

/// Set the opacity of the complete window on its UI thread. The function borrows handles only
/// for the call.
/// On X11, success confirms that the adapter sent the property. The compositor controls the
/// visible effect.
/// The setting has no effect on map pixels or exports.
///
/// # Errors
/// On Wayland, returns [`OpacityError::WaylandProtocolRequired`]. Use the winit window with
/// its current connection and queue.
/// Other errors indicate an unavailable handle, an unsupported system or a failed native call.
pub fn set_window_opacity(
    owner: &(impl HasWindowHandle + HasDisplayHandle),
    opacity: WindowOpacity,
) -> Result<(), OpacityError> {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    {
        native::apply(owner, opacity)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = (owner, opacity);
        Err(OpacityError::Unsupported(
            "Window opacity is not supported on this platform",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_opacity_encodings_truncate_instead_of_rounding() {
        assert_eq!(WindowOpacity::Transparent.alpha(), 3.0 / 4.0);
        assert_eq!(WindowOpacity::Transparent.alpha8(), (255.0 * 0.75) as u8);
        assert_eq!(
            WindowOpacity::Transparent.alpha32(),
            (4_294_967_295.0 * 0.75) as u32
        );
        assert_eq!(WindowOpacity::Opaque.alpha(), 1.0);
        assert_eq!(WindowOpacity::Opaque.alpha8(), 255);
        assert_eq!(WindowOpacity::Opaque.alpha32(), 4_294_967_295);
    }

    struct MissingHandle;
    impl HasWindowHandle for MissingHandle {
        fn window_handle(
            &self,
        ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
            Err(raw_window_handle::HandleError::Unavailable)
        }
    }
    impl HasDisplayHandle for MissingHandle {
        fn display_handle(
            &self,
        ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
            Err(raw_window_handle::HandleError::Unavailable)
        }
    }

    #[test]
    fn missing_handles_return_without_native_access() {
        assert!(matches!(
            set_window_opacity(&MissingHandle, WindowOpacity::Transparent),
            Err(OpacityError::Handle(_))
        ));
    }
}
