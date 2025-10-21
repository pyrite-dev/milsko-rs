use std::collections::HashMap;

use crate::{
    ffi::{self, MwALIGNMENT, MwNalignment, MwNbold, MwNtext, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct Label(MwWidget);

impl Widget for Label {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}

impl Drop for Label {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

pub struct LabelBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for LabelBuilder {
    type ResultingType = Label;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwLabelClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl LabelBuilder {
    pub fn text(&mut self, v: impl Into<String>) -> &mut Self {
        self.set_text(unsafe { str::from_utf8_unchecked(MwNtext) }, v.into())
    }
    pub fn alignment(&mut self, v: MwALIGNMENT) -> &mut Self {
        self.set_integer(unsafe { str::from_utf8_unchecked(MwNalignment) }, v as i32)
    }
    pub fn bold(&mut self, v: bool) -> &mut Self {
        self.set_integer(unsafe { str::from_utf8_unchecked(MwNbold) }, v as i32)
    }
}

impl WidgetBuilder for LabelBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}
impl DependentWidgetBuilder for LabelBuilder {}
