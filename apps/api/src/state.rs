use crate::infrastructure::database::Database;

#[derive(Clone)]
pub struct AppState {
    pub database: Database,
}

impl AppState {
    pub fn new(database: Database) -> Self { Self { database } }
}
