//! AppKit adapter for the application menu. The editor owns commands and checks their state.
//! The target queues actions and wakes the event loop. It never borrows editor state in nested
//! menu or dialog callbacks.
#![allow(unsafe_code)]
use super::MenuItem;
use objc2::{AnyThread, DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSBitmapFormat, NSBitmapImageRep, NSDeviceRGBColorSpace,
    NSEventModifierFlags as Flags, NSImage, NSMenu, NSMenuItem,
};
use objc2_foundation::{MainThreadMarker, NSObject, NSString};
use std::cell::RefCell;
use std::collections::VecDeque;

struct Actions {
    ids: RefCell<Vec<String>>,
    queue: RefCell<VecDeque<String>>,
    wake: Box<dyn Fn()>,
}

define_class!(
    // SAFETY: NSObject has no subclass invariants. The target and all its
    // callers live on the application thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Actions]
    #[name = "PolishedMapMenuTarget"]
    struct Target;

    impl Target {
        // SAFETY: Only NSMenuItem instances send this action.
        #[unsafe(method(polishedMapAction:))]
        fn invoke(&self, sender: &NSMenuItem) {
            self.enqueue(sender);
        }

        // SAFETY: Only this menu owns the target. The standard selector lets AppKit recognize
        // the View command and prevents a duplicate.
        #[unsafe(method(toggleFullScreen:))]
        fn toggle_full_screen(&self, sender: &NSMenuItem) {
            self.enqueue(sender);
        }
    }
);

impl Target {
    fn enqueue(&self, sender: &NSMenuItem) {
        let actions = self.ivars();
        let id = actions.ids.borrow().get(sender.tag() as usize).cloned();
        if let Some(id) = id {
            actions.queue.borrow_mut().push_back(id);
            (actions.wake)();
        }
    }
}

/// The main thread owns this object. AppKit menu items keep weak references to its target.
pub struct AppMenu {
    target: Retained<Target>,
    previous: Vec<MenuItem>,
}

impl AppMenu {
    /// Create the menu target. Returns `None` outside the application thread.
    pub fn new(wake: impl Fn() + 'static) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        let object = Target::alloc(mtm).set_ivars(Actions {
            ids: Default::default(),
            queue: Default::default(),
            wake: Box::new(wake),
        });
        // SAFETY: NSObject's initializer takes an allocated instance.
        let target = unsafe { msg_send![super(object), init] };
        Some(Self {
            target,
            previous: vec![],
        })
    }

    /// Take the next action from the queue. The caller checks again that the command is
    /// available.
    pub fn take_action(&self) -> Option<String> {
        let action = self.target.ivars().queue.borrow_mut().pop_front();
        if !self.target.ivars().queue.borrow().is_empty() {
            (self.target.ivars().wake)();
        }
        action
    }

    /// Replace the system menu only if the displayed state changed.
    pub fn sync(&mut self, items: Vec<MenuItem>) {
        if items == self.previous {
            return;
        }
        let mtm = self.target.mtm();
        let app = NSApplication::sharedApplication(mtm);
        let bar = NSMenu::new(mtm);
        self.target.ivars().ids.borrow_mut().clear();
        let application = branch(&bar, "Polished Map NG", None);
        let find = |id: &str| items.iter().flat_map(|m| &m.children).find(|i| i.id == id);
        if let Some(about) = find("Help/About") {
            self.command(&application, about, "About Polished Map NG", "");
        }
        application.addItem(&NSMenuItem::separatorItem(mtm));
        let services = branch(&application, "Services", None);
        services.setAutoenablesItems(true);
        app.setServicesMenu(Some(&services));
        application.addItem(&NSMenuItem::separatorItem(mtm));
        for (title, selector, key) in [
            ("Hide Polished Map NG", sel!(hide:), "⌘H"),
            ("Hide Others", sel!(hideOtherApplications:), "⌥⌘H"),
            ("Show All", sel!(unhideAllApplications:), ""),
        ] {
            let item = make_item(mtm, title, selector, key);
            application.addItem(&item);
        }
        application.addItem(&NSMenuItem::separatorItem(mtm));
        if let Some(quit) = find("File/Exit") {
            self.command(&application, quit, "Quit Polished Map NG", &quit.shortcut);
        }
        for group in &items {
            let menu = branch(&bar, &group.title, None);
            self.populate(&menu, &group.children);
            if group.title == "Help" {
                app.setHelpMenu(Some(&menu));
            }
        }
        app.setMainMenu(Some(&bar));
        self.previous = items;
    }

    fn populate(&self, menu: &NSMenu, items: &[MenuItem]) {
        let mut divider = false;
        for item in items {
            if matches!(item.id.as_str(), "Help/About" | "File/Exit") {
                continue;
            }
            if divider {
                menu.addItem(&NSMenuItem::separatorItem(self.target.mtm()));
            }
            divider = item.divider;
            if item.children.is_empty() {
                self.command(menu, item, &item.title, &item.shortcut);
            } else {
                self.populate(&branch(menu, &item.title, menu_image(item)), &item.children);
            }
        }
    }

    fn command(&self, menu: &NSMenu, command: &MenuItem, title: &str, key: &str) {
        let selector = match command.id.as_str() {
            "View/Full Screen" => sel!(toggleFullScreen:),
            _ => sel!(polishedMapAction:),
        };
        let item = make_item(self.target.mtm(), title, selector, key);
        let mut ids = self.target.ivars().ids.borrow_mut();
        item.setTag(ids.len() as isize);
        ids.push(command.id.clone());
        drop(ids);
        item.setState(isize::from(command.checked));
        item.setEnabled(command.enabled);
        if let Some(image) = menu_image(command) {
            item.setImage(Some(&image));
        }
        // SAFETY: AppMenu keeps the target on the main thread. It implements the two menu
        // actions. NSMenuItem holds a weak reference.
        unsafe { item.setTarget(Some(&self.target)) };
        menu.addItem(&item);
    }
}

fn menu_image(command: &MenuItem) -> Option<Retained<NSImage>> {
    let pixels = command.icon?;
    let size = objc2_foundation::NSSize::new(16., 16.);
    let image = NSImage::initWithSize(NSImage::alloc(), size);
    let small = bitmap_rep(pixels)?;
    image.addRepresentation(&small);
    if let Some(large) = command.icon_2x.and_then(|rgba| bitmap_rep(rgba)) {
        image.addRepresentation(&large);
    }
    Some(image)
}

fn bitmap_rep(pixels: &[u8]) -> Option<Retained<NSBitmapImageRep>> {
    let side = match pixels.len() {
        1024 => 16,
        4096 => 32,
        _ => return None,
    };
    // SAFETY: Null planes request storage that the bitmap owns. Each square has four
    // interleaved bytes per pixel, including straight alpha.
    let bitmap = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(), std::ptr::null_mut(), side, side, 8, 4, true,
            false, NSDeviceRGBColorSpace, NSBitmapFormat::AlphaNonpremultiplied, side * 4, 32,
        )?
    };
    let data = bitmap.bitmapData();
    if data.is_null() {
        return None;
    }
    // SAFETY: the unique bitmap owns exactly side * side * 4 bytes.
    unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), data, pixels.len()) };
    bitmap.setSize(objc2_foundation::NSSize::new(16., 16.));
    Some(bitmap)
}

fn branch(parent: &NSMenu, title: &str, image: Option<Retained<NSImage>>) -> Retained<NSMenu> {
    let mtm = parent.mtm();
    let item = NSMenuItem::new(mtm);
    let title = NSString::from_str(title);
    item.setTitle(&title);
    let submenu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &title);
    submenu.setAutoenablesItems(false);
    item.setSubmenu(Some(&submenu));
    if let Some(image) = image {
        item.setImage(Some(&image));
    }
    parent.addItem(&item);
    submenu
}

fn make_item(
    mtm: MainThreadMarker,
    title: &str,
    selector: objc2::runtime::Sel,
    shortcut: &str,
) -> Retained<NSMenuItem> {
    let mut flags = Flags::empty();
    for (symbol, mask) in [
        ('⌘', Flags::Command),
        ('⌃', Flags::Control),
        ('⇧', Flags::Shift),
        ('⌥', Flags::Option),
    ] {
        if shortcut.contains(symbol) {
            flags |= mask;
        }
    }
    let key = shortcut.trim_start_matches(['⌘', '⌥', '⇧', '⌃']);
    let key = match key {
        "F1" => "\u{f704}",
        "F9" => "\u{f70c}",
        "F10" => "\u{f70d}",
        // The editor sends Tab to the active control.
        "Tab" => "",
        other => other,
    };
    // SAFETY: all callers use one-argument AppKit or Target actions.
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            Some(selector),
            &NSString::from_str(&key.to_lowercase()),
        )
    };
    item.setKeyEquivalentModifierMask(flags);
    item
}
