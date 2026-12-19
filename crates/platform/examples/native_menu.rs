//! Main-thread AppKit menu probe. No window, graphics surface or document.
//! The editor tests cover the model. This checks the installed selectors,
//! modifier masks and action queue after AppKit has processed that model.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use objc2::sel;
    use objc2_app_kit::{NSApplication, NSEventModifierFlags as Flags, NSWindow};
    use objc2_foundation::{MainThreadMarker, NSString};
    use polished_map_platform::{AppMenu, MenuItem, disable_automatic_window_tabs};
    use std::{cell::Cell, rc::Rc};

    assert_eq!(
        std::env::var("POLISHED_MAP_NATIVE_MENU_PROBE").as_deref(),
        Ok("1")
    );
    let main = MainThreadMarker::new().unwrap();
    disable_automatic_window_tabs();
    assert!(!NSWindow::allowsAutomaticWindowTabbing(main));
    let app = NSApplication::sharedApplication(main);
    let wake = Rc::new(Cell::new(0));
    let count = wake.clone();
    let mut bar = AppMenu::new(move || count.set(count.get() + 1)).unwrap();
    for enabled in [true, false, true] {
        let command = |title, shortcut: &str| MenuItem {
            id: format!("View/{title}"),
            title: String::from(title),
            shortcut: shortcut.into(),
            enabled,
            checked: title == "Grid",
            ..Default::default()
        };
        bar.sync(vec![MenuItem {
            title: "View".into(),
            children: vec![command("Grid", "⌘G"), command("Full Screen", "⌃⌘F")],
            ..Default::default()
        }]);
        let view = app
            .mainMenu()
            .unwrap()
            .itemWithTitle(&NSString::from_str("View"))
            .unwrap()
            .submenu()
            .unwrap();
        view.update();
        // AppKit can install hidden alternatives such as Fn-F.
        let mut fullscreen = 0;
        for index in 0..view.numberOfItems() {
            let item = view.itemAtIndex(index).unwrap();
            if item.isHidden() || item.isAlternate() {
                continue;
            }
            // Also catch the original custom command coexisting with a
            // system-supplied fullscreen item after AppKit updates the menu.
            if item.title().to_string() == "Full Screen"
                || item.action() == Some(sel!(toggleFullScreen:))
            {
                fullscreen += 1;
                assert_eq!(item.action(), Some(sel!(toggleFullScreen:)));
                assert_eq!(item.title().to_string(), "Full Screen");
                assert_eq!(item.keyEquivalent().to_string(), "f");
                assert_eq!(
                    item.keyEquivalentModifierMask(),
                    Flags::Control | Flags::Command
                );
                assert_eq!(item.isEnabled(), enabled);
                assert!(item.image().is_none());
                if enabled {
                    let before = wake.get();
                    view.performActionForItemAtIndex(index);
                    assert_eq!(wake.get(), before + 1);
                    assert_eq!(bar.take_action().as_deref(), Some("View/Full Screen"));
                }
            }
        }
        assert_eq!(fullscreen, 1);
        let grid = view.itemWithTitle(&NSString::from_str("Grid")).unwrap();
        assert_eq!(grid.state(), 1);
        assert_eq!(grid.isEnabled(), enabled);
        assert!(grid.image().is_none());
        assert!(bar.take_action().is_none());
    }
    println!("AppKit menu state, fullscreen routing and automatic tab opt-out passed");
}
