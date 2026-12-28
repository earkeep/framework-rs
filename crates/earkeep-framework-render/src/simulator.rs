//! The Metal of the iOS simulator, which ends the app where that of an iPhone says no.

use std::sync::Once;

use objc2::{
    runtime::{AnyObject, Imp, Sel},
    sel,
};
use objc2_metal::MTLCreateSystemDefaultDevice;

/// When wgpu 31 opens a GPU it tries out indirect command buffers, and does without them if there are none. The simulator
/// has the method that makes one, but an assertion in it ends the app. From now on it makes none.
pub fn without_indirect_commands() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let Some(device) = MTLCreateSystemDefaultDevice() else { return };
        let device: &AnyObject = device.as_ref();
        let making = sel!(newIndirectCommandBufferWithDescriptor:maxCommandCount:options:);
        if let Some(method) = device.class().instance_method(making) {
            // SAFETY: `none` takes what the method takes, and the method may return nil. Nothing uses a GPU yet.
            unsafe { method.set_implementation(std::mem::transmute::<Making, Imp>(none)) };
        }
    });
}

type Making = extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject, usize, usize) -> *mut AnyObject;
extern "C-unwind" fn none(_: &AnyObject, _: Sel, _: *mut AnyObject, _: usize, _: usize) -> *mut AnyObject {
    std::ptr::null_mut()
}
