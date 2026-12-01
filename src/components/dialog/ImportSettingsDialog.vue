<template>
    <div class="modal-overlay" @click.self="$emit('close')">
        <div class="modal" style="width: 580px">
            <div class="modal__header">
                <span class="modal__title"
                    ><Upload :size="16" /> นำเข้าการตั้งค่าจากไฟล์ JSON</span
                >
                <button class="modal__close" @click="$emit('close')">
                    <X :size="16" />
                </button>
            </div>

            <div class="modal__body">
                <div class="alert alert-info" style="font-size: 11.5px; line-height: 1.6">
                    ใช้สำหรับเครื่องใหม่ที่ยังไม่ได้ตั้งค่าการเชื่อมต่อ HOSxP —
                    นำเข้าไฟล์ที่ส่งออกจากเครื่องเดิมเพื่อให้พร้อมใช้งานทันที
                    โดยไม่ต้องกรอกข้อมูลซ้ำ
                </div>

                <p class="import-desc">
                    การนำเข้าจะแทนที่การตั้งค่าในเครื่องนี้ (สิทธิการรักษา
                    หัตถการ ยาสมุนไพร พนักงาน ตัวเลือกค่าตอบแทน
                    และการเชื่อมต่อ HOSxP) แต่จะไม่แตะต้องข้อมูลผู้ป่วยหรือ
                    ข้อมูลรอส่งออก
                </p>

                <div v-if="busy" class="flex items-center gap-8 import-busy">
                    <span class="spinner" />
                    กำลังนำเข้าการตั้งค่า...
                </div>

                <div
                    v-if="msg"
                    class="alert"
                    :class="ok ? 'alert-success' : 'alert-error'"
                    style="white-space: pre-wrap; line-height: 1.6"
                >
                    {{ msg }}
                </div>
            </div>

            <div class="modal__footer">
                <button
                    class="btn btn-warning"
                    :disabled="busy"
                    @click="doImport"
                >
                    <Upload :size="14" />
                    เลือกไฟล์ JSON และนำเข้า
                </button>
                <button class="btn btn-secondary" @click="$emit('close')">
                    ปิด
                </button>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref } from "vue";
import { Upload, X } from "lucide-vue-next";
import * as cmd from "@/composables/useCommands";
import {
    chooseSettingsImportPath,
    settingsSummaryLine,
} from "@/composables/useSettingsTransfer";

const emit = defineEmits<{ close: []; imported: [] }>();

const busy = ref(false);
const msg = ref("");
const ok = ref(true);

async function doImport() {
    if (busy.value) return;

    try {
        const filePath = await chooseSettingsImportPath();
        if (!filePath) return;

        if (
            !confirm(
                [
                    "ยืนยันการนำเข้าการตั้งค่าหรือไม่?",
                    "",
                    `ไฟล์: ${filePath}`,
                    "การตั้งค่าเดิมในเครื่องนี้จะถูกแทนที่ด้วยข้อมูลจากไฟล์",
                    "ข้อมูลผู้ป่วยและข้อมูลรอส่งออกจะไม่ถูกแตะต้อง",
                ].join("\n"),
            )
        )
            return;

        busy.value = true;
        msg.value = "";

        const result = await cmd.importSettingsJson(filePath, "replace");

        let message = `นำเข้าสำเร็จ ${settingsSummaryLine(result)}`;
        if (result.connection_imported) {
            try {
                await cmd.disconnectHosxp();
                const connection = await cmd.autoConnect();
                message += connection.ok
                    ? "\nเชื่อมต่อ HOSxP สำเร็จ — พร้อมเข้าสู่ระบบ"
                    : `\nนำเข้าค่าการเชื่อมต่อแล้ว แต่เชื่อมต่อไม่สำเร็จ: ${connection.message}\nกรุณาตรวจสอบที่ปุ่ม “ตั้งค่าการเชื่อมต่อ”`;
            } catch (e: any) {
                message += `\nนำเข้าค่าการเชื่อมต่อแล้ว แต่เชื่อมต่อใหม่ไม่สำเร็จ: ${e}`;
            }
        } else {
            message +=
                "\nไฟล์นี้ไม่มีการตั้งค่าการเชื่อมต่อ HOSxP กรุณาตั้งค่าก่อนเข้าสู่ระบบ";
        }

        ok.value = true;
        msg.value = message;
        emit("imported");
    } catch (e: any) {
        ok.value = false;
        msg.value = String(e);
    } finally {
        busy.value = false;
    }
}
</script>

<style scoped>
.import-desc {
    margin: 12px 0;
    font-size: 12px;
    line-height: 1.7;
    color: var(--text-muted);
}

.import-busy {
    margin-top: 10px;
    font-size: 12px;
    color: var(--text-muted);
}
</style>
