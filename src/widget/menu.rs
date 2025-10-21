use std::{collections::HashMap, ffi::CString, mem::ManuallyDrop, ptr::null_mut};

use crate::{
    ffi::{self, MwWidget},
    widget::{
        ApplyItem, DependentWidgetBuilder, Widget, WidgetBuilder, private::WidgetBuilderPrivate,
    },
};

pub struct Menu(MwWidget);

impl Menu {
    pub fn add(&mut self, menu: Option<&Menu>, st: &str) -> ManuallyDrop<Self> {
        let c_str = CString::new(st).unwrap();

        let inner = match menu {
            Some(a) => unsafe { a.inner() },
            None => null_mut(),
        };
        let ptr = c_str.as_ptr();

        let menu = unsafe { widget_execute!(self, "mwMenuAdd", MwWidget, inner, ptr) };

        assert!(!menu.is_null());
        assert!(menu.is_aligned());

        std::mem::ManuallyDrop::new(unsafe { Self::from_raw(menu) })
    }
}

impl Widget for Menu {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

pub struct MenuBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for MenuBuilder {
    type ResultingType = Menu;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwMenuClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}
impl WidgetBuilder for MenuBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}
impl DependentWidgetBuilder for MenuBuilder {}

pub struct SubMenu(MwWidget);

// impl SubMenu {
//     pub fn appear(&self, menu: Menu, point: Vec<MwPoint>) {
//         let menu = unsafe { menu.inner() };
//         let point = point.as_ptr();
//     }
// }

impl Widget for SubMenu {
    unsafe fn inner(&self) -> MwWidget {
        self.0
    }

    unsafe fn from_raw(w: MwWidget) -> Self {
        Self(w)
    }
}

impl Drop for SubMenu {
    fn drop(&mut self) {
        unsafe {
            self.destroy();
        }
    }
}

pub struct SubMenuBuilder(HashMap<String, ApplyItem>);

impl WidgetBuilderPrivate for SubMenuBuilder {
    type ResultingType = SubMenu;

    fn class() -> ffi::MwClass {
        unsafe { ffi::MwScrollBarClass }
    }

    fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem> {
        &mut self.0
    }
}

impl WidgetBuilder for SubMenuBuilder {
    fn new() -> Self {
        Self(HashMap::new())
    }
}
impl DependentWidgetBuilder for SubMenuBuilder {}
