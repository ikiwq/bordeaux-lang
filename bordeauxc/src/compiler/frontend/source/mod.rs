use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

pub struct Source {
    pub path: PathBuf,
    pub content: String,
}

pub struct SourceManager {
    sources: Vec<&'static Source>,
    source_ids: HashMap<PathBuf, u32>,
}

thread_local! {
    static MANAGER: RefCell<SourceManager> = RefCell::new(SourceManager::new());
}

impl SourceManager {
    pub fn new() -> Self {
        SourceManager {
            sources: Vec::new(),
            source_ids: HashMap::new(),
        }
    }

    pub fn put_source(path: PathBuf, content: String) -> u32 {
        MANAGER.with(|m| {
            let manager = &mut *m.borrow_mut();

            let id = manager.sources.len() as u32;
            manager.source_ids.insert(path.clone(), id);

            let source = Box::leak(Box::new(Source { path, content }));
            manager.sources.push(source);

            id
        })
    }

    pub fn get_source(id: u32) -> Option<&'static Source> {
        MANAGER.with(|m| m.borrow().sources.get(id as usize).copied())
    }

    pub fn get_path_id(path: &PathBuf) -> Option<u32> {
        MANAGER.with(|m| m.borrow().source_ids.get(path).copied())
    }
}
