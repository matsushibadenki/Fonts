mod action;
mod pointer;
#[cfg(test)]
mod tests;

pub use action::Action;
use font_core::{
    workspace::{Locale, Tool, Workspace},
    Contour, Editor, FontDocument, Glyph, GlyphId, GlyphStatus, Point, Segment,
};
use font_renderer::Viewport;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;

pub struct Model {
    glyph_index: std::cell::RefCell<GlyphIndex>,
    pub master_origin: Point,
    pub master_edit: Option<(font_core::identity::Uuid, Glyph)>,
    pub component_edit: Option<crate::component_edit::Editing>,
    pub parked: std::collections::BTreeMap<u64, Box<Model>>,
    pub document_id: u64,
    pub next_document_id: u64,
    pub snippets: crate::snippets::State,
    pub images: crate::reference_images::Images,
    pub editor: Editor,
    pub proof: crate::proof::Proof,
    pub epoch: u64,
    pub text_focus: std::collections::BTreeSet<String>,
    pub workspace: Workspace,
    pub glyph: GlyphId,
    pub tool: Tool,
    pub zoom: f64,
    pub pan: Point,
    pub nodes: bool,
    pub fill: bool,
    pub size: [f64; 2],
    pub marquee: Option<crate::node_marquee::Marquee>,
    pub boolean_b: (u64, GlyphId, u64, std::collections::BTreeSet<usize>),
    pub drag: Option<Drag>,
    pub spacing_drag: Option<crate::spacing_drag::Drag>,
    pub pen: Vec<Point>,
    pub pen_edit: crate::pen::Draft,
    pub selected_controls: font_core::point_transform::Selection,
    pub selected_nodes: std::collections::BTreeSet<(usize, usize)>,
    pub selected: Option<(usize, font_core::geometry::EditPoint)>,
    pub path: Option<PathBuf>,
    pub saved_revision: Option<u64>,
}
pub struct Drag {
    pub controls: font_core::point_transform::Selection,
    pub points: std::collections::BTreeSet<(usize, usize)>,
    pub origin: Point,
    pub position: Point,
    pub independent: bool,
    pub original: Glyph,
    pub contour: usize,
    pub anchor: font_core::geometry::EditPoint,
    pub draft: Glyph,
    pub revision: u64,
}
#[derive(PartialEq, Serialize)]
pub struct GlyphSummary {
    id: GlyphId,
    character: String,
    codepoints: Vec<u32>,
    name: String,
    cid: Option<u32>,
    reviewed: bool,
    has_outline: bool,
    has_open_contour: bool,
}
#[derive(Default)]
struct GlyphIndex {
    epoch: Option<u64>,
    scanned_revision: u64,
    changed_revision: u64,
    unencoded: usize,
    rows: Arc<[GlyphSummary]>,
}
#[derive(Serialize)]
pub struct LibraryContext {
    epoch: u64,
    revision: u64,
    workspace: LibraryLocale,
    family: String,
    unencoded: usize,
    cid_system: Option<font_core::CidSystem>,
}
#[derive(Serialize)]
struct LibraryLocale {
    locale: Locale,
}
#[derive(Serialize)]
pub struct ContourSummary {
    linked: bool,
    uuid: Option<font_core::identity::Uuid>,
    start_id: Option<font_core::identity::Uuid>,
    nodes: usize,
    closed: bool,
    segments: Vec<SegmentSummary>,
    start: Point,
}
#[derive(Serialize)]
pub struct SegmentSummary {
    node_id: Option<font_core::identity::Uuid>,
    end: Point,
    deletable: bool,
    closure: bool,
}
#[derive(Serialize)]
pub struct SelectionSummary {
    node_id: Option<font_core::identity::Uuid>,
    contour: usize,
    anchor: usize,
    smooth: bool,
    can_smooth: bool,
}
#[derive(Serialize)]
pub struct Snapshot {
    master_edit: Option<font_core::identity::Uuid>,
    source_font: Option<font_core::source_font::Summary>,
    imported_layout: font_core::imported_layout::Summary,
    components: crate::components::Summary,
    document_uuid: font_core::identity::Uuid,
    documents: Vec<crate::documents::Summary>,
    document_id: u64,
    class_kerning: font_core::class_kerning::ClassKerning,
    kerning: Vec<font_core::kerning::Pair>,
    kerning_total: usize,
    snippets: crate::snippets::Summary,
    images: Vec<font_core::reference_images::ReferenceImage>,
    image_selected: Option<u64>,
    image_editing: bool,
    image_trace: bool,
    selection: Option<SelectionSummary>,
    pen_points: usize,
    pen_continuing: bool,
    selected_controls: Vec<(usize, font_core::geometry::EditPoint)>,
    selected_nodes: Vec<(usize, usize)>,
    boolean_right: Vec<usize>,
    proof: crate::proof::Summary,
    properties: font_core::FontProperties,
    presets: Vec<(&'static str, usize)>,
    family: String,
    epoch: u64,
    revision: u64,
    pub workspace: Workspace,
    glyph: GlyphId,
    character: String,
    codepoints: Vec<u32>,
    name: String,
    cid: Option<u32>,
    advance: f64,
    spacing_bounds: Option<[Point; 2]>,
    ascender: f64,
    descender: f64,
    upm: u16,
    unencoded: usize,
    cid_system: Option<font_core::CidSystem>,
    contours: Vec<ContourSummary>,
    glyphs_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    glyphs: Option<Arc<[GlyphSummary]>>,
    tool: Tool,
    zoom: f64,
    nodes: bool,
    fill: bool,
    can_undo: bool,
    can_redo: bool,
    dirty: bool,
    reviewed: bool,
}
impl Model {
    pub const STARTER_CHARACTERS: &'static str =
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz0123456789あいうえお中文";
    pub fn new(workspace: Workspace) -> Self {
        let mut doc =
            FontDocument::new("Untitled Sans", Self::STARTER_CHARACTERS).expect("valid starter");
        let polygon = |p: &[Point]| Contour {
            identity: Default::default(),
            smooth: Default::default(),
            start: p[0],
            segments: p[1..].iter().map(|&end| Segment::Line { end }).collect(),
            closed: true,
        };
        let a = doc.glyphs.get_mut(&1).unwrap();
        a.advance = 640.;
        a.contours = vec![
            polygon(&[
                [30., 0.],
                [270., 720.],
                [370., 720.],
                [610., 0.],
                [505., 0.],
                [440., 200.],
                [200., 200.],
                [135., 0.],
            ]),
            polygon(&[[235., 300.], [405., 300.], [320., 565.]]),
        ];
        Self {
            master_origin: [0.; 2],
            master_edit: None,
            component_edit: None,
            parked: Default::default(),
            document_id: 1,
            next_document_id: 2,
            snippets: Default::default(),
            images: Default::default(),
            editor: Editor::new(doc).unwrap(),
            epoch: 0,
            glyph_index: Default::default(),
            text_focus: Default::default(),
            workspace,
            glyph: 1,
            tool: Tool::Nodes,
            zoom: 1.,
            pan: [0., 0.],
            nodes: true,
            fill: false,
            size: [600., 600.],
            marquee: None,
            boolean_b: Default::default(),
            drag: None,
            spacing_drag: None,
            pen: vec![],
            pen_edit: Default::default(),
            selected: None,
            selected_controls: Default::default(),
            selected_nodes: Default::default(),
            proof: crate::proof::Proof::default(),
            path: None,
            saved_revision: None,
        }
    }
    pub fn replace_document(
        &mut self,
        document: FontDocument,
        path: Option<PathBuf>,
    ) -> Result<(), String> {
        let editor = Editor::new(document).map_err(|e| e.to_string())?;
        let epoch = self.epoch.checked_add(1).ok_or("document_epoch_overflow")?;
        let glyph = editor
            .document()
            .glyphs
            .keys()
            .copied()
            .find(|id| *id != 0)
            .unwrap_or(0);
        self.snippets.clear_transient();
        self.images = Default::default();
        self.proof = crate::proof::Proof::default();
        self.component_edit = None;
        self.master_edit = None;
        self.master_origin = [0.; 2];
        self.editor = editor;
        self.epoch = epoch;
        self.glyph = glyph;
        self.drag = None;
        self.selected = None;
        self.selected_nodes.clear();
        self.selected_controls.clear();
        self.marquee = None;
        self.pen.clear();
        self.pen_edit = Default::default();
        self.zoom = 1.;
        self.pan = [0., 0.];
        self.saved_revision = path.as_ref().map(|_| 0);
        self.path = path;
        Ok(())
    }
    pub fn mark_saved(&mut self, epoch: u64, revision: u64, path: PathBuf) {
        if self.epoch == epoch {
            self.path = Some(path);
            self.saved_revision = Some(revision);
        }
    }
    pub fn viewport(&self) -> Viewport {
        let doc = self.editor.document();
        Viewport {
            width: self.size[0],
            height: self.size[1],
            zoom: self.zoom,
            pan: self.pan,
            advance: self.editing_glyph().advance,
            ascender: self
                .component_edit
                .as_ref()
                .map_or(doc.ascender, |e| e.ascender),
            descender: self
                .component_edit
                .as_ref()
                .map_or(doc.descender, |e| e.descender),
        }
    }
    pub fn point_selection(&self) -> font_core::point_transform::Selection {
        self.selected_nodes
            .iter()
            .map(|&(ci, i)| (ci, font_core::geometry::EditPoint::Anchor(i)))
            .chain(self.selected_controls.iter().copied())
            .collect()
    }
    pub fn visible_glyph(&self) -> Glyph {
        if let Some(drag) = &self.spacing_drag {
            return drag.draft.clone();
        }
        if let Some(draft) = &self.images.trace {
            return draft.glyph.clone();
        }
        let mut g = self
            .drag
            .as_ref()
            .map(|d| d.draft.clone())
            .unwrap_or_else(|| self.editing_glyph().clone());
        if let Some(d) = &self.snippets.draft {
            if let Some((_, Some(id))) = d.reference {
                if let Some(i) = self.editor.document().components.instances.get(&id) {
                    let ids: std::collections::BTreeSet<_> = i.nodes.values().collect();
                    g.contours
                        .retain(|c| !c.identity.contours.first().is_some_and(|v| ids.contains(v)));
                }
            }
            if let Ok(contours) = d.source.transformed(&d.placement) {
                g.contours.extend(contours);
            }
        }
        if let Some(contour) = self.pen_contour(false) {
            if let Some((index, _)) = &self.pen_edit.source {
                g.contours[*index] = contour;
            } else {
                g.contours.push(contour);
            }
        }
        g
    }
    fn selection_summary(&self) -> Option<SelectionSummary> {
        let (contour, point) = self.selected?;
        let g = self
            .drag
            .as_ref()
            .map(|d| &d.draft)
            .unwrap_or(self.editing_glyph());
        let c = g.contours.get(contour)?;
        use font_core::geometry::{canonical_anchor, EditPoint};
        let anchor = canonical_anchor(
            c,
            match point {
                EditPoint::Anchor(i) => i,
                EditPoint::Control1(i) => i,
                EditPoint::Control2(i) => i + 1,
            },
        );
        if anchor > c.segments.len() {
            return None;
        }
        Some(SelectionSummary {
            node_id: font_core::identity::node_id(c, point),
            contour,
            anchor,
            smooth: c.smooth.contains(&anchor),
            can_smooth: c.closed || (anchor > 0 && anchor < c.segments.len()),
        })
    }
    fn unencoded_count(&self) -> usize {
        let index = self.glyph_index.borrow();
        if index.epoch == Some(self.epoch) && index.scanned_revision == self.editor.revision() {
            return index.unencoded;
        }
        // The library may request its lightweight context before an editor snapshot exists.
        self.editor
            .document()
            .glyphs
            .values()
            .filter(|g| g.id != 0 && g.codepoints.is_empty())
            .count()
    }

    pub fn library_context(&self) -> LibraryContext {
        let doc = self.editor.document();
        LibraryContext {
            epoch: self.epoch,
            revision: self.editor.revision(),
            workspace: LibraryLocale {
                locale: self.workspace.locale,
            },
            family: doc.family.clone(),
            unencoded: self.unencoded_count(),
            cid_system: doc.metadata.cid_system.clone(),
        }
    }

    fn snapshot_glyphs(&self, known: Option<&str>) -> (String, Option<Arc<[GlyphSummary]>>) {
        let revision = self.editor.revision();
        let mut cache = self.glyph_index.borrow_mut();
        if cache.epoch != Some(self.epoch) || cache.scanned_revision != revision {
            let rows: Vec<_> = self
                .editor
                .document()
                .glyphs
                .values()
                .filter(|g| g.id != 0)
                .map(|g| GlyphSummary {
                    id: g.id,
                    codepoints: g.codepoints.iter().map(|c| *c as u32).collect(),
                    name: g.name.clone(),
                    cid: g.cid,
                    character: g
                        .codepoints
                        .iter()
                        .next()
                        .map(char::to_string)
                        .unwrap_or_default(),
                    reviewed: g.status == GlyphStatus::Reviewed,
                    has_outline: !g.contours.is_empty(),
                    has_open_contour: g.contours.iter().any(|contour| !contour.closed),
                })
                .collect();
            if cache.epoch != Some(self.epoch) || cache.rows.as_ref() != rows.as_slice() {
                cache.unencoded = rows.iter().filter(|g| g.codepoints.is_empty()).count();
                cache.rows = rows.into();
                cache.changed_revision = revision;
            }
            cache.epoch = Some(self.epoch);
            cache.scanned_revision = revision;
        }
        let token = format!("{}:{}", self.epoch, cache.changed_revision);
        let rows = (known != Some(token.as_str())).then(|| Arc::clone(&cache.rows));
        (token, rows)
    }

    #[cfg(test)]
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot_since(None)
    }

    pub fn snapshot_since(&self, known_glyphs_token: Option<&str>) -> Snapshot {
        let (glyphs_token, glyphs) = self.snapshot_glyphs(known_glyphs_token);
        let doc = self.editor.document();
        let g = self.editing_glyph();
        let linked = self.locked_contours();
        Snapshot {
            master_edit: self.master_edit.as_ref().map(|e| e.0),
            source_font: doc.source_font.as_ref().map(|s| s.summary()),
            imported_layout: doc.imported_layout.summary(),
            components: self.component_summary(),
            document_uuid: doc.document_uuid,
            pen_points: self.pen.len(),
            pen_continuing: self.pen_edit.source.is_some(),
            selected_controls: self.selected_controls.iter().copied().collect(),
            selected_nodes: self.selected_nodes.iter().copied().collect(),
            boolean_right: self.boolean_operand_b(),
            documents: self.document_summaries(),
            document_id: self.document_id,
            class_kerning: doc.class_kerning.clone(),
            kerning: doc
                .kerning
                .0
                .iter()
                .filter(|p| p.left == self.glyph)
                .copied()
                .collect(),
            kerning_total: doc.kerning.0.len(),
            snippets: self.snippet_summary(),
            images: self.visible_images(),
            image_selected: self.images.selected,
            image_editing: self.images.drag.is_some() || self.images.trace.is_some(),
            image_trace: self.images.trace.is_some(),
            selection: self.selection_summary(),
            proof: self.proof.summary(self.size[0]),
            properties: self.editor.properties(),
            presets: font_core::unicode::preset_counts().clone(),
            family: doc.family.clone(),
            epoch: self.epoch,
            revision: self.editor.revision(),
            workspace: self.workspace.clone(),
            glyph: self.glyph,
            codepoints: g.codepoints.iter().map(|c| *c as u32).collect(),
            name: g.name.clone(),
            cid: g.cid,
            character: g
                .codepoints
                .iter()
                .next()
                .map(char::to_string)
                .unwrap_or_else(|| {
                    if self.editing_id().is_some() {
                        g.name.clone()
                    } else {
                        ".notdef".into()
                    }
                }),
            advance: g.advance,
            spacing_bounds: font_core::glyph_spacing::bounds(&g.contours),
            ascender: self
                .component_edit
                .as_ref()
                .map_or(doc.ascender, |e| e.ascender),
            descender: self
                .component_edit
                .as_ref()
                .map_or(doc.descender, |e| e.descender),
            upm: self.editing_upm(),
            unencoded: self.unencoded_count(),
            cid_system: doc.metadata.cid_system.clone(),
            contours: g
                .contours
                .iter()
                .map(|c| ContourSummary {
                    linked: c
                        .identity
                        .contours
                        .first()
                        .is_some_and(|&id| linked.contains(&id)),
                    uuid: c.identity.contours.first().copied(),
                    start_id: font_core::identity::node_id(
                        c,
                        font_core::geometry::EditPoint::Anchor(0),
                    ),
                    nodes: font_core::geometry::edit_points(c)
                        .iter()
                        .filter(|(p, _)| matches!(p, font_core::geometry::EditPoint::Anchor(_)))
                        .count(),
                    start: c.start,
                    closed: c.closed,
                    segments: c
                        .segments
                        .iter()
                        .enumerate()
                        .map(|(i, s)| {
                            let end = match *s {
                                Segment::Line { end }
                                | Segment::Quadratic { end, .. }
                                | Segment::Cubic { end, .. } => end,
                            };
                            SegmentSummary {
                                node_id: font_core::identity::node_id(
                                    c,
                                    font_core::geometry::EditPoint::Anchor(i + 1),
                                ),
                                end,
                                deletable: font_core::geometry::can_delete_segment_end(c, i),
                                closure: c.closed && i + 1 == c.segments.len() && end == c.start,
                            }
                        })
                        .collect(),
                })
                .collect(),
            glyphs_token,
            glyphs,
            tool: self.tool,
            zoom: self.zoom,
            nodes: self.nodes,
            fill: self.fill,
            can_undo: self.editor.can_undo(),
            can_redo: self.editor.can_redo(),
            dirty: self.unsaved(),
            reviewed: g.status == GlyphStatus::Reviewed,
        }
    }
}
