use std::collections::HashMap;

use crate::{
    ffi::{self, MwNchecked, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct CheckBox(MwWidget);

impl Widget for CheckBox {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}
impl Drop for CheckBox {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}
pub struct CheckBoxBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for CheckBoxBuilder {
    type ResultingType = CheckBox;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwCheckBoxClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl CheckBoxBuilder {
    pub fn checked(&mut self, v: bool) -> &mut Self {
        self.set_integer(unsafe { str::from_utf8_unchecked(MwNchecked) }, v as i32)
    }
}

impl WidgetBuilder for CheckBoxBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}

impl DependentWidgetBuilder for CheckBoxBuilder {}
