use crate::harness::{install_test_globals, keys, open_fixture, settle_visual};
use gpui::{TestAppContext, VisualContext, VisualTestContext};
use jayjay_gpui::platform::MOD_KEY;
use jayjay_gpui::ui::text_area::TextArea;
use jayjay_gpui::windows::command_palette::CommandPalette;
use jj_test::LinearFixture;

/// Keys pressed after typing `alpha beta gamma`, and the text once `|` is typed at the caret or over the selection.
fn editing_cases() -> Vec<(String, &'static str)> {
    let word = if MOD_KEY == "cmd" { "alt" } else { "ctrl" };
    let mut cases = vec![
        ("shift-home".to_owned(), "|"),
        ("home shift-end".to_owned(), "|"),
        ("shift-backspace".to_owned(), "alpha beta gamm|"),
        ("home shift-delete".to_owned(), "|lpha beta gamma"),
        (format!("{word}-left"), "alpha beta |gamma"),
        (format!("home {word}-right"), "alpha| beta gamma"),
        (format!("{word}-shift-left"), "alpha beta |"),
        (format!("home {word}-shift-right"), "| beta gamma"),
        (format!("{word}-backspace"), "alpha beta |"),
    ];
    if MOD_KEY != "cmd" {
        cases.extend([
            ("home ctrl-delete".to_owned(), "| beta gamma"),
            ("ctrl-home".to_owned(), "|alpha beta gamma"),
            ("home ctrl-end".to_owned(), "alpha beta gamma|"),
            ("ctrl-shift-home".to_owned(), "|"),
            ("home ctrl-shift-end".to_owned(), "|"),
        ]);
    }
    cases
}

/// Runs every case against one input and reports them together, so a missing key shows up by name.
fn mismatches(
    cx: &mut VisualTestContext,
    mut reset: impl FnMut(&mut VisualTestContext),
    mut text: impl FnMut(&mut VisualTestContext) -> String,
) -> Vec<String> {
    editing_cases()
        .into_iter()
        .filter_map(|(pressed, expected)| {
            reset(cx);
            cx.simulate_input("alpha beta gamma");
            keys(cx, &pressed);
            cx.simulate_input("|");
            let actual = text(cx);
            (actual != expected).then(|| format!("{pressed}: {actual:?}, expected {expected:?}"))
        })
        .collect()
}

#[gpui::test]
fn single_line_inputs_edit_by_word_and_line(cx: &mut TestAppContext) {
    install_test_globals(cx);
    let (palette, cx) = cx.add_window_view(|_, cx| CommandPalette::new("".into(), None, cx));
    cx.focus(&palette);

    let failed = mismatches(
        cx,
        |cx| keys(cx, "secondary-a backspace"),
        |cx| palette.read_with(cx, |palette, _| palette.query_text().to_owned()),
    );

    assert!(failed.is_empty(), "{failed:#?}");
}

#[gpui::test]
fn text_areas_edit_by_word_and_line(cx: &mut TestAppContext) {
    install_test_globals(cx);
    let (input, cx) = cx.add_window_view(|_, cx| TextArea::new("", "Message", true, 80., cx));
    cx.focus(&input);

    let failed = mismatches(
        cx,
        |cx| keys(cx, "secondary-a backspace"),
        |cx| input.read_with(cx, |input, _| input.text().to_owned()),
    );

    assert!(failed.is_empty(), "{failed:#?}");
}

#[gpui::test]
fn the_file_filter_deletes_a_word_and_replaces_a_selected_line(cx: &mut TestAppContext) {
    let word = if MOD_KEY == "cmd" { "alt" } else { "ctrl" };
    let fixture = LinearFixture::build();
    fixture.add_tracked_working_copy_edits();
    let (view, cx) = open_fixture(&fixture, cx);
    let button = cx
        .debug_bounds("toggle-file-filter")
        .expect("filter button");
    cx.simulate_click(button.center(), Default::default());
    settle_visual(cx);
    let listed = |cx: &mut VisualTestContext| {
        settle_visual(cx);
        view.read_with(cx, |view, cx| view.visible_file_paths(cx))
    };

    cx.simulate_input("wip1.zzz");
    assert!(listed(cx).is_empty());
    keys(cx, &format!("{word}-backspace"));
    assert_eq!(listed(cx), ["wip1.txt"]);

    keys(cx, "shift-home");
    cx.simulate_input("feature");
    assert_eq!(listed(cx), ["feature.txt"]);
}
