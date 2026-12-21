pub(crate) enum DocumentOperation {
    InspectExit,
    Exit {
        documents: Vec<(u64, u64)>,
    },
    SaveForExit {
        document_id: u64,
        version: u64,
        path: Option<String>,
    },
    Inspect,
    Close {
        document_id: u64,
        version: u64,
        save: bool,
        path: Option<String>,
    },
    Save {
        document_id: u64,
        version: u64,
        save_as: bool,
        path: Option<String>,
    },
    Open {
        document_id: u64,
        version: u64,
        save: bool,
        path: Option<String>,
        open_path: Option<String>,
    },
    New {
        document_id: u64,
        version: u64,
        save: bool,
        path: Option<String>,
    },
}
