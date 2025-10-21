use std::collections::HashMap;

use crate::{
    ffi::{self, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};
pub struct Frame(MwWidget);
impl Widget for Frame {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}
impl Drop for Frame {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}
pub struct FrameBuilder(HashMap<String, ApplyItem>);
impl DependentWidgetBuilder for FrameBuilder {}

impl WidgetBuilderPrivate for FrameBuilder {
    type ResultingType = Frame;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwFrameClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl WidgetBuilder for FrameBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}
