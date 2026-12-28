use super::*;
use lumit_core::model::Document;
use std::sync::Weak;

pub(crate) fn has_edits(
    id: u32,
    comp: Uuid,
    doc: &std::sync::Arc<lumit_core::model::Document>,
) -> bool {
    let guard = slot().lock().unwrap_or_else(|p| p.into_inner());
    guard.queue.iter().any(|item| item.id == id && item.comp == comp &&
        matches!(&item.source,Source::Document(before) if !std::sync::Arc::ptr_eq(before,doc)))
}

type Compared = (u32, Weak<Document>, Weak<Document>, bool);

static COMPARED: Mutex<Vec<Compared>> = Mutex::new(Vec::new());

pub(crate) fn older_edits(doc: &Arc<Document>) -> Vec<u32> {
    let waiting: Vec<_> = {
        let guard = slot().lock().unwrap_or_else(|p| p.into_inner());
        (guard.queue.iter())
            .filter(|item| matches!(item.state, ItemState::Waiting))
            .filter(|item| item.group.is_none() && item.version.is_empty())
            .filter_map(|item| match &item.source {
                Source::Document(queued) if queued.id == doc.id => {
                    Some((item.id, item.comp, queued.clone()))
                }
                _ => None,
            })
            .collect()
    };
    let mut compared = COMPARED.lock().unwrap_or_else(|p| p.into_inner());
    let now = Arc::downgrade(doc);
    *compared = (waiting.into_iter())
        .map(|(id, comp, queued)| {
            let was = Arc::downgrade(&queued);
            let known = (compared.iter())
                .find(|(i, q, d, _)| *i == id && q.ptr_eq(&was) && d.ptr_eq(&now))
                .map(|(.., older)| *older);
            let older = known.unwrap_or_else(|| {
                !Arc::ptr_eq(&queued, doc)
                    && doc.comp(comp).is_some()
                    && !queued.exports_like(doc, comp)
            });
            (id, was, now.clone(), older)
        })
        .collect();
    (compared.iter())
        .filter(|(.., older)| *older)
        .map(|(id, ..)| *id)
        .collect()
}

pub(crate) fn update_snapshot(
    id: u32,
    comp: Uuid,
    doc: std::sync::Arc<lumit_core::model::Document>,
    restart: bool,
) -> bool {
    let Some(source) = doc.comp(comp) else {
        return false;
    };
    let mut guard = slot().lock().unwrap_or_else(|p| p.into_inner());
    let Some(index) = guard.queue.iter().position(|item| item.id == id) else {
        return false;
    };
    let item = &guard.queue[index];
    let Source::Document(previous) = &item.source else {
        return false;
    };
    if item.comp != comp || item.group.is_some() || !item.version.is_empty() {
        return false;
    }
    match item.state {
        ItemState::Waiting if !restart => {}
        #[cfg(not(target_arch = "wasm32"))]
        ItemState::Running
            if guard.current == Some(id)
                && item.paused
                && super::super::export_format(&item.spec.codec)
                    .is_ok_and(|format| format.resumable()) =>
        {
            let Some(handle) = &guard.handle else {
                return false;
            };
            if restart {
                if !handle.restart_with(doc.clone()) {
                    return false;
                }
            } else if std::sync::Arc::ptr_eq(previous, &doc) {
                handle.hold(false);
            } else if !handle.resume_with(doc.clone(), Some(crate::framecache::disk::free_bytes)) {
                return false;
            }
            guard.queue[index].paused = false;
        }
        _ => return false,
    }
    let item = &mut guard.queue[index];
    item.comp_name.clone_from(&source.name);
    item.source = Source::Document(doc);
    item.kept = None;
    changed();
    true
}

pub(crate) fn keep_analyses(closing: impl Fn(Uuid) -> bool) {
    let mut guard = slot().lock().unwrap_or_else(|p| p.into_inner());
    for item in &mut guard.queue {
        if let (ItemState::Waiting, Source::Document(doc), None) =
            (&item.state, &item.source, &item.kept)
        {
            if closing(doc.id) {
                item.kept = Some(ExportAnalyses::new(doc));
            }
        }
    }
}
