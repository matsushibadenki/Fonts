use crate::model::Model;
use font_core::{glyph_spacing, Glyph, Point};
use font_renderer::Viewport;

pub struct Drag {
    pub viewport: Viewport,
    pub draft: Glyph,
    token: String,
    revision: u64,
    start: Point,
    bounds: [Point; 2],
    handle: usize,
}

impl Model {
    pub fn spacing_available(&self) -> bool {
        !self.proof.active
            && self.editor.document().source_font.is_none()
            && self.editing_id().is_none()
            && !self.has_draft()
            && self.locked_contours().is_empty()
    }

    pub fn spacing_pointer(
        &mut self,
        phase: &str,
        point: Point,
        token: &str,
    ) -> Result<(), String> {
        if phase == "down" {
            if !self.spacing_available() || point.iter().any(|value| !value.is_finite()) {
                return Ok(());
            }
            let glyph = self.editing_glyph();
            let Some(bounds) = glyph_spacing::bounds(&glyph.contours) else {
                return Ok(());
            };
            if bounds[1][1] <= bounds[0][1] {
                return Ok(());
            }
            let viewport = self.viewport();
            let nearest = glyph_spacing::handles(bounds, glyph.advance)
                .into_iter()
                .enumerate()
                .map(|(index, handle)| {
                    let screen = viewport.screen(handle);
                    (index, (screen[0] - point[0]).hypot(screen[1] - point[1]))
                })
                .filter(|(_, distance)| *distance <= 11.)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((handle, _)) = nearest {
                self.spacing_drag = Some(Drag {
                    viewport,
                    draft: glyph.clone(),
                    token: token.to_owned(),
                    revision: self.editor.revision(),
                    start: point,
                    bounds,
                    handle,
                });
            }
            return Ok(());
        }

        let Some(mut drag) = self.spacing_drag.take() else {
            return Ok(());
        };
        if drag.token != token {
            self.spacing_drag = Some(drag);
            return Ok(());
        }
        if phase == "cancel"
            || drag.revision != self.editor.revision()
            || drag.draft.id != self.glyph
        {
            return Ok(());
        }

        let original = self.editing_glyph();
        let [min, max] = drag.bounds;
        let delta = [
            (point[0] - drag.start[0]) / drag.viewport.scale(),
            (drag.start[1] - point[1]) / drag.viewport.scale(),
        ];
        let mut left = min[0];
        let mut right = original.advance - max[0];
        let mut height = max[1] - min[1];
        match drag.handle {
            0 => left += delta[0].clamp(-original.advance, 65535. - original.advance),
            1 => right += delta[0].clamp(-original.advance, 65535. - original.advance),
            _ => {
                let edge = glyph_spacing::handles(drag.bounds, original.advance)[2][1];
                height *= (1. + delta[1] / edge).clamp(0.001, 100.);
            }
        }
        let mut draft = original.clone();
        if (left == min[0] && right == original.advance - max[0] && height == max[1] - min[1])
            || (glyph_spacing::adjust(&mut draft, left, right, height).is_ok()
                && draft.validate().is_ok())
        {
            drag.draft = draft;
        }
        if phase == "up" {
            if &drag.draft != original {
                self.commit_geometry(drag.revision, drag.draft)?;
            }
        } else {
            self.spacing_drag = Some(drag);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Action;
    use font_core::{workspace::Workspace, Contour, Segment};

    #[test]
    fn each_handle_previews_then_commits_once_or_cancels() {
        for handle in 0..3 {
            let mut model = Model::new(Workspace::default());
            let mut glyph = model.editing_glyph().clone();
            glyph.contours = vec![Contour {
                start: [10., 0.],
                segments: vec![Segment::Line { end: [200., 300.] }],
                closed: true,
                identity: Default::default(),
                smooth: Default::default(),
            }];
            model.editor.replace_glyph(0, glyph).unwrap();
            let before = model.editor.document().clone();
            let viewport = model.viewport();
            let glyph = model.editing_glyph();
            let bounds = glyph_spacing::bounds(&glyph.contours).unwrap();
            let start = viewport.screen(glyph_spacing::handles(bounds, glyph.advance)[handle]);
            let end = [start[0] + 20., start[1] - 20.];
            model.spacing_pointer("down", start, "cancel").unwrap();
            model.spacing_pointer("move", end, "cancel").unwrap();
            assert_ne!(&model.visible_glyph(), model.editing_glyph());
            assert_eq!(model.editor.document(), &before);
            model.spacing_pointer("cancel", end, "cancel").unwrap();
            assert_eq!(&model.visible_glyph(), model.editing_glyph());
            model.spacing_pointer("down", start, "apply").unwrap();
            model.spacing_pointer("move", end, "apply").unwrap();
            model.spacing_pointer("up", end, "apply").unwrap();
            assert_eq!(model.editor.revision(), 2);
            let after = model.editor.document().clone();
            model.action(Action::Undo { revision: 2 }).unwrap();
            assert_eq!(model.editor.document(), &before);
            model.action(Action::Redo { revision: 3 }).unwrap();
            assert_eq!(model.editor.document(), &after);
        }
    }
}
