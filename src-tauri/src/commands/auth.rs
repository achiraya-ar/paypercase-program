// commands/auth.rs — HOSxP officer authentication commands

use std::sync::Arc;
use tauri::State;

use crate::auth;
use crate::db::{hosxp, local};
use crate::models::SessionUser;
use crate::state::AppState;

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginInput {
    username: String,
    password: String,
}

/// ตรวจสอบว่ามีการบันทึกค่าการเชื่อมต่อ HOSxP หรือไม่ (ไม่เปิดเผยค่า)
#[tauri::command]
pub fn connection_configured(state: State<'_, Arc<AppState>>) -> Result<bool, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let settings = local::get_hosxp_settings(&db).map_err(|e| e.to_string())?;
    Ok(!settings.host.trim().is_empty() && !settings.username.trim().is_empty())
}

/// เข้าสู่ระบบด้วยบัญชีเจ้าหน้าที่จากตาราง officer ของ HOSxP
#[tauri::command]
pub fn login(input: LoginInput, state: State<'_, Arc<AppState>>) -> Result<SessionUser, String> {
    let username = input.username.trim();
    if username.is_empty() {
        return Err("กรุณากรอกชื่อผู้ใช้".to_string());
    }
    if username.chars().count() > 100 {
        return Err("ชื่อผู้ใช้ยาวเกินไป".to_string());
    }
    if input.password.is_empty() {
        return Err("กรุณากรอกรหัสผ่าน".to_string());
    }
    if input.password.chars().count() > 200 {
        return Err("รหัสผ่านยาวเกินไป".to_string());
    }

    state.set_session(None)?;

    let settings = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        local::get_hosxp_settings(&db).map_err(|e| e.to_string())?
    };

    if settings.host.trim().is_empty() || settings.username.trim().is_empty() {
        return Err("ยังไม่ได้ตั้งค่าการเชื่อมต่อ HOSxP กรุณาตั้งค่าการเชื่อมต่อก่อนเข้าสู่ระบบ".to_string());
    }

    let pool = hosxp::create_pool(&settings)
        .map_err(|_| "เชื่อมต่อฐานข้อมูล HOSxP ไม่สำเร็จ กรุณาตรวจสอบการตั้งค่าการเชื่อมต่อ".to_string())?;

    let Some(account) = hosxp::fetch_officer(&pool, username)? else {
        return Err("ชื่อผู้ใช้หรือรหัสผ่านไม่ถูกต้อง".to_string());
    };
    if account.auth_type_id != 1 {
        return Err("บัญชีนี้ใช้การยืนยันตัวตนแบบ LDAP ซึ่งยังไม่เปิดใช้งาน".to_string());
    }
    if !account.active.eq_ignore_ascii_case("Y") {
        return Err("บัญชีนี้ถูกปิดใช้งาน กรุณาติดต่อผู้ดูแลระบบ".to_string());
    }
    if !auth::verify_password(&input.password, &account.password_md5) {
        return Err("ชื่อผู้ใช้หรือรหัสผ่านไม่ถูกต้อง".to_string());
    }

    let display_name = if account.display_name.trim().is_empty() {
        account.login_name.clone()
    } else {
        account.display_name
    };
    let user = SessionUser {
        officer_id: account.officer_id,
        login_name: account.login_name,
        display_name,
        doctor_code: account.doctor_code,
        role: "STAFF".to_string(),
    };

    {
        let mut pool_guard = state.hosxp_pool.lock().map_err(|e| e.to_string())?;
        *pool_guard = Some(pool);
    }
    state.set_session(Some(user.clone()))?;

    Ok(user)
}

/// ออกจากระบบและตัดการเชื่อมต่อ HOSxP (ค่าที่บันทึกไว้ยังคงอยู่)
#[tauri::command]
pub fn logout(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.set_session(None)?;
    let mut pool_guard = state.hosxp_pool.lock().map_err(|e| e.to_string())?;
    *pool_guard = None;
    Ok(())
}

/// คืนค่าผู้ใช้ในเซสชันปัจจุบัน (null เมื่อยังไม่ได้เข้าสู่ระบบ)
#[tauri::command]
pub fn current_session(state: State<'_, Arc<AppState>>) -> Result<Option<SessionUser>, String> {
    state
        .session
        .lock()
        .map(|guard| guard.clone())
        .map_err(|_| "ระบบเซสชันขัดข้อง".to_string())
}
