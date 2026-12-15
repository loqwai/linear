pub(crate) struct Issue {
    pub(crate) identifier: String,
    pub(crate) title: String,
    pub(crate) url: String,
    pub(crate) sort_order: f64,
    pub(crate) description: String,
    pub(crate) labels: Vec<String>,
}
