// state.rs — Application state

use mysql::Pool;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};

use crate::models::SessionUser;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub hosxp_pool: Mutex<Option<Pool>>,
    pub session: Mutex<Option<SessionUser>>,
}

impl AppState {
    pub fn new(conn: Connection) -> Arc<Self> {
        Arc::new(AppState {
            db: Mutex::new(conn),
            hosxp_pool: Mutex::new(None),
            session: Mutex::new(None),
        })
    }

    pub fn set_session(&self, user: Option<SessionUser>) -> Result<(), String> {
        *self
            .session
            .lock()
            .map_err(|_| "ระบบเซสชันขัดข้อง".to_string())? = user;
        Ok(())
    }

    pub fn require_session(&self) -> Result<SessionUser, String> {
        self.session
            .lock()
            .map_err(|_| "ระบบเซสชันขัดข้อง".to_string())?
            .clone()
            .ok_or_else(|| "กรุณาเข้าสู่ระบบก่อนใช้งาน".to_string())
    }
}
