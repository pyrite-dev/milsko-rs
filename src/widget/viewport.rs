use std::collections::HashMap;

use crate::{
    ffi::{self, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct Viewport(MwWidget);

impl Viewport {
    pub fn set_size(&mut self, width: i32, height: i32) {
        unsafe {
            widget_execute!(self, "mwViewportSetSize", (), width, height);
        }
    }
}

impl Widget for Viewport {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}
impl Drop for Viewport {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}
pub struct ViewportBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilder for ViewportBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}

impl WidgetBuilderPrivate for ViewportBuilder {
    type ResultingType = Viewport;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwViewportClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}
impl DependentWidgetBuilder for ViewportBuilder {}
