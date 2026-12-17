#[cfg(target_os = "macos")]
pub(crate) fn clipboard_change_marker() -> Option<i64> {
    use objc::runtime::Object;
    use objc::{msg_send, sel, sel_impl};

    objc::rc::autoreleasepool(|| unsafe {
        let pasteboard: *mut Object = msg_send![objc::class!(NSPasteboard), generalPasteboard];
        if pasteboard.is_null() {
            return None;
        }
        let change_count: isize = msg_send![pasteboard, changeCount];
        i64::try_from(change_count).ok()
    })
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn clipboard_change_marker() -> Option<i64> {
    None
}

#[cfg(target_os = "macos")]
pub(crate) fn clipboard_has_skip_marker() -> bool {
    use objc::runtime::Object;
    use objc::{msg_send, sel, sel_impl};

    objc::rc::autoreleasepool(|| unsafe {
        let pasteboard: *mut Object = msg_send![objc::class!(NSPasteboard), generalPasteboard];
        pasteboard_has_skip_marker(pasteboard)
    })
}

#[cfg(target_os = "macos")]
fn pasteboard_has_skip_marker(pasteboard: *mut objc::runtime::Object) -> bool {
    use objc::runtime::{Object, BOOL, NO};
    use objc::{msg_send, sel, sel_impl};

    if pasteboard.is_null() {
        return true;
    }
    unsafe {
        let types: *mut Object = msg_send![pasteboard, types];
        if types.is_null() {
            return true;
        }
        [
            c"org.nspasteboard.ConcealedType",
            c"org.nspasteboard.TransientType",
            c"com.agilebits.onepassword",
        ]
        .iter()
        .any(|marker| {
            let name: *mut Object = msg_send![
                objc::class!(NSString),
                stringWithUTF8String: marker.as_ptr()
            ];
            let found: BOOL = msg_send![types, containsObject: name];
            found != NO
        })
    }
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn clipboard_has_skip_marker() -> bool {
    false
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    #[test]
    fn reads_markers_from_an_isolated_macos_pasteboard() {
        use super::pasteboard_has_skip_marker;
        use objc::rc::autoreleasepool;
        use objc::runtime::{Object, BOOL, NO};
        use objc::{msg_send, sel, sel_impl};

        autoreleasepool(|| unsafe {
            let content: *mut Object = msg_send![
                objc::class!(NSString),
                stringWithUTF8String: c"synthetic-test-value".as_ptr()
            ];
            let plain_type: *mut Object = msg_send![
                objc::class!(NSString),
                stringWithUTF8String: c"public.utf8-plain-text".as_ptr()
            ];
            for marker in [
                "org.nspasteboard.ConcealedType",
                "org.nspasteboard.TransientType",
                "com.agilebits.onepassword",
            ] {
                let board: *mut Object =
                    msg_send![objc::class!(NSPasteboard), pasteboardWithUniqueName];
                assert!(!board.is_null());
                let _: isize = msg_send![board, clearContents];
                let plain_set: BOOL = msg_send![board, setString: content forType: plain_type];
                assert_ne!(plain_set, NO);
                assert!(!pasteboard_has_skip_marker(board));

                let marker = std::ffi::CString::new(marker).unwrap();
                let marker_type: *mut Object = msg_send![
                    objc::class!(NSString),
                    stringWithUTF8String: marker.as_ptr()
                ];
                let marker_set: BOOL = msg_send![board, setString: content forType: marker_type];
                assert_ne!(marker_set, NO);
                assert!(pasteboard_has_skip_marker(board));
                let _: () = msg_send![board, releaseGlobally];
            }
        });
    }
}
