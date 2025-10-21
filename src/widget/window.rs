use std::{collections::HashMap, ffi::c_void};

use crate::{
    ffi::{self, MwNiconPixmap, MwNmain, MwNsizeHints, MwNtitle, MwWidget},
    widget::{
        ApplyItem, TopLevelWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct Window(MwWidget);

impl Window {
    pub fn make_borderless(&mut self, borderless: bool) {
        unsafe { widget_execute!(self, "mwWindowMakeBorderless", (), borderless as i32) }
    }
}

impl Widget for Window {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

pub struct WindowBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for WindowBuilder {
    type ResultingType = Window;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwWindowClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl WindowBuilder {
    pub fn title(&mut self, v: String) -> &mut Self {
        self.set_text(unsafe { std::str::from_utf8_unchecked(MwNtitle) }, v)
    }
    pub fn main(&mut self, v: i32) -> &mut Self {
        self.set_integer(unsafe { str::from_utf8_unchecked(MwNmain) }, v)
    }
    pub fn icon_pixmap(&mut self, v: ffi::MwLLPixmap) -> &mut Self {
        self.set_void(
            unsafe { str::from_utf8_unchecked(MwNiconPixmap) },
            v as *mut c_void,
        )
    }
    pub fn size_hints(&mut self, v: &mut ffi::MwSizeHints) -> &mut Self {
        self.set_void(
            unsafe { str::from_utf8_unchecked(MwNsizeHints) },
            v as *mut ffi::MwSizeHints as *mut c_void,
        )
    }
}

impl WidgetBuilder for WindowBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}
impl TopLevelWidgetBuilder for WindowBuilder {}
