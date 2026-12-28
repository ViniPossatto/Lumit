use super::{dependencies::references, Document};
use std::collections::HashSet;
use uuid::Uuid;

impl Document {
    #[must_use]
    pub fn exports_like(&self, other: &Self, comp: Uuid) -> bool {
        if self.anti_aliasing != other.anti_aliasing
            || self.colour_depth != other.colour_depth
            || self.colour_mixing != other.colour_mixing
            || self.colour != other.colour
            || self.grade_groups != other.grade_groups
        {
            return false;
        }
        let mut seen = HashSet::from([comp]);
        let mut next = vec![comp];
        while let Some(id) = next.pop() {
            if self.item(id) != other.item(id)
                || self.transcripts.get(&id) != other.transcripts.get(&id)
                || self.proxies.get(&id) != other.proxies.get(&id)
            {
                return false;
            }
            if let Some(comp) = self.comp(id) {
                next.extend(
                    references(comp)
                        .map(|(id, _)| id)
                        .filter(|id| seen.insert(*id)),
                );
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::edits::{base_layer, new_comp_ops, CompSettings};
    use crate::model::{Document, LayerKind};
    use crate::ops::apply;

    #[test]
    fn an_edit_shows_in_the_compositions_that_reach_it_until_it_is_undone() {
        let mut doc = Document::new();
        let [outer, inner, apart] = [(); 3].map(|()| {
            let (comp, ops) = new_comp_ops(&doc, CompSettings::default(), None);
            for op in &ops {
                apply(&mut doc, op).unwrap();
            }
            comp
        });
        let span = doc.comp(outer).unwrap().duration.0;
        let nested = LayerKind::Precomp { comp: inner };
        let layer = base_layer("Inner".into(), nested, span, Default::default());
        doc.comp_mut(outer).unwrap().layers.push(layer);

        let mut edited = doc.clone();
        edited.comp_mut(inner).unwrap().width += 2;
        assert!(!doc.exports_like(&edited, inner));
        assert!(!doc.exports_like(&edited, outer));
        assert!(doc.exports_like(&edited, apart));
        edited.comp_mut(inner).unwrap().width -= 2;
        assert!(doc.exports_like(&edited, outer));
    }
}
