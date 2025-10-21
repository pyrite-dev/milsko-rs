use std::{collections::HashMap, ffi::c_void};

use crate::{
    ffi::{self, MwNpixmap, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct Image(MwWidget);

impl Widget for Image {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

pub struct ImageBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for ImageBuilder {
    type ResultingType = Image;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwImageClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl ImageBuilder {
    pub fn pixmap(&mut self, v: ffi::MwLLPixmap) -> &mut Self {
        self.set_void(
            unsafe { str::from_utf8_unchecked(MwNpixmap) },
            v as *mut c_void,
        )
    }
}

impl WidgetBuilder for ImageBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}

impl DependentWidgetBuilder for ImageBuilder {}
