use milsko::prelude::*;

fn main() {
    let mut win = WindowBuilder::new().width(640).height(480).build();

    let text = LabelBuilder::new()
        .text("Hello world!")
        .x(0)
        .y(0)
        .width(640)
        .height(480)
        .build(&mut win);

    win.do_loop();
}
