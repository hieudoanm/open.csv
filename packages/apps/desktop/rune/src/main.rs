use open_csv_sheet::{state::State, theme, view};
use rune::{App, AppSpec, Cx, El, KeyEvent};

fn view_fn(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let kit = theme::linear_kit(dark);
    view::view(s, &kit)
}

fn on_key(s: &mut State, ev: &KeyEvent, _: &mut rune::Tx) -> bool {
    if ev.is_command('s') {
        if ev.mods.shift {
            s.save_as_prompting();
        } else {
            s.save_prompting();
        }
        return true;
    }
    if ev.is_command('o') {
        s.open_prompting();
        return true;
    }
    if ev.is_command('n') {
        s.new_sheet();
        return true;
    }
    if ev.is_command('z') {
        if ev.mods.shift {
            s.redo();
        } else {
            s.undo();
        }
        return true;
    }
    false
}

fn main() {
    let path = std::env::args().nth(1).map(std::path::PathBuf::from);
    let spec = AppSpec {
        on_key: Some(on_key),
        min_size: Some((720.0, 420.0)),
        ..AppSpec::without_init("open-csv Sheet", (1100.0, 700.0), view_fn)
    };
    App::new(spec)
        .init(move || {
            let mut s = State::new();
            if let Some(p) = path {
                let _ = s.open(&p);
            }
            s
        })
        .run();
}
