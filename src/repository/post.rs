pub type DynPostRepository = Arc<dyn PostRepository + Send + Sync>;
