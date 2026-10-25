// commands/pool.rs — Reuse a single HOSxP pool for the whole session.

use mysql::Pool;

use crate::db::{hosxp, local};
use crate::state::AppState;

/// Runs `op` with the active HOSxP pool, creating and caching it on first use.
pub fn with_hosxp_pool<T>(
    state: &AppState,
    op: impl FnOnce(&Pool) -> Result<T, String>,
) -> Result<T, String> {
    let mut pool_guard = state.hosxp_pool.lock().map_err(|e| e.to_string())?;

    if pool_guard.is_none() {
        let settings = {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            local::get_hosxp_settings(&db).map_err(|e| e.to_string())?
        };

        if settings.host.trim().is_empty() || settings.username.trim().is_empty() {
            return Err("ยังไม่ได้ตั้งค่าการเชื่อมต่อ HOSxP กรุณาตั้งค่าการเชื่อมต่อก่อนเข้าสู่ระบบ".to_string());
        }

        let pool = hosxp::create_pool(&settings)?;
        *pool_guard = Some(pool);
    }

    let pool = pool_guard
        .as_ref()
        .ok_or_else(|| "ไม่พบการเชื่อมต่อ HOSxP".to_string())?;
    op(pool)
}
