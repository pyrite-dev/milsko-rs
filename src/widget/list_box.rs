use std::collections::HashMap;

use crate::{
    ffi::{self, MwNleftPadding, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct ListBox(MwWidget);

impl Widget for ListBox {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}

impl Drop for ListBox {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

pub struct ListBoxBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for ListBoxBuilder {
    type ResultingType = ListBox;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwListBoxClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl WidgetBuilder for ListBoxBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}

impl ListBoxBuilder {
    pub fn left_padding(&mut self, v: i32) -> &mut Self {
        self.set_integer(unsafe { str::from_utf8_unchecked(MwNleftPadding) }, v)
    }
}
impl DependentWidgetBuilder for ListBoxBuilder {}
