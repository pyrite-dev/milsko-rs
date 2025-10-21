use std::collections::HashMap;

use crate::{
    ffi::{self, MwNareaShown, MwNmaxValue, MwNminValue, MwNorientation, MwORIENTATION, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct ScrollBar(MwWidget);

impl ScrollBar {
    pub fn get_visible_width(&self) -> i32 {
        unsafe { widget_execute!(self, "mwScrollBarGetVisibleLength", i32) }
    }
}

impl Widget for ScrollBar {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}
impl Drop for ScrollBar {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}
pub struct ScrollBarBuilder(HashMap<String, ApplyItem>);

impl ScrollBarBuilder {
    pub fn area_shown(&mut self, v: i32) -> &mut Self {
        self.set_integer(unsafe { str::from_utf8_unchecked(MwNareaShown) }, v)
    }
    pub fn min_value(&mut self, v: i32) -> &mut Self {
        self.set_integer(unsafe { str::from_utf8_unchecked(MwNminValue) }, v)
    }
    pub fn max_value(&mut self, v: i32) -> &mut Self {
        self.set_integer(unsafe { str::from_utf8_unchecked(MwNmaxValue) }, v)
    }
    pub fn orientation(&mut self, v: MwORIENTATION) -> &mut Self {
        self.set_integer(
            unsafe { str::from_utf8_unchecked(MwNorientation) },
            v as i32,
        )
    }
}

impl WidgetBuilderPrivate for ScrollBarBuilder {
    type ResultingType = ScrollBar;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwScrollBarClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl WidgetBuilder for ScrollBarBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}
impl DependentWidgetBuilder for ScrollBarBuilder {}
