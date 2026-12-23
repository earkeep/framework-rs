//! The kit does not take the shared components from `components!`, as it has its own of some. This
//! keeps it from forgetting one that is added there later.

macro_rules! kit_has {
    ($($name:ident),+) => {{
        #[allow(unused_imports)]
        use earkeep_framework_apple::{$($name),+};
        [$(stringify!($name)),+]
    }};
}

#[test]
fn every_shared_component_is_here() {
    let here = kit_has!(
        Button,
        IconButton,
        Switch,
        Checkbox,
        RadioGroup,
        Segmented,
        Tabs,
        Navigation,
        Slider,
        TextField,
        Select,
        MenuButton,
        Progress,
        Spinner,
        Card,
        Rows,
        Row,
        Dialog,
        Badge,
        Banner,
        Tooltip,
        NumberField,
        TimeField,
        TimePicker,
        ComboBox,
        TokenField,
        MenuBar,
        ContextMenu,
        Calendar
    );
    let macros = include_str!("../../earkeep-framework-kit/src/macros.rs");
    let all = macros.split("macro_rules! components").nth(1).unwrap().split("macro_rules! component {").next().unwrap();
    let shared: Vec<&str> = all
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.trim().split_once('(')?;
            (rest.contains("Props) => ") && !name.is_empty()).then_some(name)
        })
        .collect();
    assert!(shared.len() > 10, "the list of shared components was not found");
    let missing: Vec<_> = shared.iter().filter(|name| !here.contains(name)).collect();
    assert!(missing.is_empty(), "add to lib.rs and here: {missing:?}");
}
