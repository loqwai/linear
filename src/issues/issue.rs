pub(crate) struct Issue {
    pub(crate) identifier: String,
    pub(crate) title: String,
    pub(crate) sort_order: f64,
    pub(crate) labels: Vec<String>,
}

pub(crate) struct DetailedIssue {
    pub(crate) identifier: String,
    pub(crate) title: String,
    pub(crate) url: String,
    pub(crate) description: String,
    pub(crate) links: Vec<Link>,
    pub(crate) comments: Vec<Comment>,
}

pub(crate) struct Link {
    pub(crate) title: String,
    pub(crate) url: String,
}

pub(crate) struct Comment {
    pub(crate) author: Option<String>,
    pub(crate) created_at: String,
    pub(crate) body: String,
}
