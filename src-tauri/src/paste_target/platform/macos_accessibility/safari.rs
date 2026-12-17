use super::{
    attribute, string_value, value, AxUiElementRef, CFGetTypeID, CFRelease, CfStringRef, CfTypeRef,
};
use std::ptr;
use std::time::{Duration, Instant};

// Safari exposes the signed extension's button independently of the page and
// the localized label. Never traverse the web area or the popover's contents.
const ONEPASSWORD_BUTTON: &str = "WebExtension-com.1password.safari.extension (2BUA8C4S2C)";
const LOOKUP_BUDGET: Duration = Duration::from_millis(80);

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementGetTypeID() -> usize;
    fn AXUIElementSetMessagingTimeout(element: AxUiElementRef, seconds: f32) -> i32;
    fn AXUIElementGetAttributeValueCount(
        element: AxUiElementRef,
        key: CfStringRef,
        count: *mut isize,
    ) -> i32;
    fn AXUIElementCopyAttributeValues(
        element: AxUiElementRef,
        key: CfStringRef,
        index: isize,
        count: isize,
        values: *mut CfTypeRef,
    ) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFArrayGetCount(array: CfTypeRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CfTypeRef, index: isize) -> CfTypeRef;
}

// Only an observed empty button confirms closure. An unavailable window,
// missing toolbar, or failed AX request cannot disprove a previously open popup.
pub(crate) fn safari_onepassword_popup_open() -> Option<bool> {
    let target = super::super::macos::frontmost_application()?;
    if target.identifier != "com.apple.Safari"
        || !crate::platform_capabilities::accessibility_status().is_trusted
    {
        return None;
    }
    let deadline = Instant::now() + LOOKUP_BUDGET;
    unsafe {
        let app = super::AXUIElementCreateApplication(target.pid);
        if app.is_null() {
            return None;
        }
        let window = ready(app, deadline)
            .then(|| value(app, "AXFocusedWindow"))
            .flatten();
        CFRelease(app);
        let window = window?;
        let open = with_child(window, 24, deadline, "AXRole", "AXToolbar", |toolbar| {
            with_child(
                toolbar,
                64,
                deadline,
                "AXIdentifier",
                ONEPASSWORD_BUTTON,
                |button| popup_state(button, deadline),
            )
        });
        CFRelease(window);
        open
    }
}

unsafe fn popup_state(button: AxUiElementRef, deadline: Instant) -> Option<bool> {
    if !ready(button, deadline) {
        return None;
    }
    let key = attribute("AXChildren");
    if key.is_null() {
        return None;
    }
    // Copying children at index zero gives kAXErrorIllegalArgument for an
    // empty button. Query the count first to distinguish closure from failure.
    let mut count = 0;
    let status = AXUIElementGetAttributeValueCount(button, key, &mut count);
    CFRelease(key);
    if status != 0 {
        return None;
    }
    if count == 0 {
        return Some(false);
    }
    with_child(button, 4, deadline, "AXRole", "AXPopover", |_| Some(true))
}

unsafe fn ready(element: AxUiElementRef, deadline: Instant) -> bool {
    let remaining = deadline.saturating_duration_since(Instant::now());
    !remaining.is_zero()
        && !element.is_null()
        && CFGetTypeID(element) == AXUIElementGetTypeID()
        && AXUIElementSetMessagingTimeout(element, remaining.as_secs_f32()) == 0
}

unsafe fn with_child(
    element: AxUiElementRef,
    limit: isize,
    deadline: Instant,
    property: &str,
    expected: &str,
    inspect: impl FnOnce(AxUiElementRef) -> Option<bool>,
) -> Option<bool> {
    if !ready(element, deadline) {
        return None;
    }
    let key = attribute("AXChildren");
    if key.is_null() {
        return None;
    }
    let mut children = ptr::null();
    let status = AXUIElementCopyAttributeValues(element, key, 0, limit, &mut children);
    CFRelease(key);
    if status != 0 || children.is_null() {
        return None;
    }
    let mut result = None;
    for index in 0..CFArrayGetCount(children) {
        let child = CFArrayGetValueAtIndex(children, index);
        if !ready(child, deadline) {
            break;
        }
        if string_value(child, property).as_deref() == Some(expected) {
            result = inspect(child);
            break;
        }
    }
    CFRelease(children);
    result
}
