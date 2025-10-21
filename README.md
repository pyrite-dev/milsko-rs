# milsko-rs

Safe bindings for the minimalist GUI library [milsko](https://github.com/pyrite-dev/milsko) to Rust.

Currently does not cover 100% of the library, but does cover enough widgets for example programs to be recreated. The build script also does not support Milsko's cross compilation features.

## Usage

```rs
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
```

<img width="677" height="509" alt="Image" src="https://github.com/user-attachments/assets/caee85e6-066a-46ef-9942-35ac0cf0c76c" />

More examples can be found in `examples`
