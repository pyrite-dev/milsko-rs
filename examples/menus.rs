use milsko::prelude::*;

fn main() {
    let mut win = WindowBuilder::new()
        .width(400)
        .height(400)
        .name("Window")
        .build();

    let mut menu = MenuBuilder::new()
        .x(0)
        .y(0)
        .width(0)
        .height(0)
        .build(&mut win);

    let m = menu.add(None, "test 1");
    let m2 = menu.add(Some(&m), "test 2");
    menu.add(Some(&m2), "test 3");
    menu.add(Some(&m2), "test 4");
    menu.add(Some(&m2), "test 5");
    let m3 = menu.add(Some(&m), "test 6");
    menu.add(Some(&m3), "test 7");
    menu.add(Some(&m3), "test 8");
    let m4 = menu.add(Some(&m), "test 9");
    menu.add(Some(&m4), "test 10");
    let m5 = menu.add(Some(&m), "test 11");
    menu.add(Some(&m5), "test 12");
    menu.add(Some(&m5), "test 13");
    menu.add(None, "test 14");

    win.do_loop();
}
