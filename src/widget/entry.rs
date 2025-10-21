use std::collections::HashMap;

use crate::{
    ffi::{self, MwNtext, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct Entry(MwWidget);

impl Widget for Entry {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}
impl Drop for Entry {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

pub struct EntryBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for EntryBuilder {
    type ResultingType = Entry;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwEntryClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl EntryBuilder {
    pub fn text(&mut self, v: String) -> &mut Self {
        self.set_text(unsafe { str::from_utf8_unchecked(MwNtext) }, v)
    }
}

impl WidgetBuilder for EntryBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}

impl DependentWidgetBuilder for EntryBuilder {}

pub struct NumberEntry(MwWidget);

impl Widget for NumberEntry {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}

impl Drop for NumberEntry {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

pub struct NumberEntryBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for NumberEntryBuilder {
    type ResultingType = NumberEntry;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwNumberEntryClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl WidgetBuilder for NumberEntryBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}

impl DependentWidgetBuilder for NumberEntryBuilder {}
