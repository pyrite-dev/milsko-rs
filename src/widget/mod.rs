use std::{
    ffi::{CStr, CString},
    os::raw::c_void,
    ptr::null_mut,
};

use crate::{
    ffi::{self, MwWidget, jmp_buf},
    widget::private::WidgetBuilderPrivate,
};

#[doc(hidden)]
pub enum ApplyItem {
    Int(i32),
    UInt(u32),
    Text(String),
    User(ffi::MwUserHandler),
    Void(*mut c_void),
}

#[allow(dead_code)]
impl ApplyItem {
    fn int(&self) -> i32 {
        if let ApplyItem::Int(int) = self {
            return *int;
        } else {
            panic!("not an int");
        }
    }
    fn uint(&self) -> u32 {
        if let ApplyItem::UInt(int) = self {
            return *int;
        } else {
            panic!("not an uint");
        }
    }
    fn text(&self) -> String {
        if let ApplyItem::Text(text) = self {
            return text.clone();
        } else {
            panic!("not an text");
        }
    }
    fn user(&self) -> ffi::MwUserHandler {
        if let ApplyItem::User(user) = self {
            return *user;
        } else {
            panic!("not an user");
        }
    }
    fn void(&self) -> *mut c_void {
        if let ApplyItem::Void(void) = self {
            return *void;
        } else {
            panic!("not an user");
        }
    }
}

pub(super) mod private {
    use std::{collections::HashMap, ffi::CString, ptr::null_mut};

    use crate::{
        ffi::{self, MwWidget},
        widget::{ApplyItem, Widget},
    };

    pub trait WidgetBuilderPrivate {
        type ResultingType: super::Widget;

        fn class() -> ffi::MwClass;

        fn apply_items<'a>(&'a mut self) -> &'a mut HashMap<String, ApplyItem>;

        fn build(&mut self, parent: MwWidget) -> Self::ResultingType {
            let items = self.apply_items();

            let x = items
                .get("___milsko_rs_x___")
                .unwrap_or(&ApplyItem::Int(ffi::MwDEFAULT as i32))
                .int();
            let y = items
                .get("___milsko_rs_y___")
                .unwrap_or(&ApplyItem::Int(ffi::MwDEFAULT as i32))
                .int();
            let width = items
                .get("___milsko_rs_width___")
                .unwrap_or(&ApplyItem::UInt(ffi::MwDEFAULT))
                .uint();

            let height = items
                .get("___milsko_rs_height___")
                .unwrap_or(&ApplyItem::UInt(ffi::MwDEFAULT))
                .uint();

            let name = items
                .get("___milsko_rs_name___")
                .unwrap_or(&ApplyItem::Text(String::new()))
                .text();

            let c_name = CString::new(name).unwrap();

            let handle = unsafe {
                ffi::MwCreateWidget(Self::class(), c_name.as_ptr(), parent, x, y, width, height)
            };

            assert!(!handle.is_null());

            for (k, v) in items {
                let k = CString::new(k.clone().replace("\0", "")).unwrap();
                unsafe {
                    match v {
                        ApplyItem::Int(v) => {
                            ffi::MwSetInteger(handle, k.as_ptr(), *v);
                        }
                        ApplyItem::Text(v) => {
                            let c_v = CString::new(v.clone()).unwrap();
                            ffi::MwSetText(handle, k.as_ptr(), c_v.as_ptr());
                        }
                        ApplyItem::User(_v) => {
                            unimplemented!()
                            // ffi::MwSetUser(handle, k.as_ptr(), *v);
                        }
                        ApplyItem::Void(v) => {
                            ffi::MwSetVoid(handle, k.as_ptr(), *v);
                        }
                        _ => {}
                    }
                }
            }

            return unsafe { Self::ResultingType::from_raw(handle) };
        }
    }
}

pub trait TopLevelWidgetBuilder: WidgetBuilderPrivate + WidgetBuilder {
    fn build(&mut self) -> Self::ResultingType {
        WidgetBuilderPrivate::build(self, null_mut())
    }
}

pub trait DependentWidgetBuilder: WidgetBuilderPrivate + WidgetBuilder {
    fn build(&mut self, widget: &mut impl Widget) -> Self::ResultingType {
        WidgetBuilderPrivate::build(self, unsafe { widget.inner() })
    }
}

pub trait WidgetBuilder: WidgetBuilderPrivate {
    fn new() -> Self;

    fn set_integer(&mut self, k: impl Into<String>, v: i32) -> &mut Self {
        self.apply_items().insert(k.into(), ApplyItem::Int(v));
        self
    }
    fn set_text(&mut self, k: impl Into<String>, v: String) -> &mut Self {
        self.apply_items().insert(k.into(), ApplyItem::Text(v));
        self
    }
    fn set_user(&mut self, k: impl Into<String>, v: ffi::MwUserHandler) -> &mut Self {
        self.apply_items().insert(k.into(), ApplyItem::User(v));
        self
    }
    fn set_void(&mut self, k: impl Into<String>, v: *mut c_void) -> &mut Self {
        self.apply_items().insert(k.into(), ApplyItem::Void(v));
        self
    }

    fn x(&mut self, x: i32) -> &mut Self {
        self.set_integer("___milsko_rs_x___", x)
    }
    fn y(&mut self, y: i32) -> &mut Self {
        self.set_integer("___milsko_rs_y___", y)
    }
    fn width(&mut self, w: u32) -> &mut Self {
        self.apply_items()
            .insert("___milsko_rs_width___".to_string(), ApplyItem::UInt(w));
        self
    }
    fn height(&mut self, h: u32) -> &mut Self {
        self.apply_items()
            .insert("___milsko_rs_height___".to_string(), ApplyItem::UInt(h));
        self
    }
    fn name(&mut self, name: impl Into<String>) -> &mut Self {
        self.set_text("___milsko_rs_name___", name.into())
    }
}

pub trait Widget {
    /// Create the Widget from a raw pointer.
    ///
    /// SAFETY: `raw` not guaranteed to be a valid pointer.
    unsafe fn from_raw(raw: MwWidget) -> Self
    where
        Self: Sized;
    /// Get the Widget's raw pointer.
    ///
    /// SAFETY: Return value not guaranteed to be a valid pointer.
    unsafe fn inner(&self) -> MwWidget;

    /// Destroy the Widget's inner pointer. You should never need to call this as this is automatically called in Widget's Drop impl.
    ///
    /// SAFETY: The Widget will not be safe to use after this.
    unsafe fn destroy(&mut self) {
        unsafe { ffi::MwDestroyWidget(self.inner()) };
    }

    // fn widget_execute(&self, func_name: impl Into<String>, out: *mut c_void, ...);

    fn do_loop(&self) {
        unsafe { ffi::MwLoop(self.inner()) };
    }
    fn step(&self) {
        unsafe { ffi::MwStep(self.inner()) };
    }
    fn pending(&self) -> bool {
        unsafe { ffi::MwPending(self.inner()) != 0 }
    }
    fn set_integer(&self, key: impl Into<String>, n: i32) {
        let c_key = CString::new(key.into()).unwrap();
        unsafe {
            ffi::MwSetInteger(self.inner(), c_key.as_ptr(), n);
        }
    }
    fn set_text(&self, key: impl Into<String>, value: impl Into<String>) {
        let c_key = CString::new(key.into()).unwrap();
        let c_value = CString::new(value.into()).unwrap();
        unsafe {
            ffi::MwSetText(self.inner(), c_key.as_ptr(), c_value.as_ptr());
        }
    }
    fn set_void(&self, key: impl Into<String>, value: *mut c_void) {
        let c_key = CString::new(key.into()).unwrap();
        unsafe {
            ffi::MwSetVoid(self.inner(), c_key.as_ptr(), value);
        }
    }
    fn get_integer(&self, key: impl Into<String>) -> i32 {
        let c_key = CString::new(key.into()).unwrap();
        unsafe { ffi::MwGetInteger(self.inner(), c_key.as_ptr()) }
    }
    fn get_text(&self, key: impl Into<String>) -> String {
        let c_key = CString::new(key.into()).unwrap();
        let c_text = unsafe { CStr::from_ptr(ffi::MwGetText(self.inner(), c_key.as_ptr())) };
        c_text.to_string_lossy().to_string()
    }
    fn get_void(&self, key: impl Into<String>) -> *mut c_void {
        let c_key = CString::new(key.into()).unwrap();
        unsafe { ffi::MwGetVoid(self.inner(), c_key.as_ptr()) }
    }
    fn set_default(&self) {
        unsafe {
            ffi::MwSetDefault(self.inner());
        }
    }
    // fn va_apply(&self, ...);
    fn add_user_handler(
        &self,
        key: impl Into<String>,
        handler: ffi::MwUserHandler,
        user_data: *mut c_void,
    ) {
        let c_key = CString::new(key.into()).unwrap();
        unsafe {
            ffi::MwAddUserHandler(self.inner(), c_key.as_ptr(), handler, user_data);
        }
    }
    fn dispatch_user_handler(&self, key: impl Into<String>, handler_data: *mut c_void) {
        let c_key = CString::new(key.into()).unwrap();
        unsafe {
            ffi::MwDispatchUserHandler(self.inner(), c_key.as_ptr(), handler_data);
        }
    }
    fn dispatch_error(&self, code: i32, message: impl Into<String>) {
        let c_message = CString::new(message.into()).unwrap();
        unsafe {
            ffi::MwDispatchError(code, c_message.as_ptr());
        }
    }

    fn force_render(&self, ptr: Option<*mut c_void>) {
        match ptr {
            Some(a) => unsafe {
                ffi::MwForceRender2(self.inner(), a);
            },
            None => unsafe {
                ffi::MwForceRender(self.inner());
            },
        }
    }
    fn add_tick_list(&self) {
        unsafe {
            ffi::MwAddTickList(self.inner());
        }
    }
    fn focus(&self) {
        unsafe {
            ffi::MwFocus(self.inner());
        }
    }
    fn grab_pointer(&self, toggle: bool) {
        unsafe {
            ffi::MwGrabPointer(self.inner(), toggle as i32);
        }
    }
    fn hide_cursor(&self) {
        unsafe {
            ffi::MwHideCursor(self.inner());
        }
    }
}

#[macro_export]
macro_rules! widget_execute {
    ($widget: ident, $str:literal, $expected: ty) => {
        widget_execute!($widget, $str, $expected, 0)
    };
    ($widget: ident, $str:literal, $expected: ty, $($es:expr),+) => {{
        use std::mem::MaybeUninit;
        use std::ffi::c_void;
        use std::ffi::CString;
        use crate::widget::Widget;

        || -> $expected {
            let mut out: MaybeUninit<$expected> = MaybeUninit::uninit();
            let func_name = CString::new($str).unwrap();
            crate::ffi::MwWidgetExecute($widget.inner(), func_name.as_ptr(), out.as_mut_ptr() as *mut c_void, $($es),+);
            return out.assume_init();
        }()
    }};
}

pub mod button;
pub mod checkbox;
pub mod entry;
pub mod frame;
pub mod image;
pub mod label;
pub mod list_box;
pub mod menu;
pub mod scrollbar;
pub mod viewport;
pub mod window;
