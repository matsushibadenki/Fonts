use super::Model;
use font_core::{
    workspace::{Locale, Tool},
    GlyphId, GlyphStatus, Point,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    SourceVariation {
        revision: u64,
        operation: font_core::source_font::variable::Edit,
    },
    SourcePalette {
        revision: u64,
        palette: u16,
        entry: Option<u16>,
        color: Option<[u8; 4]>,
    },
    ReleaseImportedLayout {
        revision: u64,
        positioning_only: bool,
    },
    ClassKerning {
        operation: font_core::class_kerning::Edit,
        revision: u64,
    },
    KerningException {
        left: GlyphId,
        right: GlyphId,
        revision: u64,
    },
    Kerning {
        left: GlyphId,
        right: GlyphId,
        value: i16,
        revision: u64,
    },
    SelectStableNode {
        reference: font_core::identity::NodeRef,
        revision: u64,
    },
    SelectNode {
        id: GlyphId,
        contour: usize,
        anchor: usize,
        revision: u64,
    },
    NodeMode {
        id: GlyphId,
        contour: usize,
        anchor: usize,
        smooth: bool,
        revision: u64,
    },
    SplitSegment {
        id: GlyphId,
        contour: usize,
        segment: usize,
        revision: u64,
    },
    DeleteSegmentEnd {
        id: GlyphId,
        contour: usize,
        segment: usize,
        revision: u64,
    },
    AssignUnicode {
        id: GlyphId,
        input: String,
        revision: u64,
    },
    FontProperties {
        properties: font_core::FontProperties,
        revision: u64,
    },
    AddPreset {
        preset: String,
        revision: u64,
    },
    AddCharacters {
        input: String,
        codepoints: bool,
        revision: u64,
    },
    SelectGlyph {
        id: GlyphId,
    },
    Tool {
        tool: Tool,
    },
    Zoom {
        value: f64,
    },
    Pan {
        dx: f64,
        dy: f64,
    },
    Locale {
        locale: Locale,
    },
    Nodes,
    Fill,
    Review {
        id: GlyphId,
        revision: u64,
    },
    AdjustSpacing {
        id: GlyphId,
        revision: u64,
        left: f64,
        right: f64,
        height: f64,
    },
    Advance {
        value: f64,
        revision: u64,
        id: GlyphId,
    },
    Undo {
        revision: u64,
    },
    Redo {
        revision: u64,
    },
    FinishPen,
    FinishOpenPen,
    SelectAllNodes,
    ClearNodes,
    SetBooleanB,
    ClearBooleanB,
    MoveSelected {
        dx: f64,
        dy: f64,
        revision: u64,
    },
    TransformSelected {
        scale: Point,
        angle: f64,
        revision: u64,
    },
    SelectAllControls,
    SplitPath {
        id: GlyphId,
        contour: usize,
        anchor: usize,
        revision: u64,
    },
    ContinuePath {
        id: GlyphId,
        contour: usize,
        anchor: usize,
        revision: u64,
    },
    JoinPaths {
        id: GlyphId,
        contour: usize,
        anchor: usize,
        target: usize,
        target_end: bool,
        revision: u64,
    },
    BackPen,
    PathOperation {
        id: GlyphId,
        contour: usize,
        segment: usize,
        operation: String,
        revision: u64,
    },
    Cancel,
    ResetView,
}

impl Model {
    pub fn action(&mut self, a: Action) -> Result<(), String> {
        if self.spacing_drag.is_some() {
            if matches!(&a, Action::Cancel) {
                self.spacing_drag = None;
            } else {
                return Err("edit_in_progress".into());
            }
        }

        if self.editor.document().source_font.is_some()
            && matches!(&a, Action::Tool { .. })
            && !(self.master_edit.is_some()
                && matches!(
                    &a,
                    Action::Tool {
                        tool: Tool::Nodes | Tool::Pan
                    }
                ))
        {
            return Err("SourceFontLocked".into());
        }
        if self.component_edit.is_some()
            && (matches!(
                &a,
                Action::Review { .. }
                    | Action::Advance { .. }
                    | Action::AssignUnicode { .. }
                    | Action::AddPreset { .. }
                    | Action::AddCharacters { .. }
                    | Action::ClassKerning { .. }
                    | Action::Kerning { .. }
                    | Action::KerningException { .. }
            ) || matches!(&a, Action::Tool { tool: Tool::Images }))
        {
            return Err("component_edit_unavailable".into());
        }

        if crate::updates::installing() {
            return Err("update_installing".into());
        }
        if self.snippets.draft.is_some() {
            if matches!(
                a,
                Action::Cancel
                    | Action::SelectGlyph { .. }
                    | Action::Tool { .. }
                    | Action::Undo { .. }
                    | Action::Redo { .. }
            ) {
                self.snippets.draft = None;
                if self.tool == Tool::Snippets {
                    self.tool = Tool::Nodes;
                }
            } else {
                return Err("edit_in_progress".into());
            }
        }
        if matches!(
            a,
            Action::SelectGlyph { .. }
                | Action::Undo { .. }
                | Action::Redo { .. }
                | Action::AddCharacters { .. }
                | Action::AddPreset { .. }
                | Action::SplitSegment { .. }
                | Action::DeleteSegmentEnd { .. }
        ) {
            self.snippets.contours.clear();
        }
        // Modal edits cannot be interleaved with commands from a floating window.
        if (self.drag.is_some() || self.marquee.is_some()) && !matches!(a, Action::Cancel) {
            return Err("edit_in_progress".into());
        }
        if (self.images.drag.is_some() || self.images.trace.is_some())
            && !matches!(
                a,
                Action::Cancel
                    | Action::SelectGlyph { .. }
                    | Action::Tool { .. }
                    | Action::Undo { .. }
                    | Action::Redo { .. }
            )
        {
            return Err("edit_in_progress".into());
        }
        if matches!(
            a,
            Action::Cancel
                | Action::SelectGlyph { .. }
                | Action::Tool { .. }
                | Action::Undo { .. }
                | Action::Redo { .. }
                | Action::AddCharacters { .. }
                | Action::AddPreset { .. }
        ) {
            self.images = Default::default();
        }
        match a {
            Action::SourceVariation {
                revision,
                operation,
            } => {
                self.editor
                    .edit_source_variations(revision, operation)
                    .map_err(|e| {
                        if e == font_core::Error::InvalidGeometry {
                            "variation_range".into()
                        } else {
                            e.to_string()
                        }
                    })?;
            }
            Action::SourcePalette {
                revision,
                palette,
                entry,
                color,
            } => {
                self.editor
                    .edit_source_palette(revision, palette, entry, color)
                    .map_err(|e| e.to_string())?;
            }
            Action::ReleaseImportedLayout {
                revision,
                positioning_only,
            } => {
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                self.editor
                    .release_imported_layout(revision, positioning_only)
                    .map_err(|e| e.to_string())?;
            }
            Action::ClassKerning {
                operation,
                revision,
            } => {
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                self.editor
                    .edit_class_kerning(revision, operation)
                    .map_err(|e| e.to_string())?;
            }
            Action::KerningException {
                left,
                right,
                revision,
            } => {
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                self.editor
                    .zero_kerning_exception(revision, left, right)
                    .map_err(|e| e.to_string())?;
            }
            Action::Kerning {
                left,
                right,
                value,
                revision,
            } => {
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                self.editor
                    .set_kerning(revision, left, right, value)
                    .map_err(|e| e.to_string())?;
            }
            Action::SelectStableNode {
                reference,
                revision,
            } => {
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                if revision != self.editor.revision() {
                    return Err("Conflict".into());
                }
                let doc = self.editor.document();
                let address = if reference.definition.is_some() {
                    font_core::identity::resolve_definition_reference(doc, self.glyph, reference)
                } else if self.component_edit.is_some() {
                    None
                } else {
                    font_core::identity::resolve_in_glyph(doc, self.glyph, reference)
                        .or_else(|| font_core::identity::resolve(doc, reference))
                }
                .ok_or("node_reference_missing")?;
                if let Some(id) = reference.definition {
                    if self.editing_id() != Some(id) {
                        self.enter_component_edit(id)?;
                    }
                }
                if address.glyph != self.glyph {
                    self.images = Default::default();
                    self.snippets.clear_transient();
                    self.proof.active = false;
                }
                self.glyph = address.glyph;
                self.selected = Some((address.contour, address.point));
                self.selected_nodes.clear();
                self.selected_controls.clear();
                if let font_core::geometry::EditPoint::Anchor(i) = address.point {
                    self.selected_nodes.insert((address.contour, i));
                } else {
                    self.selected_controls
                        .insert((address.contour, address.point));
                }
            }
            Action::SelectNode {
                id,
                contour,
                anchor,
                revision,
            } => {
                if revision != self.editor.revision() {
                    return Err("Conflict".into());
                }
                if id != self.glyph || !self.pen.is_empty() {
                    return Err("edit_in_progress".into());
                }
                let geometry = self.editing_glyph().clone();
                let c = geometry.contours.get(contour).ok_or("InvalidGeometry")?;
                if anchor > c.segments.len() {
                    return Err("InvalidGeometry".into());
                }
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.selected_nodes
                    .insert((contour, font_core::geometry::canonical_anchor(c, anchor)));
                self.selected = Some((
                    contour,
                    font_core::geometry::EditPoint::Anchor(font_core::geometry::canonical_anchor(
                        c, anchor,
                    )),
                ));
            }
            Action::NodeMode {
                id,
                contour,
                anchor,
                smooth,
                revision,
            } => {
                if id != self.glyph || !self.pen.is_empty() {
                    return Err("edit_in_progress".into());
                }
                let mut g = self.editing_glyph().clone();
                let c = g.contours.get_mut(contour).ok_or("InvalidGeometry")?;
                font_core::geometry::set_smooth(c, anchor, smooth).map_err(|e| e.to_string())?;
                let anchor = font_core::geometry::canonical_anchor(c, anchor);
                g.status = GlyphStatus::Draft;
                self.commit_geometry(revision, g)?;
                self.selected = Some((contour, font_core::geometry::EditPoint::Anchor(anchor)));
            }

            Action::SplitSegment {
                id,
                contour,
                segment,
                revision,
            }
            | Action::DeleteSegmentEnd {
                id,
                contour,
                segment,
                revision,
            } => {
                if !self.pen.is_empty() || id != self.glyph {
                    return Err("edit_in_progress".into());
                }
                let split = matches!(a, Action::SplitSegment { .. });
                let mut g = self.editing_glyph().clone();
                let c = g.contours.get_mut(contour).ok_or("InvalidGeometry")?;
                if split {
                    font_core::geometry::split_segment(c, segment)
                } else {
                    font_core::geometry::delete_segment_end(c, segment)
                }
                .map_err(|e| e.to_string())?;
                g.status = GlyphStatus::Draft;
                self.commit_geometry(revision, g)?;
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.selected = Some((
                    contour,
                    font_core::geometry::EditPoint::Anchor(if split {
                        segment + 1
                    } else {
                        segment
                    }),
                ));
            }

            Action::AssignUnicode {
                id,
                input,
                revision,
            } => {
                if !self.pen.is_empty() {
                    return Err("edit_in_progress".into());
                }
                let codes = if input.trim().is_empty() {
                    Default::default()
                } else {
                    font_core::unicode::parse(&input, true).map_err(|e| e.to_string())?
                };
                self.editor
                    .assign_unicode(revision, id, codes)
                    .map_err(|e| e.to_string())?;
            }
            Action::FontProperties {
                properties,
                revision,
            } => {
                if !self.pen.is_empty() {
                    return Err("edit_in_progress".into());
                }
                self.editor
                    .set_properties(revision, properties)
                    .map_err(|e| e.to_string())?;
            }
            Action::AddPreset { preset, revision } => {
                if !self.pen.is_empty() {
                    return Err("edit_in_progress".into());
                }
                let codes = font_core::unicode::preset(&preset).map_err(|e| e.to_string())?;
                let ids = self
                    .editor
                    .add_characters(revision, &codes)
                    .map_err(|e| e.to_string())?;
                if let Some(id) = ids.first() {
                    self.selected = None;
                    self.selected_nodes.clear();
                    self.selected_controls.clear();
                    self.marquee = None;
                    self.glyph = *id;
                }
            }

            Action::AddCharacters {
                input,
                codepoints,
                revision,
            } => {
                let characters =
                    font_core::unicode::parse(&input, codepoints).map_err(|e| e.to_string())?;
                let ids = self
                    .editor
                    .add_characters(revision, &characters)
                    .map_err(|e| e.to_string())?;
                if let Some(id) = ids.first() {
                    self.selected = None;
                    self.selected_nodes.clear();
                    self.selected_controls.clear();
                    self.marquee = None;
                    self.glyph = *id;
                    self.pen.clear();
                    self.pen_edit = Default::default();
                }
            }
            Action::SelectGlyph { id } => {
                self.exit_component_edit()?;
                if !self.editor.document().glyphs.contains_key(&id) {
                    return Err("missing_glyph".into());
                }
                if let Some((master, _)) = &self.master_edit {
                    self.editor
                        .edit_source_master(
                            self.editor.revision(),
                            font_core::source_font::master_project::Edit::Capture {
                                id: *master,
                                glyph: id,
                            },
                        )
                        .map_err(|e| e.to_string())?;
                }
                self.glyph = id;
                self.selected = None;
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.pen.clear();
                self.pen_edit = Default::default();
            }
            Action::Tool { tool } => {
                self.selected = None;
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.tool = tool;
                self.pen.clear();
                self.pen_edit = Default::default();
            }
            Action::Zoom { value } => {
                if !value.is_finite() || !(0.2..=8.).contains(&value) {
                    return Err("invalid_zoom".into());
                }
                self.zoom = value;
            }
            Action::Pan { dx, dy } => {
                if !dx.is_finite() || !dy.is_finite() {
                    return Err("invalid_pan".into());
                }
                self.pan[0] = (self.pan[0] + dx).clamp(-10000., 10000.);
                self.pan[1] = (self.pan[1] + dy).clamp(-10000., 10000.);
            }
            Action::Locale { locale } => {
                self.workspace.revision =
                    self.workspace.revision.checked_add(1).ok_or("Conflict")?;
                self.workspace.locale = locale;
            }
            Action::Nodes => self.nodes = !self.nodes,
            Action::Fill => self.fill = !self.fill,
            Action::Review { id, revision } => {
                let mut g = self
                    .editor
                    .document()
                    .glyphs
                    .get(&id)
                    .ok_or("missing_glyph")?
                    .clone();
                g.status = if g.status == GlyphStatus::Reviewed {
                    GlyphStatus::Draft
                } else {
                    GlyphStatus::Reviewed
                };
                self.editor
                    .replace_glyph(revision, g)
                    .map_err(|e| e.to_string())?;
            }
            Action::AdjustSpacing {
                id,
                revision,
                left,
                right,
                height,
            } => {
                if self.editor.document().source_font.is_some()
                    || self.editing_id().is_some()
                    || self.proof.active
                    || self.has_draft()
                    || id != self.glyph
                {
                    return Err("edit_in_progress".into());
                }
                let mut glyph = self.editing_glyph().clone();
                font_core::glyph_spacing::adjust(&mut glyph, left, right, height)
                    .map_err(|error| error.to_string())?;
                if &glyph != self.editing_glyph() {
                    self.commit_geometry(revision, glyph)?;
                }
            }
            Action::Advance {
                value,
                revision,
                id,
            } => {
                let mut g = self
                    .editor
                    .document()
                    .glyphs
                    .get(&id)
                    .ok_or("missing_glyph")?
                    .clone();
                g.advance = value;
                self.editor
                    .replace_glyph(revision, g)
                    .map_err(|e| e.to_string())?;
            }
            Action::Undo { revision } => {
                self.selected = None;
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.pen.clear();
                self.pen_edit = Default::default();
                self.editor.undo(revision).map_err(|e| e.to_string())?;
                if !self.editor.document().glyphs.contains_key(&self.glyph) {
                    self.glyph = self
                        .editor
                        .document()
                        .glyphs
                        .keys()
                        .copied()
                        .find(|id| *id != 0)
                        .unwrap_or(0);
                }
            }
            Action::Redo { revision } => {
                self.selected = None;
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.pen.clear();
                self.pen_edit = Default::default();
                self.editor.redo(revision).map_err(|e| e.to_string())?;
            }
            Action::SetBooleanB => {
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                let selected = &self.snippets.contours;
                if selected.is_empty()
                    || selected.len() > 1024
                    || selected.iter().any(|&i| {
                        self.editing_glyph()
                            .contours
                            .get(i)
                            .is_none_or(|c| !c.closed)
                    })
                {
                    return Err("boolean_geometry".into());
                }
                self.boolean_b = (
                    self.epoch,
                    self.glyph,
                    self.editor.revision(),
                    selected.clone(),
                );
                self.snippets.contours.clear();
            }
            Action::ClearBooleanB => self.boolean_b.3.clear(),
            Action::SelectAllNodes => {
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                self.tool = Tool::Nodes;
                self.nodes = true;
                self.proof.active = false;
                self.proof.generation += 1;
                self.selected_controls.clear();
                self.selected_nodes = self
                    .editing_glyph()
                    .contours
                    .iter()
                    .enumerate()
                    .flat_map(|(ci, c)| {
                        font_core::geometry::edit_points(c)
                            .into_iter()
                            .filter_map(move |(p, _)| {
                                if let font_core::geometry::EditPoint::Anchor(i) = p {
                                    Some((ci, i))
                                } else {
                                    None
                                }
                            })
                    })
                    .collect();
                self.selected = None;
            }
            Action::ClearNodes => {
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.selected = None;
            }
            Action::MoveSelected { dx, dy, revision } => {
                if revision != self.editor.revision() {
                    return Err("Conflict".into());
                }
                if dx == 0. && dy == 0. {
                    return Ok(());
                }
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                let mut glyph = self.editing_glyph().clone();
                font_core::point_transform::transform(
                    &mut glyph.contours,
                    &self.point_selection(),
                    [1., 1.],
                    0.,
                    [dx, dy],
                )
                .map_err(|e| e.to_string())?;
                glyph.status = GlyphStatus::Draft;
                self.commit_geometry(revision, glyph)?;
            }
            Action::SelectAllControls => {
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                self.tool = Tool::Nodes;
                self.nodes = true;
                self.proof.active = false;
                self.proof.generation += 1;
                self.selected_nodes.clear();
                self.selected = None;
                self.selected_controls = self
                    .editing_glyph()
                    .contours
                    .iter()
                    .enumerate()
                    .flat_map(|(ci, c)| {
                        font_core::geometry::edit_points(c)
                            .into_iter()
                            .filter_map(move |(p, _)| {
                                (!matches!(p, font_core::geometry::EditPoint::Anchor(_)))
                                    .then_some((ci, p))
                            })
                    })
                    .collect();
            }
            Action::TransformSelected {
                scale,
                angle,
                revision,
            } => {
                if revision != self.editor.revision() {
                    return Err("Conflict".into());
                }
                if self.has_draft() {
                    return Err("edit_in_progress".into());
                }
                if scale == [1., 1.] && angle == 0. {
                    return Ok(());
                }
                let mut glyph = self.editing_glyph().clone();
                font_core::point_transform::transform(
                    &mut glyph.contours,
                    &self.point_selection(),
                    scale,
                    angle,
                    [0., 0.],
                )
                .map_err(|e| e.to_string())?;
                glyph.status = GlyphStatus::Draft;
                self.commit_geometry(revision, glyph)?;
            }
            Action::SplitPath {
                id,
                contour,
                anchor,
                revision,
            } => {
                if self.has_draft() || id != self.glyph {
                    return Err("edit_in_progress".into());
                }
                let mut glyph = self.editing_glyph().clone();
                let parts = font_core::path_edit::split(
                    glyph.contours.get(contour).ok_or("InvalidGeometry")?,
                    anchor,
                )
                .map_err(|e| e.to_string())?;
                glyph.contours.splice(contour..=contour, parts);
                glyph.status = GlyphStatus::Draft;
                self.commit_geometry(revision, glyph)?;
                self.selected = None;
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.snippets.contours.clear();
            }
            Action::ContinuePath {
                id,
                contour,
                anchor,
                revision,
            } => self.continue_path(id, contour, anchor, revision)?,
            Action::JoinPaths {
                id,
                contour,
                anchor,
                target,
                target_end,
                revision,
            } => {
                if self.has_draft() || id != self.glyph {
                    return Err("edit_in_progress".into());
                }
                if revision != self.editor.revision() {
                    return Err("Conflict".into());
                }
                let mut glyph = self.editing_glyph().clone();
                let first = glyph.contours.get(contour).ok_or("InvalidGeometry")?;
                if first.closed
                    || first.segments.is_empty()
                    || !(anchor == 0 || anchor == first.segments.len())
                {
                    return Err("InvalidGeometry".into());
                }
                if contour == target {
                    if (anchor == 0) == !target_end {
                        return Err("InvalidGeometry".into());
                    }
                    font_core::path_edit::set_closed(&mut glyph.contours[contour], true)
                        .map_err(|e| e.to_string())?;
                } else {
                    let second = glyph.contours.get(target).ok_or("InvalidGeometry")?;
                    let joined = font_core::path_edit::join(first, anchor == 0, second, target_end)
                        .map_err(|e| e.to_string())?;
                    glyph.contours[contour] = joined;
                    glyph.contours.remove(target);
                }
                glyph.status = GlyphStatus::Draft;
                self.commit_geometry(revision, glyph)?;
                self.selected = None;
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.snippets.contours.clear();
            }
            Action::FinishPen => self.finish_pen(true)?,
            Action::FinishOpenPen => self.finish_pen(false)?,
            Action::BackPen => {
                if self.pen.len() == 1 && self.pen_edit.source.is_some() {
                    self.pen.clear();
                    self.pen_edit = Default::default();
                } else {
                    self.pen.pop();
                    self.pen_edit.handles.truncate(self.pen.len());
                    self.pen_edit.incoming.truncate(self.pen.len());
                }
                self.pen_edit.pressed = None;
            }
            Action::PathOperation {
                id,
                contour,
                segment,
                operation,
                revision,
            } => {
                if id != self.glyph || !self.pen.is_empty() {
                    return Err("edit_in_progress".into());
                }
                let mut g = self.editing_glyph().clone();
                let c = g.contours.get_mut(contour).ok_or("InvalidGeometry")?;
                match operation.as_str() {
                    "reverse" => font_core::path_edit::reverse(c),
                    "toggle_closed" => font_core::path_edit::set_closed(c, !c.closed),
                    "straighten" => font_core::path_edit::straighten(c, segment),
                    _ => return Err("InvalidGeometry".into()),
                }
                .map_err(|e| e.to_string())?;
                g.status = GlyphStatus::Draft;
                self.commit_geometry(revision, g)?;
                self.selected = None;
                self.selected_nodes.clear();
                self.selected_controls.clear();
                self.marquee = None;
                self.snippets.contours.clear();
            }
            Action::Cancel => {
                self.drag = None;
                self.pen.clear();
                self.pen_edit = Default::default();
                self.cancel_marquee();
            }
            Action::ResetView => {
                if self.component_edit.is_some() {
                    self.fit_component_view();
                } else {
                    self.zoom = 1.;
                    self.pan = [0., 0.];
                }
            }
        }
        self.refresh_component_edit();
        self.refresh_master_edit();
        Ok(())
    }
}
