// commands/transfer.rs — Import / Export system settings as a JSON file
//
// ใช้สำหรับย้ายเครื่อง: ส่งออกการตั้งค่าจากเครื่องเดิม แล้วนำเข้าเครื่องใหม่
// ไม่รวมข้อมูลผู้ป่วยหรือข้อมูลรอส่งออก

use std::sync::Arc;
use tauri::State;

use crate::db::local;
use crate::models::*;
use crate::state::AppState;

const SETTINGS_BUNDLE_VERSION: u32 = 1;
const MAX_BUNDLE_BYTES: u64 = 20 * 1024 * 1024;

/// ส่งออกการตั้งค่าระบบทั้งหมดเป็นไฟล์ JSON
#[tauri::command]
pub fn export_settings_json(
    file_path: String,
    include_password: bool,
    state: State<'_, Arc<AppState>>,
) -> Result<ExportSummary, String> {
    state.require_session()?;

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let bundle = local::build_settings_bundle(&db, include_password).map_err(|e| e.to_string())?;

    let json =
        serde_json::to_string_pretty(&bundle).map_err(|e| format!("ไม่สามารถสร้าง JSON: {}", e))?;

    std::fs::write(&file_path, json.as_bytes())
        .map_err(|e| format!("ไม่สามารถเขียนไฟล์: {}", e))?;

    Ok(ExportSummary {
        path: file_path,
        pttypes: bundle.pttypes.len(),
        procedures: bundle.procedures.len(),
        drugs: bundle.drugs.len(),
        providers: bundle.providers.len(),
        payout_options: bundle.payout_options.len(),
        connection_included: bundle.hosxp_connection.is_some(),
        password_included: bundle
            .hosxp_connection
            .as_ref()
            .and_then(|connection| connection.password.as_ref())
            .is_some(),
    })
}

/// นำเข้าการตั้งค่าระบบจากไฟล์ JSON
/// `mode` = "replace" (แทนที่ทั้งหมด) หรือ "merge" (รวมกับข้อมูลเดิม)
#[tauri::command]
pub fn import_settings_json(
    file_path: String,
    mode: String,
    state: State<'_, Arc<AppState>>,
) -> Result<ImportSummary, String> {
    // ผู้นำเข้าต้องล็อกอินก่อน — ยกเว้นเครื่องใหม่ที่ยังไม่มีการเชื่อมต่อ HOSxP
    // (เพื่อให้ติดตั้งเครื่องใหม่ได้ด้วยไฟล์ JSON โดยไม่ต้องกรอก connection ก่อน)
    let has_session = state.require_session().is_ok();

    let replace = match mode.as_str() {
        "replace" => true,
        "merge" => false,
        other => return Err(format!("โหมดนำเข้าไม่ถูกต้อง: {}", other)),
    };

    let metadata = std::fs::metadata(&file_path)
        .map_err(|e| format!("ไม่สามารถเปิดไฟล์: {}", e))?;
    if metadata.len() > MAX_BUNDLE_BYTES {
        return Err("ไฟล์มีขนาดใหญ่เกินไป (สูงสุด 20 MB)".to_string());
    }

    let content =
        std::fs::read_to_string(&file_path).map_err(|e| format!("ไม่สามารถอ่านไฟล์: {}", e))?;
    let content = content.trim_start_matches('\u{feff}');

    let bundle: SettingsBundle = serde_json::from_str(content)
        .map_err(|e| format!("ไฟล์ JSON ไม่ถูกต้อง: {}", e))?;

    validate_settings_bundle(&bundle)?;

    let mut db = state.db.lock().map_err(|e| e.to_string())?;

    if !has_session && local::has_saved_hosxp_settings(&db).map_err(|e| e.to_string())? {
        return Err("กรุณาเข้าสู่ระบบก่อนนำเข้าการตั้งค่า".to_string());
    }

    local::import_settings_bundle(&mut db, &bundle, replace)
}

fn validate_settings_bundle(bundle: &SettingsBundle) -> Result<(), String> {
    if let Some(app) = &bundle.app {
        if app != "PayPerCase" {
            return Err("ไฟล์นี้ไม่ใช่ไฟล์การตั้งค่าของ PayPerCase".to_string());
        }
    }

    if let Some(version) = bundle.version {
        if version != SETTINGS_BUNDLE_VERSION {
            return Err(format!(
                "ไฟล์การตั้งค่ารุ่นที่ {} ไม่รองรับ (รองรับรุ่น {})",
                version, SETTINGS_BUNDLE_VERSION
            ));
        }
    }

    let has_settings = !bundle.pttypes.is_empty()
        || !bundle.procedures.is_empty()
        || !bundle.drugs.is_empty()
        || !bundle.providers.is_empty()
        || !bundle.payout_options.is_empty()
        || bundle.hosxp_connection.is_some();

    if !has_settings {
        return Err("ไม่พบข้อมูลการตั้งค่าในไฟล์ JSON".to_string());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_bundle() -> SettingsBundle {
        SettingsBundle::default()
    }

    #[test]
    fn test_validate_accepts_exported_bundle() {
        let bundle = SettingsBundle {
            app: Some("PayPerCase".to_string()),
            version: Some(1),
            pttypes: Vec::new(),
            payout_options: vec![PayoutExport {
                amount: 125.0,
                label: "ค่าตอบแทน".to_string(),
            }],
            ..empty_bundle()
        };
        assert!(validate_settings_bundle(&bundle).is_ok());
    }

    #[test]
    fn test_validate_accepts_legacy_default_config() {
        // ไฟล์ default_config.json เดิมไม่มี app/version
        let bundle = SettingsBundle {
            providers: vec![ProviderExport {
                health_med_provider_id: 1,
                full_name: "ทดสอบ".to_string(),
                short_name: "ทด".to_string(),
            }],
            ..empty_bundle()
        };
        assert!(validate_settings_bundle(&bundle).is_ok());
    }

    #[test]
    fn test_validate_rejects_other_app() {
        let bundle = SettingsBundle {
            app: Some("OtherApp".to_string()),
            payout_options: vec![PayoutExport {
                amount: 1.0,
                label: "x".to_string(),
            }],
            ..empty_bundle()
        };
        assert!(validate_settings_bundle(&bundle).is_err());
    }

    #[test]
    fn test_validate_rejects_unknown_version() {
        let bundle = SettingsBundle {
            app: Some("PayPerCase".to_string()),
            version: Some(99),
            payout_options: vec![PayoutExport {
                amount: 1.0,
                label: "x".to_string(),
            }],
            ..empty_bundle()
        };
        assert!(validate_settings_bundle(&bundle).is_err());
    }

    #[test]
    fn test_validate_rejects_empty_bundle() {
        assert!(validate_settings_bundle(&empty_bundle()).is_err());
    }

    #[test]
    fn test_parse_embedded_default_config() {
        let raw = include_str!("../../default_config.json");
        let bundle: SettingsBundle = serde_json::from_str(raw).unwrap();

        assert!(!bundle.pttypes.is_empty());
        assert!(!bundle.payout_options.is_empty());
        assert!(validate_settings_bundle(&bundle).is_ok());
    }

    #[test]
    fn test_settings_bundle_json_roundtrip() {
        let bundle = SettingsBundle {
            app: Some("PayPerCase".to_string()),
            version: Some(1),
            exported_at: "2026-12-01T13:00:00+07:00".to_string(),
            app_version: "5.26.1201".to_string(),
            hosxp_connection: Some(HosxpConnectionExport {
                host: "192.168.1.50".to_string(),
                port: 3307,
                database_name: "hosxp".to_string(),
                username: "admin".to_string(),
                password: Some("secret".to_string()),
            }),
            pttypes: vec![PttypeExport {
                pttype: "03".to_string(),
                name: "บัตรทอง".to_string(),
                pcode: "AI".to_string(),
                hipdata_code: "UCS".to_string(),
                short_name: "บัตรทอง".to_string(),
            }],
            procedures: Vec::new(),
            drugs: Vec::new(),
            providers: Vec::new(),
            payout_options: vec![PayoutExport {
                amount: 125.0,
                label: "ค่าตอบแทน 125 บาท".to_string(),
            }],
        };

        let json = serde_json::to_string_pretty(&bundle).unwrap();
        let parsed: SettingsBundle = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.app.as_deref(), Some("PayPerCase"));
        assert_eq!(parsed.version, Some(1));
        assert_eq!(parsed.pttypes.len(), 1);
        assert_eq!(parsed.pttypes[0].name, "บัตรทอง");
        assert_eq!(parsed.payout_options[0].amount, 125.0);
        assert_eq!(
            parsed.hosxp_connection.as_ref().unwrap().password.as_deref(),
            Some("secret")
        );
        assert!(validate_settings_bundle(&parsed).is_ok());
    }

    #[test]
    fn test_export_import_roundtrip_via_json() {
        use crate::db::local;
        use rusqlite::Connection;

        let source = Connection::open_in_memory().unwrap();
        local::init_config_db(&source).unwrap();
        local::save_hosxp_settings(
            &source,
            &HosxpSettings {
                host: "10.0.0.9".to_string(),
                port: 3306,
                database_name: "hosxp".to_string(),
                username: "admin".to_string(),
                password: "secret".to_string(),
            },
        )
        .unwrap();

        let bundle = local::build_settings_bundle(&source, true).unwrap();
        let json = serde_json::to_string_pretty(&bundle).unwrap();
        let parsed: SettingsBundle = serde_json::from_str(&json).unwrap();
        validate_settings_bundle(&parsed).unwrap();

        let mut target = Connection::open_in_memory().unwrap();
        local::init_config_db(&target).unwrap();
        let summary = local::import_settings_bundle(&mut target, &parsed, true).unwrap();

        assert_eq!(summary.pttypes, bundle.pttypes.len());
        assert_eq!(summary.payout_options, bundle.payout_options.len());
        assert!(summary.connection_imported);

        let settings = local::get_hosxp_settings(&target).unwrap();
        assert_eq!(settings.host, "10.0.0.9");
        assert_eq!(settings.password, "secret");
    }

    #[test]
    fn test_settings_bundle_omits_password_when_none() {
        let bundle = SettingsBundle {
            hosxp_connection: Some(HosxpConnectionExport {
                host: "localhost".to_string(),
                port: 3306,
                database_name: "hosxp".to_string(),
                username: "admin".to_string(),
                password: None,
            }),
            ..empty_bundle()
        };

        let json = serde_json::to_string(&bundle).unwrap();
        assert!(!json.contains("\"password\""));
    }
}
