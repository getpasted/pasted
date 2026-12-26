use std::ffi::{c_char, CString};
use std::sync::Mutex;

unsafe extern "C" {
    fn pasted_semantic_available() -> i32;
    fn pasted_semantic_scores(input: *const c_char, output: *mut f64, count: usize) -> i32;
}

pub(super) fn available() -> bool {
    // SAFETY: The linked Swift probe takes no arguments and returns an Int32.
    unsafe { pasted_semantic_available() == 1 }
}

pub(super) fn scores(query: &str, texts: &[&str]) -> Option<Vec<f64>> {
    // Serialize model use across the HUD and the main window.
    static MODEL: Mutex<()> = Mutex::new(());
    let _guard = MODEL.lock().ok()?;
    let input = CString::new(serde_json::to_vec(&(query, texts)).ok()?).ok()?;
    let mut output = vec![0.0; texts.len()];
    // SAFETY: The C string and count doubles live throughout this synchronous
    // call. Swift verifies the count before writing and retains neither pointer.
    let ok = unsafe { pasted_semantic_scores(input.as_ptr(), output.as_mut_ptr(), output.len()) };
    (ok == 1).then_some(output)
}
