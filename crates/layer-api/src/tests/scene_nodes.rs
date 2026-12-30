use crate::scene::{TableColumn, TableNode, TableRow, TextSpan, ThemeColor};
use crate::LayerTheme;
use xtop_addon_api::model::{CpuInfo, SystemSnapshot};

#[test]
fn table_nodes_round_trip() {
    let row = TableRow::plain(["eth0", "1 KiB"]);
    assert_eq!(row.cells.len(), 2);
    assert_eq!(row.cells[0].text, "eth0");
    let table = TableNode {
        columns: vec![TableColumn {
            title: "iface".into(),
            ..TableColumn::default()
        }],
        rows: vec![row],
        selected: Some(0),
        style: None,
    };
    assert!(serde_json::to_string(&table).unwrap().contains("iface"));
}

#[test]
fn theme_resolves_roles_and_palette() {
    let mut theme = LayerTheme::default();
    theme.palette[3] = [1, 2, 3];
    assert_eq!(theme.resolve(ThemeColor::Indexed(3)), [1, 2, 3]);
    assert_eq!(theme.resolve(ThemeColor::Indexed(99)), theme.foreground);
    assert_eq!(theme.resolve(ThemeColor::Background), theme.background);
}

#[test]
fn text_span_and_snapshot_defaults() {
    let span = TextSpan {
        text: "hi".into(),
        style: None,
    };
    assert_eq!(span.text, "hi");
    let snapshot = SystemSnapshot {
        cpus: vec![CpuInfo::default()],
        ..SystemSnapshot::default()
    };
    assert_eq!(snapshot.cpus.len(), 1);
}
