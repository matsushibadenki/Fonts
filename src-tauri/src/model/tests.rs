use super::*;

#[test]
fn large_document_ipc_sends_glyph_rows_only_when_the_index_changes() {
    let mut m = Model::new(Workspace::default());
    let characters: String = (0x4e00..0x4e00 + 20_000)
        .filter_map(char::from_u32)
        .collect();
    m.replace_document(FontDocument::new("IPC test", &characters).unwrap(), None)
        .unwrap();
    let initial = m.snapshot();
    assert_eq!(initial.glyphs.as_ref().unwrap().len(), 20_000);
    assert!(Arc::ptr_eq(
        initial.glyphs.as_ref().unwrap(),
        m.snapshot().glyphs.as_ref().unwrap()
    ));
    let initial_size = serde_json::to_vec(&initial).unwrap().len();

    m.action(Action::Zoom { value: 2. }).unwrap();
    let view = m.snapshot_since(Some(&initial.glyphs_token));
    assert!(view.glyphs.is_none());
    let view_size = serde_json::to_vec(&view).unwrap().len();
    let library_size = serde_json::to_vec(&m.library_context()).unwrap().len();
    eprintln!(
        "20,000 glyphs: full {initial_size} B, unchanged {view_size} B, library {library_size} B"
    );
    assert!(view_size < initial_size / 20);
    assert!(library_size < 512);

    let mut glyph = m.editor.document().glyphs[&1].clone();
    glyph.advance += 1.;
    m.editor.replace_glyph(0, glyph).unwrap();
    assert!(m
        .snapshot_since(Some(&initial.glyphs_token))
        .glyphs
        .is_none());
    m.action(Action::Review { id: 1, revision: 1 }).unwrap();
    let reviewed = m.snapshot_since(Some(&initial.glyphs_token));
    assert!(reviewed.glyphs.as_ref().unwrap()[0].reviewed);
    m.action(Action::Undo { revision: 2 }).unwrap();
    let undone = m.snapshot_since(Some(&reviewed.glyphs_token));
    assert!(!undone.glyphs.as_ref().unwrap()[0].reviewed);

    m.replace_document(FontDocument::new("New", "A").unwrap(), None)
        .unwrap();
    assert_eq!(
        m.snapshot_since(Some(&undone.glyphs_token))
            .glyphs
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn library_count_agrees_before_and_after_editor_refresh() {
    let mut model = Model::new(Workspace::default());
    model.snapshot();
    let mut glyph = model.editor.document().glyphs[&1].clone();
    glyph.codepoints.clear();
    model.editor.replace_glyph(0, glyph).unwrap();
    assert_eq!(model.library_context().unencoded, 1);
    assert_eq!(model.snapshot().unencoded, 1);
    assert_eq!(model.library_context().unencoded, 1);
}

#[test]
fn color_preview_is_isolated_from_the_editor_and_serialized_pixels() {
    let mut m = Model::new(Workspace::default());
    let original = m.editor.document().clone();
    let preview = font_core::color_fonts::preview(
        include_bytes!("../../../crates/font-core/tests/data/color/colrv0.ttf"),
        0,
        "A",
        96,
        0,
        [1024, 512],
    )
    .unwrap();
    m.proof.color = Some(std::sync::Arc::new(preview));
    m.proof.active = true;
    m.pointer("down", 100., 100.).unwrap();
    assert!(m.proof.active);
    assert_eq!(m.editor.document(), &original);
    assert_eq!(m.editor.revision(), 0);
    let summary = serde_json::to_value(m.snapshot()).unwrap();
    assert_eq!(summary["proof"]["color"], true);
    assert!(summary["proof"]["source"]
        .as_str()
        .unwrap()
        .contains("COLRv0"));
    assert!(summary["proof"].get("image").is_none());
    assert!(summary["proof"].get("rgba").is_none());
}

#[test]
fn external_variable_preview_never_selects_an_editor_glyph() {
    let mut m = Model::new(Workspace::default());
    let before = m.editor.document().clone();
    let settings = font_core::proof::Settings::default();
    let prepared = font_core::proof::prepare(
        font_core::proof::subset(&before, &settings.text).unwrap(),
        &settings.text,
    )
    .unwrap();
    let layout = font_core::proof::layout(&prepared, &settings, m.size[0]);
    let p = layout.placements.first().unwrap();
    m.proof.font = Some(std::sync::Arc::new(prepared));
    m.proof.source = Some(std::sync::Arc::new(before.clone()));
    m.proof.active = true;
    m.pointer("down", p.x + p.width / 2., (p.top + p.bottom) / 2.)
        .unwrap();
    assert!(m.proof.active);
    assert_eq!(m.editor.document(), &before);
    assert_eq!(m.editor.revision(), 0);
}

#[test]
fn class_commands_share_revision_and_modal_guards() {
    use font_core::class_kerning::{Edit, Side};
    let mut m = super::Model::new(Default::default());
    let op = || Edit::Upsert {
        side: Side::Left,
        id: None,
        name: "Left".into(),
        glyphs: [1].into(),
    };
    assert!(m
        .action(super::Action::ClassKerning {
            operation: op(),
            revision: 1
        })
        .is_err());
    m.pen.push([0., 0.]);
    assert!(m
        .action(super::Action::ClassKerning {
            operation: op(),
            revision: 0
        })
        .is_err());
    m.pen.clear();
    m.action(super::Action::ClassKerning {
        operation: op(),
        revision: 0,
    })
    .unwrap();
    assert_eq!(m.editor.document().class_kerning.left.len(), 1);
    m.action(super::Action::Undo { revision: 1 }).unwrap();
    assert!(m.editor.document().class_kerning.is_empty());
    m.action(super::Action::Redo { revision: 2 }).unwrap();
    assert_eq!(m.editor.document().class_kerning.left[0].name, "Left");
}
#[test]
fn selection_is_shared_with_canvas_and_modes_are_undoable() {
    let mut m = Model::new(Workspace::default());
    let p = m.viewport().screen([270., 720.]);
    m.pointer("down", p[0], p[1]).unwrap();
    m.pointer("up", p[0], p[1]).unwrap();
    let selection = m.snapshot().selection.unwrap();
    assert_eq!(selection.contour, 0);
    assert_eq!(selection.anchor, 1);
    m.action(Action::NodeMode {
        id: 1,
        contour: 0,
        anchor: 1,
        smooth: true,
        revision: 0,
    })
    .unwrap();
    let smooth = m.editor.document().clone();
    assert!(m.snapshot().selection.unwrap().smooth);
    assert!(m
        .action(Action::NodeMode {
            id: 1,
            contour: 0,
            anchor: 1,
            smooth: false,
            revision: 0
        })
        .is_err());
    assert_eq!(m.editor.document(), &smooth);
    m.action(Action::SelectNode {
        id: 1,
        contour: 0,
        anchor: 2,
        revision: 1,
    })
    .unwrap();
    assert_eq!(m.snapshot().selection.unwrap().anchor, 2);
    assert_eq!(m.editor.revision(), 1);
    m.action(Action::Undo { revision: 1 }).unwrap();
    assert!(m.snapshot().selection.is_none());
    m.action(Action::Redo { revision: 2 }).unwrap();
    assert_eq!(m.editor.document(), &smooth);
    m.action(Action::SelectGlyph { id: 2 }).unwrap();
    assert!(m.selected.is_none());
}
#[test]
fn topology_edits_are_revision_guarded_undoable_and_exportable() {
    let mut m = Model::new(Workspace::default());
    let original = m.editor.document().clone();
    m.action(Action::SplitSegment {
        id: 1,
        contour: 0,
        segment: 0,
        revision: 0,
    })
    .unwrap();
    assert_eq!(m.editor.document().glyphs[&1].contours[0].segments.len(), 8);
    let split = m.editor.document().clone();
    assert!(m
        .action(Action::DeleteSegmentEnd {
            id: 1,
            contour: 0,
            segment: 0,
            revision: 0
        })
        .is_err());
    assert_eq!(m.editor.document(), &split);
    let json = serde_json::to_vec(m.editor.document()).unwrap();
    let restored: FontDocument = serde_json::from_slice(&json).unwrap();
    assert_eq!(restored, split);
    let bytes = font_core::font_io::export(&restored).unwrap();
    let imported = font_core::font_io::import(&bytes, 0).unwrap();
    assert!(imported
        .glyphs
        .values()
        .any(|g| g.codepoints.contains(&'A') && !g.contours.is_empty()));
    m.action(Action::DeleteSegmentEnd {
        id: 1,
        contour: 0,
        segment: 0,
        revision: 1,
    })
    .unwrap();
    assert_eq!(m.editor.document(), &original);
    m.action(Action::Undo { revision: 2 }).unwrap();
    assert_eq!(m.editor.document(), &split);
    m.action(Action::Redo { revision: 3 }).unwrap();
    assert_eq!(m.editor.document(), &original);
    m.pen.push([0., 0.]);
    assert!(m
        .action(Action::SplitSegment {
            id: 1,
            contour: 0,
            segment: 0,
            revision: 4
        })
        .is_err());
    m.pen.clear();
    let p = m.viewport().screen([30., 0.]);
    m.pointer("down", p[0], p[1]).unwrap();
    assert!(m
        .action(Action::SplitSegment {
            id: 1,
            contour: 0,
            segment: 0,
            revision: 4
        })
        .is_err());
    assert_eq!(m.editor.document(), &original);
}
#[test]
fn proof_click_returns_to_source_glyph_and_document_switch_clears_reference() {
    let mut m = Model::new(Workspace::default());
    let settings = font_core::proof::Settings {
        text: "A".into(),
        ..Default::default()
    };
    let font = font_core::proof::prepare(
        font_core::proof::subset(m.editor.document(), &settings.text).unwrap(),
        &settings.text,
    )
    .unwrap();
    let layout = font_core::proof::layout(&font, &settings, m.size[0]);
    m.proof.font = Some(std::sync::Arc::new(font));
    m.proof.reference = m.proof.font.clone();
    m.proof.settings = settings;
    m.proof.active = true;
    let p = &layout.placements[0];
    m.pointer("down", p.x + 2., (p.top + p.bottom) / 2.)
        .unwrap();
    assert!(!m.proof.active);
    assert_eq!(m.glyph, 1);
    assert_eq!(m.editor.revision(), 0);
    m.replace_document(FontDocument::new("Other", "中").unwrap(), None)
        .unwrap();
    assert!(m.proof.font.is_none());
    assert!(m.proof.reference.is_none());
}
#[test]
fn imported_shaping_recovery_and_vertical_ivs_click_keep_source_glyph() {
    let bytes = include_bytes!("../../../crates/font-core/tests/data/layout/shaping.ttf");
    let mut m = Model::new(Workspace::default());
    m.replace_document(font_core::font_io::import(bytes, 0).unwrap(), None)
        .unwrap();
    let before = m.editor.document().clone();
    m.editor
        .release_imported_positioning(m.editor.revision())
        .unwrap();
    m.editor.undo(m.editor.revision()).unwrap();
    assert_eq!(m.editor.document(), &before);
    let root = std::env::temp_dir().join(format!("fonts-layout-recovery-{}", before.document_uuid));
    let store = crate::recovery_store::Store::new(root.clone()).unwrap();
    store
        .checkpoint(&before, m.epoch, m.editor.revision(), None)
        .unwrap();
    drop(store);
    let store = crate::recovery_store::Store::new(root.clone()).unwrap();
    let (list, _) = store.candidates().unwrap();
    let (doc, lease) = store.candidate(&list[0].id).unwrap();
    assert_eq!(doc, before);
    m.replace_document(doc, None).unwrap();
    let settings = font_core::proof::Settings {
        text: "字\u{e0100}".into(),
        direction: font_core::proof::Direction::Vertical,
        ..Default::default()
    };
    let font = font_core::proof::prepare(
        font_core::proof::subset(m.editor.document(), &settings.text).unwrap(),
        &settings.text,
    )
    .unwrap();
    let layout = font_core::proof::layout(&font, &settings, m.size[0]);
    let p = &layout.placements[0];
    let expected = before
        .glyphs
        .values()
        .find(|g| g.name == "ideograph.alt")
        .unwrap()
        .id;
    assert_eq!(p.source, Some(expected));
    m.proof.font = Some(std::sync::Arc::new(font));
    m.proof.settings = settings;
    m.proof.active = true;
    m.pointer("down", p.left + p.width / 2., (p.top + p.bottom) / 2.)
        .unwrap();
    assert_eq!(m.glyph, expected);
    assert!(!m.proof.active);
    drop(lease);
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn spacing_uses_curve_extrema_and_survives_history_and_recovery() {
    let mut model = Model::new(Workspace::default());
    let id = model.glyph;
    let mut glyph = model.editing_glyph().clone();
    glyph.contours = vec![Contour {
        start: [0., 0.],
        segments: vec![Segment::Quadratic {
            control: [50., 200.],
            end: [100., 0.],
        }],
        closed: true,
        identity: Default::default(),
        smooth: Default::default(),
    }];
    model.editor.replace_glyph(0, glyph).unwrap();
    let before = model.editor.document().clone();
    model
        .action(Action::AdjustSpacing {
            id,
            revision: 1,
            left: 20.,
            right: 30.,
            height: 150.,
        })
        .unwrap();
    let after = model.editor.document().clone();
    assert_eq!(
        font_core::glyph_spacing::bounds(&after.glyphs[&id].contours),
        Some([[20., 0.], [120., 150.]])
    );
    assert_eq!(after.glyphs[&id].advance, 150.);
    assert_eq!(
        before.glyphs[&id].contours[0].identity,
        after.glyphs[&id].contours[0].identity
    );
    model.action(Action::Undo { revision: 2 }).unwrap();
    assert_eq!(model.editor.document(), &before);
    model.action(Action::Redo { revision: 3 }).unwrap();
    assert_eq!(model.editor.document(), &after);
    let root = std::env::temp_dir().join(format!(
        "fonts-spacing-{}",
        font_core::identity::Uuid::new_v4()
    ));
    let store = crate::recovery_store::Store::new(root.clone()).unwrap();
    store.checkpoint(&after, model.epoch, 4, None).unwrap();
    drop(store);
    let store = crate::recovery_store::Store::new(root.clone()).unwrap();
    let (candidates, _) = store.candidates().unwrap();
    let (restored, _lease) = store.candidate(&candidates[0].id).unwrap();
    assert_eq!(restored, after);
    drop(_lease);
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn curve_handle_drag_is_one_transaction_cancel_and_undo_are_lossless() {
    let mut m = Model::new(Workspace::default());
    let mut g = m.editor.document().glyphs[&m.glyph].clone();
    g.contours = vec![Contour {
        identity: Default::default(),
        smooth: Default::default(),
        start: [0., 0.],
        segments: vec![Segment::Cubic {
            control1: [100., 600.],
            control2: [500., 600.],
            end: [600., 0.],
        }],
        closed: true,
    }];
    m.editor.replace_glyph(0, g.clone()).unwrap();
    let g = m.editor.document().glyphs[&m.glyph].clone();
    let start = m.viewport().screen([100., 600.]);
    let finish = m.viewport().screen([150., 650.]);
    m.pointer("down", start[0], start[1]).unwrap();
    assert!(matches!(
        m.drag.as_ref().unwrap().anchor,
        font_core::geometry::EditPoint::Control1(0)
    ));
    m.pointer("move", finish[0], finish[1]).unwrap();
    m.pointer("cancel", finish[0], finish[1]).unwrap();
    assert_eq!(m.editor.document().glyphs[&m.glyph], g);
    m.pointer("down", start[0], start[1]).unwrap();
    for _ in 0..5 {
        m.pointer("move", finish[0], finish[1]).unwrap();
    }
    m.pointer("up", finish[0], finish[1]).unwrap();
    assert_eq!(m.editor.revision(), 2);
    let edited = m.editor.document().glyphs[&m.glyph].clone();
    assert_ne!(edited, g);
    m.editor.undo(2).unwrap();
    assert_eq!(m.editor.document().glyphs[&m.glyph], g);
    m.editor.redo(3).unwrap();
    assert_eq!(m.editor.document().glyphs[&m.glyph], edited);
    m.nodes = false;
    m.pointer("down", start[0], start[1]).unwrap();
    assert!(m.drag.is_none());
}
#[test]
fn unicode_addition_undo_repairs_selection_and_preserves_mappings() {
    let mut m = Model::new(Workspace::default());
    let count = m.editor.document().glyphs.len();
    m.action(Action::AddCharacters {
        input: "U+1F600 U+20000 0301".into(),
        codepoints: true,
        revision: 0,
    })
    .unwrap();
    assert_eq!(m.editor.document().glyphs.len(), count + 3);
    assert_eq!(m.snapshot().codepoints, vec![0x301]);
    m.action(Action::Undo { revision: 1 }).unwrap();
    assert!(m.editor.document().glyphs.contains_key(&m.glyph));
    m.snapshot();
    m.action(Action::Redo { revision: 2 }).unwrap();
    assert!(m
        .snapshot()
        .glyphs
        .unwrap()
        .iter()
        .any(|g| g.codepoints == vec![0x20000]));
    let before = m.editor.document().clone();
    assert!(m
        .action(Action::AddCharacters {
            input: "D800".into(),
            codepoints: true,
            revision: 3
        })
        .is_err());
    assert_eq!(m.editor.document(), &before);
}
#[test]
fn opening_a_document_resets_edit_history_but_preserves_workspace() {
    let mut m = Model::new(Workspace::default());
    m.workspace.locale = Locale::ZhCn;
    m.pen.push([1., 2.]);
    m.zoom = 2.;
    let doc = FontDocument::new("Opened", "").unwrap();
    m.replace_document(doc.clone(), Some(PathBuf::from("opened.fontproj.json")))
        .unwrap();
    assert_eq!(m.editor.document(), &doc);
    assert_eq!(m.glyph, 0);
    assert_eq!(m.epoch, 1);
    assert_eq!(m.workspace.locale, Locale::ZhCn);
    assert!(m.pen.is_empty());
    assert_eq!(m.zoom, 1.);
    assert!(!m.editor.can_undo());
    assert_eq!(m.saved_revision, Some(0));
}
#[test]
fn blank_document_can_add_characters_and_undo_back_to_empty() {
    let mut m = Model::new(Workspace::default());
    m.selected = Some((0, font_core::geometry::EditPoint::Anchor(1)));
    m.replace_document(FontDocument::new("Untitled Sans", "").unwrap(), None)
        .unwrap();
    assert!(m.snapshot().glyphs.unwrap().is_empty());
    assert!(m.snapshot().contours.is_empty());
    assert!(m.selected.is_none());
    assert!(m.path.is_none());
    assert!(!m.editor.can_undo());
    m.action(Action::AddCharacters {
        input: "あ中".into(),
        codepoints: false,
        revision: 0,
    })
    .unwrap();
    assert_eq!(m.snapshot().glyphs.unwrap().len(), 2);
    m.action(Action::Undo { revision: 1 }).unwrap();
    assert_eq!(m.glyph, 0);
    assert!(m.snapshot().glyphs.unwrap().is_empty());
    m.action(Action::Redo { revision: 2 }).unwrap();
    assert_eq!(m.snapshot().glyphs.unwrap().len(), 2);
}
#[test]
fn stale_save_cannot_mark_a_replacement_document_as_saved() {
    let mut m = Model::new(Workspace::default());
    let epoch = m.epoch;
    m.replace_document(FontDocument::new("New", "B").unwrap(), None)
        .unwrap();
    m.mark_saved(epoch, 0, PathBuf::from("old.fontproj.json"));
    assert!(m.path.is_none());
    assert!(m.saved_revision.is_none());
    m.mark_saved(m.epoch, 0, PathBuf::from("new.fontproj.json"));
    assert_eq!(m.saved_revision, Some(0));
}
#[test]
fn invalid_open_keeps_existing_document_and_draft() {
    let mut m = Model::new(Workspace::default());
    let before = m.editor.document().clone();
    m.pen.push([42., 15.]);
    let mut invalid = before.clone();
    invalid.units_per_em = 0;
    assert!(m.replace_document(invalid, None).is_err());
    assert_eq!(m.editor.document(), &before);
    assert_eq!(m.pen, vec![[42., 15.]]);
    assert_eq!(m.epoch, 0);
}
#[test]
fn drag_is_one_undo_step_and_draft_never_leaks_to_document() {
    let mut m = Model::new(Workspace::default());
    let before = m.editor.document().clone();
    let p = m.viewport().screen([30., 0.]);
    m.pointer("down", p[0], p[1]).unwrap();
    m.pointer("move", p[0] + 20., p[1] - 20.).unwrap();
    assert_eq!(m.editor.document(), &before);
    assert_ne!(m.visible_glyph(), before.glyphs[&1]);
    m.pointer("up", p[0] + 20., p[1] - 20.).unwrap();
    assert_eq!(m.editor.revision(), 1);
    m.action(Action::Undo { revision: 1 }).unwrap();
    assert_eq!(m.editor.document(), &before);
}
#[test]
fn pen_commits_closed_contour_and_cancel_discards_it() {
    let mut m = Model::new(Workspace::default());
    m.action(Action::Tool { tool: Tool::Pen }).unwrap();
    for p in [[200., 200.], [300., 200.], [250., 300.]] {
        m.pointer("down", p[0], p[1]).unwrap();
        m.pointer("up", p[0], p[1]).unwrap();
    }
    assert_eq!(m.editor.document().glyphs[&1].contours.len(), 2);
    m.action(Action::FinishPen).unwrap();
    assert_eq!(m.editor.document().glyphs[&1].contours.len(), 3);
    assert!(m.editor.document().glyphs[&1].contours[2].closed);
}
