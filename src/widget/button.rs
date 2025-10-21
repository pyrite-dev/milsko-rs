use std::{collections::HashMap, ffi::c_void};

use crate::{
    ffi::{self, MwNpixmap, MwNtext, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};
pub struct Button(MwWidget);

impl Widget for Button {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}
impl Drop for Button {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}
pub struct ButtonBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for ButtonBuilder {
    type ResultingType = Button;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwButtonClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl ButtonBuilder {
    pub fn pixmap(&mut self, v: ffi::MwLLPixmap) -> &mut Self {
        self.set_void(
            unsafe { str::from_utf8_unchecked(MwNpixmap) },
            v as *mut c_void,
        )
    }

    pub fn text(&mut self, v: impl Into<String>) -> &mut Self {
        self.set_text(unsafe { str::from_utf8_unchecked(MwNtext) }, v.into())
    }
}
impl WidgetBuilder for ButtonBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}

impl DependentWidgetBuilder for ButtonBuilder {}
