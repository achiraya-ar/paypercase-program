// commands/connection.rs — HOSxP connection management commands
// Connection settings are encrypted before being written to SQLite and are
// never sent back to the webview as readable values.

use std::sync::Arc;
use tauri::State;

use super::pool::with_hosxp_pool;
use crate::db::{hosxp, local};
use crate::models::{ConnectionTestResult, HosxpSettings};
use crate::state::AppState;

/// ทดสอบการเชื่อมต่อ HOSxP (ไม่บันทึก pool)
#[tauri::command(async)]
pub fn test_hosxp_connection(settings: HosxpSettings) -> ConnectionTestResult {
    hosxp::test_connection(&settings)
}

/// เชื่อมต่อ HOSxP, เข้ารหัสและบันทึกค่าที่ตั้งไว้ลง SQLite
#[tauri::command(async)]
pub fn connect_hosxp(
    settings: HosxpSettings,
    state: State<'_, Arc<AppState>>,
) -> Result<ConnectionTestResult, String> {
    let pool = match hosxp::create_pool(&settings) {
        Ok(pool) => pool,
        Err(e) => {
            return Ok(ConnectionTestResult {
                ok: false,
                message: format!("เชื่อมต่อไม่สำเร็จ ❌\n{}", e),
            });
        }
    };
    if let Err(e) = hosxp::ping(&pool) {
        return Ok(ConnectionTestResult {
            ok: false,
            message: format!("เชื่อมต่อไม่สำเร็จ ❌\n{}", e),
        });
    }

    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        local::save_hosxp_settings(&db, &settings).map_err(|e| e.to_string())?;
    }

    let mut pool_guard = state.hosxp_pool.lock().map_err(|e| e.to_string())?;
    *pool_guard = Some(pool);
    Ok(ConnectionTestResult {
        ok: true,
        message: "เชื่อมต่อสำเร็จ ✅".to_string(),
    })
}

/// ตัดการเชื่อมต่อ HOSxP
#[tauri::command]
pub fn disconnect_hosxp(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut pool_guard = state.hosxp_pool.lock().map_err(|e| e.to_string())?;
    *pool_guard = None;
    Ok(())
}

/// ตรวจสอบว่าเชื่อมต่อ HOSxP อยู่หรือไม่
#[tauri::command]
pub fn is_hosxp_connected(state: State<'_, Arc<AppState>>) -> Result<bool, String> {
    let pool_guard = state.hosxp_pool.lock().map_err(|e| e.to_string())?;
    Ok(pool_guard.is_some())
}

/// Auto-connect โดยใช้ pool ที่มีอยู่ หรือสร้างจากค่าที่บันทึกไว้
#[tauri::command(async)]
pub fn auto_connect(state: State<'_, Arc<AppState>>) -> Result<ConnectionTestResult, String> {
    let result = with_hosxp_pool(state.inner().as_ref(), hosxp::ping);

    match result {
        Ok(()) => Ok(ConnectionTestResult {
            ok: true,
            message: "เชื่อมต่อ HOSxP พร้อมใช้งาน".to_string(),
        }),
        Err(e) => {
            if let Ok(mut pool_guard) = state.hosxp_pool.lock() {
                *pool_guard = None;
            }
            Ok(ConnectionTestResult {
                ok: false,
                message: e,
            })
        }
    }
}
