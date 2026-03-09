// 共有単語データ構造体
#[derive(Debug)]
pub struct EnSharedWordData {
    pub words: Vec<Vec<u8>>,
    pub word_surfaces: Vec<String>,
    pub contexts: Vec<(usize, Range<usize>)>,
    pub importances: Vec<f64>,
}

impl EnSharedWordData {
    pub fn new(
        words: Vec<Vec<u8>>,
        word_surfaces: Vec<String>,
        contexts: Vec<(usize, Range<usize>)>,
        importances: Vec<f64>,
    ) -> Self {
        Self { words, word_surfaces, contexts, importances }
    }
}

#[derive(Debug)]
pub struct EnState {
    // Mutable fields (clone per state)
    h: usize,
    w: usize,
    state: Vec<Vec<u8>>,
    right: Vec<Vec<bool>>,
    down: Vec<Vec<bool>>,
    is_used_words: Vec<bool>,
    pub evaluated_score: i64,

    // Immutable shared data
    shared_data: Arc<SharedWordData>,
}
