//! Test opacity with a private Wayland peer from `tools/wayland_opacity_probe.py`.
//! The test uses no desktop, GPU or screenshot.
#![cfg(target_os = "linux")]
#![allow(unsafe_code)]

use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use wayland_sys::client::wayland_client_handle;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    platform::wayland::{EventLoopBuilderExtWayland, WindowExtWayland},
    window::{Window, WindowId},
};

fn flush(owner: &impl HasDisplayHandle) {
    let RawDisplayHandle::Wayland(display) = owner.display_handle().unwrap().as_raw() else {
        panic!("probe must use its private Wayland connection");
    };
    // SAFETY: The owner keeps the libwayland display alive for this call. The test borrows it
    // on one thread without a concurrent renderer.
    assert!(
        unsafe { (wayland_client_handle().wl_display_flush)(display.display.as_ptr().cast()) } >= 0
    );
}

fn commit(window: &Window) {
    let RawWindowHandle::Wayland(surface) = window.window_handle().unwrap().as_raw() else {
        panic!("probe must use a Wayland surface");
    };
    // SAFETY: The test borrows a live wl_surface. Opcode 6 in wayland.xml is the commit
    // request with no arguments.
    // Only this request replaces the renderer call. The vendored adapter supplies all opacity
    // and frame requests.
    unsafe {
        (wayland_client_handle().wl_proxy_marshal)(surface.surface.as_ptr().cast(), 6);
    }
    flush(window);
}

struct Probe {
    scenario: String,
    window: Option<Window>,
    started: bool,
    lost: bool,
    destroyed: bool,
}

impl ApplicationHandler for Probe {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.window = Some(
            event_loop
                .create_window(Window::default_attributes().with_title("Isolated opacity probe"))
                .unwrap(),
        );
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::RedrawRequested if !self.started => {
                self.started = true;
                let window = self.window.as_ref().unwrap();
                let result = window.set_whole_window_opacity(0xbfff_ffff);
                match self.scenario.as_str() {
                    "client-frame" => {
                        result.unwrap();
                        commit(window);
                        window.set_whole_window_opacity(u32::MAX).unwrap();
                        commit(window);
                        window.set_whole_window_opacity(0xbfff_ffff).unwrap();
                        commit(window);
                        // The server now controls the window frame. Wait for the adapter to
                        // report loss of the capability.
                    }
                    "server-frame" => {
                        assert!(result.unwrap_err().contains("compositor-owned"));
                        self.window.take();
                    }
                    "missing-protocol" => {
                        assert!(result.unwrap_err().contains("alpha-modifier"));
                        self.window.take();
                    }
                    other => panic!("unexpected probe scenario {other}"),
                }
            }
            WindowEvent::WindowOpacityUnavailable { reason } => {
                assert_eq!(self.scenario, "client-frame");
                assert!(!self.lost, "capability loss delivered twice");
                assert!(reason.contains("compositor-owned"));
                self.lost = true;
                commit(self.window.as_ref().unwrap());
                self.window.take();
            }
            WindowEvent::Destroyed => {
                self.destroyed = true;
                // WindowState has released the native resources. Send the requests while the
                // event loop owns the connection.
                flush(event_loop);
                let RawDisplayHandle::Wayland(display) =
                    event_loop.display_handle().unwrap().as_raw()
                else {
                    unreachable!();
                };
                // SAFETY: The only dispatch thread borrows a live display outside libwayland
                // event dispatch.
                // The default queue round trip confirms resource removal before disconnection.
                assert!(
                    unsafe {
                        (wayland_client_handle().wl_display_roundtrip)(
                            display.display.as_ptr().cast(),
                        )
                    } >= 0
                );
                event_loop.exit();
            }
            _ => {}
        }
    }
}

#[test]
#[ignore = "tools/wayland_opacity_probe.py must supply the isolated protocol peer"]
fn native_wayland_opacity() {
    let scenario = std::env::var("POLISHED_MAP_WAYLAND_OPACITY_PROBE").unwrap();
    let event_loop = EventLoop::builder()
        .with_wayland()
        .with_any_thread(true)
        .build()
        .unwrap();
    let mut probe = Probe {
        scenario,
        window: None,
        started: false,
        lost: false,
        destroyed: false,
    };
    event_loop.run_app(&mut probe).unwrap();
    assert!(probe.started && probe.destroyed);
    assert_eq!(probe.lost, probe.scenario == "client-frame");
}
