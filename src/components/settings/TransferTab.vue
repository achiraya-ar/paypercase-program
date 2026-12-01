<template>
    <div>
        <!-- Export -->
        <div class="group-box mb-12">
            <span class="group-box__title">ส่งออกการตั้งค่า</span>
            <p class="transfer-desc">
                ส่งออกสิทธิการรักษา หัตถการ ยาสมุนไพร พนักงาน ตัวเลือกค่าตอบแทน
                และการเชื่อมต่อ HOSxP เป็นไฟล์ JSON เพื่อนำไปใช้กับเครื่องใหม่
            </p>

            <label class="flex items-center gap-8 mb-8" style="cursor: pointer">
                <input
                    type="checkbox"
                    class="ppc-checkbox"
                    v-model="includePassword"
                />
                <span>รวมรหัสผ่านการเชื่อมต่อ HOSxP ในไฟล์</span>
            </label>

            <button class="btn btn-primary" :disabled="busy" @click="doExport">
                <Download :size="14" />
                ส่งออกเป็น JSON
            </button>

            <div
                v-if="exportMsg"
                class="alert mt-8"
                :class="exportOk ? 'alert-success' : 'alert-error'"
                style="white-space: pre-wrap"
            >
                {{ exportMsg }}
            </div>
        </div>

        <!-- Import -->
        <div class="group-box">
            <span class="group-box__title">นำเข้าการตั้งค่า</span>
            <p class="transfer-desc">
                เลือกไฟล์ JSON ที่ส่งออกจากเครื่องเดิม
                ข้อมูลผู้ป่วยและข้อมูลรอส่งออกจะไม่ถูกแตะต้อง
            </p>

            <div class="mb-8">
                <label class="transfer-option">
                    <input
                        type="radio"
                        class="ppc-checkbox"
                        v-model="mode"
                        value="replace"
                    />
                    <span>
                        <strong>แทนที่ข้อมูลเดิมทั้งหมด</strong>
                        <span class="transfer-option__hint">
                            เหมาะกับเครื่องใหม่ — การตั้งค่าเดิมในเครื่องนี้จะถูกลบ
                            แล้วใช้ค่าจากไฟล์แทน
                        </span>
                    </span>
                </label>
                <label class="transfer-option">
                    <input
                        type="radio"
                        class="ppc-checkbox"
                        v-model="mode"
                        value="merge"
                    />
                    <span>
                        <strong>รวมกับข้อมูลเดิม</strong>
                        <span class="transfer-option__hint">
                            เพิ่มรายการที่ยังไม่มี และอัปเดตชื่อของรายการที่มีอยู่
                            โดยไม่ลบข้อมูลเดิม
                        </span>
                    </span>
                </label>
            </div>

            <div v-if="mode === 'replace'" class="alert alert-warning mb-8">
                <AlertTriangle :size="14" />
                สิทธิการรักษา หัตถการ ยา พนักงาน และค่าตอบแทนที่มีอยู่ในเครื่องนี้
                จะถูกแทนที่ด้วยข้อมูลจากไฟล์ทั้งหมด
            </div>

            <p class="transfer-hint">
                หมายเหตุ: หากไฟล์ไม่ได้รวมรหัสผ่าน ระบบจะใช้รหัสผ่านเดิมเฉพาะเมื่อ
                host และ username ตรงกัน มิฉะนั้นต้องกรอกรหัสผ่านใหม่ที่เมนู
                “ตั้งค่าการเชื่อมต่อ”
            </p>

            <button class="btn btn-warning" :disabled="busy" @click="doImport">
                <Upload :size="14" />
                เลือกไฟล์ JSON และนำเข้า
            </button>

            <div
                v-if="importMsg"
                class="alert mt-8"
                :class="importOk ? 'alert-success' : 'alert-error'"
                style="white-space: pre-wrap"
            >
                {{ importMsg }}
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref } from "vue";
import { Download, Upload, AlertTriangle } from "lucide-vue-next";
import * as cmd from "@/composables/useCommands";
import { useToast } from "@/composables/useToast";
import { useAppStore } from "@/stores/app";
import {
    chooseSettingsExportPath,
    chooseSettingsImportPath,
    importModeLabel,
    settingsSummaryLine,
} from "@/composables/useSettingsTransfer";
import type { ImportSummary, SettingsImportMode } from "@/types";

const { show: showToast } = useToast();
const store = useAppStore();

const includePassword = ref(true);
const mode = ref<SettingsImportMode>("replace");
const busy = ref(false);

const exportMsg = ref("");
const exportOk = ref(true);
const importMsg = ref("");
const importOk = ref(true);

async function doExport() {
    if (busy.value) return;
    busy.value = true;
    exportMsg.value = "";

    try {
        const filePath = await chooseSettingsExportPath();
        if (!filePath) return;

        const result = await cmd.exportSettingsJson(
            filePath,
            includePassword.value,
        );

        exportOk.value = true;
        exportMsg.value = [
            `ส่งออกสำเร็จ ${settingsSummaryLine(result)}`,
            result.password_included
                ? "รวมรหัสผ่านการเชื่อมต่อ HOSxP ไว้ในไฟล์แล้ว"
                : result.connection_included
                  ? "ไม่ได้รวมรหัสผ่านการเชื่อมต่อ HOSxP"
                  : "ไม่มีข้อมูลการเชื่อมต่อ HOSxP ให้ส่งออก",
            `ไฟล์: ${result.path}`,
        ].join("\n");
        showToast("ส่งออกการตั้งค่าสำเร็จ", "success");
    } catch (e: any) {
        exportOk.value = false;
        exportMsg.value = String(e);
        showToast("ส่งออกการตั้งค่าไม่สำเร็จ", "error", 5000);
    } finally {
        busy.value = false;
    }
}

async function doImport() {
    if (busy.value) return;
    importMsg.value = "";

    try {
        const filePath = await chooseSettingsImportPath();
        if (!filePath) return;

        const confirmed = confirm(
            [
                "ยืนยันการนำเข้าการตั้งค่าหรือไม่?",
                "",
                `ไฟล์: ${filePath}`,
                `โหมด: ${importModeLabel(mode.value)}`,
                mode.value === "replace"
                    ? "การตั้งค่าเดิมในเครื่องนี้จะถูกลบและแทนที่ด้วยข้อมูลจากไฟล์"
                    : "รายการที่มีอยู่จะถูกอัปเดต และรายการใหม่จะถูกเพิ่ม",
                "ข้อมูลผู้ป่วยและข้อมูลรอส่งออกจะไม่ถูกแตะต้อง",
            ].join("\n"),
        );
        if (!confirmed) return;

        busy.value = true;
        const result: ImportSummary = await cmd.importSettingsJson(
            filePath,
            mode.value,
        );

        let message = `นำเข้าสำเร็จ ${settingsSummaryLine(result)}`;

        if (result.connection_imported) {
            try {
                await cmd.disconnectHosxp();
                const connection = await cmd.autoConnect();
                if (connection.ok) {
                    store.setConnected("", connection.message);
                    message += "\nเชื่อมต่อ HOSxP ด้วยค่าที่นำเข้าใหม่สำเร็จ";
                } else {
                    store.setDisconnected(connection.message);
                    message += `\nนำเข้าการเชื่อมต่อแล้ว แต่เชื่อมต่อไม่สำเร็จ: ${connection.message}`;
                }
            } catch (e: any) {
                store.setDisconnected(String(e));
                message += `\nนำเข้าการเชื่อมต่อแล้ว แต่เชื่อมต่อใหม่ไม่สำเร็จ: ${e}`;
            }
        } else {
            message += "\nไฟล์นี้ไม่มีการตั้งค่าการเชื่อมต่อ HOSxP";
        }

        message +=
            "\nหากต้องการดูข้อมูลที่นำเข้า ให้สลับแท็บหรือเปิดหน้าต่างตั้งค่าใหม่";
        importOk.value = true;
        importMsg.value = message;
        showToast("นำเข้าการตั้งค่าสำเร็จ", "success");
    } catch (e: any) {
        importOk.value = false;
        importMsg.value = String(e);
        showToast("นำเข้าการตั้งค่าไม่สำเร็จ", "error", 5000);
    } finally {
        busy.value = false;
    }
}
</script>

<style scoped>
.transfer-desc {
    margin: 16px 0 12px;
    font-size: 12px;
    line-height: 1.7;
    color: var(--text-muted);
}

.transfer-hint {
    margin: 10px 0 14px;
    font-size: 11px;
    line-height: 1.7;
    color: var(--text-gray);
}

.transfer-option {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 10px;
    margin-bottom: 6px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg-surface-soft);
    cursor: pointer;
    font-size: 12px;
    line-height: 1.5;
}

.transfer-option:hover {
    background: var(--primary-soft-2);
}

.transfer-option .ppc-checkbox {
    margin-top: 2px;
    flex-shrink: 0;
}

.transfer-option__hint {
    display: block;
    font-size: 11px;
    color: var(--text-gray);
}
</style>
