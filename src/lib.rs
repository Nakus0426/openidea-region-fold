//! Region Fold: fold or unfold all custom region comments in the active editor.

mod regions;

use openidea_plugin::{Error, Invocation, LogLevel, NotificationLevel, Plugin, Range, host, register_plugin};

const MAX_SELECTIONS_PER_CALL: usize = 1000;
const FOLD_SELECTION_ACTION: &str = "code.foldSelection";
const UNFOLD_ACTION: &str = "code.unfold";
const COMMAND_FOLD: &str = "fold-all-regions";
const COMMAND_UNFOLD: &str = "unfold-all-regions";

#[derive(Default)]
pub struct RegionFold;

impl Plugin for RegionFold {
    fn run_command(&mut self, id: &str, ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
        match id {
            COMMAND_FOLD => apply_regions(ctx, true),
            COMMAND_UNFOLD => apply_regions(ctx, false),
            _ => Err(Error::NotFound(format!("unknown command {id}"))),
        }
    }
}

register_plugin!(RegionFold);

fn apply_regions(ctx: &Invocation, collapse: bool) -> Result<Option<String>, Error> {
    let Some(editor) = ctx.editor() else {
        return Ok(None);
    };
    let language = editor.language();
    let text = editor.document()?.text;
    let regions = regions::find_regions(&text, &language);
    if regions.is_empty() {
        host::notify(NotificationLevel::Info, "Region Fold", &empty_message());
        return Ok(None);
    }

    let fold_ranges = regions::fold_ranges(&text, &regions);
    let targets: Vec<Range> = if collapse {
        fold_ranges.clone()
    } else {
        regions::unfold_carets(&text, &regions)
    };
    if targets.is_empty() {
        return Ok(None);
    }

    let saved = editor.selections()?;
    let action = if collapse { FOLD_SELECTION_ACTION } else { UNFOLD_ACTION };

    for chunk in targets.chunks(MAX_SELECTIONS_PER_CALL) {
        editor.set_selections(chunk)?;
        if let Err(e) = host::execute_command(action, None) {
            host::log(LogLevel::Error, &format!("{action} failed: {e}"));
            return Err(e);
        }
    }

    let restore = if collapse {
        regions::selections_outside_folds(&saved, &fold_ranges)
    } else {
        saved
    };
    if !restore.is_empty() {
        if let Err(e) = editor.set_selections(&restore) {
            host::log(LogLevel::Warn, &format!("could not restore selections: {e}"));
        }
    }
    Ok(None)
}

fn empty_message() -> String {
    let locale = host::locale();
    if locale.to_ascii_lowercase().starts_with("zh") {
        "当前文件没有自定义 Region 区域".to_owned()
    } else {
        "No custom folding regions in this file".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::Position;
    use openidea_plugin::mock::MockHost;
    use std::cell::RefCell;
    use std::rc::Rc;

    const SAMPLE: &str = "class Demo {\n    //region First\n    void a() {}\n    //endregion\n    void b() {}\n    //region Second\n    void c() {}\n    //endregion\n}\n";

    type Calls = Rc<RefCell<Vec<(String, Vec<Range>)>>>;

    fn install_with_editor(text: &str, language: &str, selections: &[(u32, u32, u32, u32)]) -> Rc<MockHost> {
        let host = MockHost::install().with_capabilities(&["editor.read", "ide.commands"]);
        host.open_editor("/project/Demo.java", language, text, selections);
        Rc::new(host)
    }

    fn record_commands(host: &Rc<MockHost>, calls: &Calls) {
        for id in [FOLD_SELECTION_ACTION, UNFOLD_ACTION] {
            let host_ref = Rc::clone(host);
            let calls_ref = Rc::clone(calls);
            let command_name = id.to_owned();
            host.on_command(id, move |_arg| {
                let editor = host_ref.invocation().editor().expect("editor open");
                let sels = editor.selections()?;
                calls_ref.borrow_mut().push((command_name.clone(), sels));
                Ok(None)
            });
        }
    }

    fn current_selections(host: &MockHost) -> Vec<Range> {
        host.invocation().editor().unwrap().selections().unwrap()
    }

    #[test]
    fn fold_all_regions_folds_only_regions_and_restores_caret() {
        let saved = [(4, 6, 4, 10)];
        let host = install_with_editor(SAMPLE, "java", &saved);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        record_commands(&host, &calls);

        let out = RegionFold.run_command(COMMAND_FOLD, &host.invocation(), None).unwrap();
        assert!(out.is_none());

        let calls = calls.borrow();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, FOLD_SELECTION_ACTION);
        assert_eq!(calls[0].1.len(), 2);
        assert_eq!(calls[0].1[0].start, Position::new(1, 4));
        assert_eq!(calls[0].1[0].end, Position::new(3, 15));
        assert_eq!(calls[0].1[1].start, Position::new(5, 4));
        assert_eq!(calls[0].1[1].end, Position::new(7, 15));
        drop(calls);

        let original: Vec<Range> = saved.iter().map(|&(a, b, c, d)| Range::new(Position::new(a, b), Position::new(c, d))).collect();
        assert_eq!(current_selections(&host), original);
        assert_eq!(host.editor_text(), SAMPLE);
    }

    #[test]
    fn unfold_all_regions_uses_unfold_action_with_header_carets() {
        let saved = [(3, 2, 3, 2)];
        let host = install_with_editor(SAMPLE, "java", &saved);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        record_commands(&host, &calls);

        RegionFold.run_command(COMMAND_UNFOLD, &host.invocation(), None).unwrap();

        let calls = calls.borrow();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, UNFOLD_ACTION);
        assert_eq!(calls[0].1, vec![
            Range::new(Position::new(1, 5), Position::new(1, 5)),
            Range::new(Position::new(5, 5), Position::new(5, 5)),
        ]);
        drop(calls);

        assert_eq!(current_selections(&host)[0], Range::new(Position::new(3, 2), Position::new(3, 2)));
    }

    #[test]
    fn no_regions_returns_localized_message_without_commands() {
        let host = install_with_editor("class A {}\n", "java", &[(0, 0, 0, 0)]);
        host.set_locale("zh-CN");
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        record_commands(&host, &calls);

        let out = RegionFold.run_command(COMMAND_FOLD, &host.invocation(), None).unwrap();
        assert_eq!(out, None);
        assert_eq!(host.notifications().len(), 1);
        assert_eq!(host.notifications()[0].body, "当前文件没有自定义 Region 区域");
        assert!(calls.borrow().is_empty());
    }

    #[test]
    fn missing_capabilities_are_enforced() {
        let host_no_read = MockHost::install().with_capabilities(&["ide.commands"]);
        host_no_read.open_editor("/project/A.java", "java", SAMPLE, &[(0, 0, 0, 0)]);
        let mut plugin = RegionFold;
        let err = plugin.run_command(COMMAND_FOLD, &host_no_read.invocation(), None).unwrap_err();
        assert!(matches!(err, Error::Denied(_)));
        drop(host_no_read);

        let host_no_cmd = MockHost::install().with_capabilities(&["editor.read"]);
        host_no_cmd.open_editor("/project/A.java", "java", SAMPLE, &[(0, 0, 0, 0)]);
        let err = plugin.run_command(COMMAND_FOLD, &host_no_cmd.invocation(), None).unwrap_err();
        assert!(matches!(err, Error::Denied(_)));
    }

    #[test]
    fn selections_above_1000_are_chunked() {
        let mut text = String::new();
        for i in 0..1001 {
            text.push_str(&format!("//region r{i}\nbody\n//endregion\n"));
        }
        let host = install_with_editor(&text, "java", &[(0, 0, 0, 0)]);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        record_commands(&host, &calls);

        RegionFold.run_command(COMMAND_FOLD, &host.invocation(), None).unwrap();
        RegionFold.run_command(COMMAND_UNFOLD, &host.invocation(), None).unwrap();

        let calls = calls.borrow();
        assert_eq!(calls.len(), 4);
        assert_eq!(calls[0].1.len(), 1000);
        assert_eq!(calls[1].1.len(), 1);
        assert_eq!(calls[2].1.len(), 1000);
        assert_eq!(calls[3].1.len(), 1);
        assert_eq!(calls[2].0, UNFOLD_ACTION);
    }

    #[test]
    fn unknown_command_is_not_found() {
        let host = install_with_editor(SAMPLE, "java", &[(0, 0, 0, 0)]);
        let err = RegionFold.run_command("nope", &host.invocation(), None).unwrap_err();
        assert!(matches!(err, Error::NotFound(_)));
    }
}
