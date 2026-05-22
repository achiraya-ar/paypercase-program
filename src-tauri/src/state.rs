// state.rs — Application state

use mysql::Pool;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};

pub struct AppState {
    pub db: Mutex<Connection>,
    pub hosxp_pool: Mutex<Option<Pool>>,
}

impl AppState {
    pub fn new(conn: Connection) -> Arc<Self> {
        Arc::new(AppState {
            db: Mutex::new(conn),
            hosxp_pool: Mutex::new(None),
        })
    }
}
