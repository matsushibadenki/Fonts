use super::{Drag, Model};
use font_core::{workspace::Tool, GlyphStatus};

impl Model {
    pub fn pointer(&mut self, phase: &str, x: f64, y: f64) -> Result<(), String> {
        self.pointer_modified(phase, x, y, false)
    }
    pub fn pointer_modified(
        &mut self,
        phase: &str,
        x: f64,
        y: f64,
        alt: bool,
    ) -> Result<(), String> {
        self.pointer_input(phase, x, y, alt, false)
    }
    pub fn pointer_input(
        &mut self,
        phase: &str,
        x: f64,
        y: f64,
        alt: bool,
        shift: bool,
    ) -> Result<(), String> {
        if crate::updates::installing() {
            return Err("update_installing".into());
        }
        if !x.is_finite() || !y.is_finite() {
            return Err("invalid_point".into());
        }
        if self.editor.document().source_font.is_some() && self.master_edit.is_none() {
            return Ok(());
        }
        if self.proof.active {
            if self.proof.source.is_some() || self.proof.color.is_some() {
                return Ok(());
            }
            if phase == "down" {
                if let Some(font) = self.proof.font.as_ref() {
                    let width = if self.proof.reference.is_some() {
                        self.size[0] / 2.
                    } else {
                        self.size[0]
                    };
                    if x < width {
                        let layout = font_core::proof::layout(font, &self.proof.settings, width);
                        if let Some(id) = layout
                            .placements
                            .iter()
                            .find(|p| {
                                x >= p.left
                                    && x <= p.left + p.width
                                    && y + self.proof.settings.scroll >= p.top
                                    && y + self.proof.settings.scroll <= p.bottom
                            })
                            .and_then(|p| p.source)
                        {
                            self.selected = None;
                            self.selected_nodes.clear();
                            self.selected_controls.clear();
                            self.marquee = None;
                            self.snippets.clear_transient();
                            self.images = Default::default();
                            self.glyph = id;
                            self.proof.active = false;
                            self.proof.generation += 1;
                        }
                    }
                }
            }
            return Ok(());
        }
        if self.tool == Tool::Pen {
            return self.pen_pointer(phase, [x, y], false);
        }
        let master_topology = self
            .master_edit
            .as_ref()
            .and_then(|_| {
                self.editor
                    .document()
                    .source_font
                    .as_ref()?
                    .masters
                    .as_ref()?
                    .topologies
                    .get(&(self.glyph as u16))
            })
            .cloned();
        let shift = shift && master_topology.is_none();
        let p = self.viewport().document([x, y]);
        let valid_point = p.iter().all(|v| v.is_finite() && v.abs() <= 1_000_000.);
        if matches!(phase, "down" | "move") && !valid_point {
            return Err("invalid_point".into());
        }
        match phase {
            "down" if self.tool == Tool::Nodes && self.nodes => {
                self.drag = None;
                let g = self.editing_glyph().clone();
                let v = self.viewport();
                let found = g
                    .contours
                    .iter()
                    .enumerate()
                    .flat_map(|(ci, c)| {
                        font_core::geometry::edit_points(c)
                            .into_iter()
                            .map(move |(point, p)| (ci, point, p))
                    })
                    .filter_map(|(ci, point, p)| {
                        let q = v.screen(p);
                        let distance = (q[0] - x).hypot(q[1] - y);
                        (distance < 10.).then_some((ci, point, distance))
                    })
                    .min_by(|a, b| a.2.total_cmp(&b.2));
                if found.is_none() && master_topology.is_none() {
                    self.begin_marquee(p, shift);
                    return Ok(());
                }
                if let Some((ci, point, _)) = found {
                    let contained = match point {
                        font_core::geometry::EditPoint::Anchor(i) => {
                            self.selected_nodes.contains(&(ci, i))
                        }
                        _ => self.selected_controls.contains(&(ci, point)),
                    };
                    if !shift && !contained {
                        self.selected_nodes.clear();
                        self.selected_controls.clear();
                    }
                    let keep = !shift || !contained;
                    match point {
                        font_core::geometry::EditPoint::Anchor(i) => {
                            if keep {
                                self.selected_nodes.insert((ci, i));
                            } else {
                                self.selected_nodes.remove(&(ci, i));
                            }
                        }
                        _ => {
                            if keep {
                                self.selected_controls.insert((ci, point));
                            } else {
                                self.selected_controls.remove(&(ci, point));
                            }
                        }
                    }
                    if !keep {
                        self.selected = self.point_selection().first().copied();
                        return Ok(());
                    }
                }
                self.selected = found.map(|(ci, point, _)| (ci, point));
                if let Some((contour, anchor, _)) = found {
                    let locked = self.locked_contours();
                    if self.point_selection().iter().any(|&(ci, _)| {
                        g.contours[ci]
                            .identity
                            .contours
                            .first()
                            .is_some_and(|&id| locked.contains(&id))
                    }) {
                        return Ok(());
                    }
                    let origin = p;
                    let position =
                        font_core::geometry::point_position(&g.contours[contour], anchor)
                            .ok_or("InvalidGeometry")?;
                    self.drag = Some(Drag {
                        controls: self.selected_controls.clone(),
                        points: self.selected_nodes.clone(),
                        origin,
                        position,
                        independent: alt,
                        original: g.clone(),
                        draft: g.clone(),
                        contour,
                        anchor,
                        revision: self.editor.revision(),
                    });
                }
            }
            "move" => {
                if self.marquee.is_some() {
                    self.update_marquee(p);
                    return Ok(());
                }
                if let Some(d) = self.drag.as_mut() {
                    if let Some(topology) = &master_topology {
                        d.draft.contours = topology
                            .move_node(
                                &d.original.contours,
                                d.contour,
                                d.anchor,
                                [
                                    d.position[0] + p[0] - d.origin[0],
                                    d.position[1] + p[1] - d.origin[1],
                                ],
                            )
                            .map_err(|e| e.to_string())?;
                        return Ok(());
                    }
                    if d.points.len() + d.controls.len() > 1 {
                        let mut contours = d.original.contours.clone();
                        font_core::point_transform::transform(
                            &mut contours,
                            &d.points
                                .iter()
                                .map(|&(ci, i)| (ci, font_core::geometry::EditPoint::Anchor(i)))
                                .chain(d.controls.iter().copied())
                                .collect(),
                            [1., 1.],
                            0.,
                            [p[0] - d.origin[0], p[1] - d.origin[1]],
                        )
                        .map_err(|e| e.to_string())?;
                        d.draft.contours = contours;
                        return Ok(());
                    }
                    let p = [
                        d.position[0] + p[0] - d.origin[0],
                        d.position[1] + p[1] - d.origin[1],
                    ];
                    let c = &mut d.draft.contours[d.contour];
                    d.independent |= alt;
                    if d.independent {
                        font_core::path_edit::move_independent(c, d.anchor, p)
                    } else {
                        font_core::geometry::move_point(c, d.anchor, p)
                    }
                    .map_err(|e| e.to_string())?;
                }
            }
            "up" => {
                if self.marquee.is_some() {
                    if valid_point {
                        self.update_marquee(p);
                    }
                    self.marquee = None;
                    return Ok(());
                }
                if let Some(mut d) = self.drag.take() {
                    if d.original != d.draft {
                        d.draft.status = GlyphStatus::Draft;
                        self.commit_geometry(d.revision, d.draft)?;
                    }
                }
            }
            "cancel" => {
                self.drag = None;
                self.cancel_marquee();
            }
            "down" => {}
            _ => return Err("invalid_pointer_phase".into()),
        }
        Ok(())
    }
}
