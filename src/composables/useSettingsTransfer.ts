// composables/useSettingsTransfer.ts — Shared file-dialog helpers for
// importing / exporting system settings as JSON.

import { open, save } from '@tauri-apps/plugin-dialog'
import type { SettingsImportMode } from '@/types'

export function todayStr() {
  return new Date().toISOString().slice(0, 10)
}

export function settingsFileName() {
  return `PayPerCase_Settings_${todayStr()}.json`
}

export async function chooseSettingsExportPath(): Promise<string | null> {
  return await save({
    defaultPath: settingsFileName(),
    filters: [{ name: 'JSON', extensions: ['json'] }],
  })
}

export async function chooseSettingsImportPath(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{ name: 'JSON', extensions: ['json'] }],
  })
  return Array.isArray(selected) ? (selected[0] ?? null) : selected
}

export interface SettingsCounts {
  pttypes: number
  procedures: number
  drugs: number
  providers: number
  payout_options: number
}

export function settingsSummaryLine(s: SettingsCounts) {
  return [
    `สิทธิ ${s.pttypes}`,
    `หัตถการ ${s.procedures}`,
    `ยา ${s.drugs}`,
    `พนักงาน ${s.providers}`,
    `ค่าตอบแทน ${s.payout_options}`,
  ].join(' · ')
}

export function importModeLabel(mode: SettingsImportMode) {
  return mode === 'replace' ? 'แทนที่ข้อมูลเดิมทั้งหมด' : 'รวมกับข้อมูลเดิม'
}
