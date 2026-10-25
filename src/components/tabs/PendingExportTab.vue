<template>
    <div class="tab-content">
        <div class="toolbar-card">
            <div class="filter-bar">
                <div class="command-intro">
                    <span class="command-icon command-icon--pending">
                        <Upload :size="17" />
                    </span>
                    <span class="command-copy">
                        <span class="command-title">ส่งออกข้อมูล</span>
                        <span class="command-sub"
                            >ตรวจสอบและส่งออกเป็น CSV</span
                        >
                    </span>
                </div>
                <span class="command-divider" />

                <label class="filter-field">
                    <span class="filter-field__label">วันที่</span>
                    <CalendarPicker v-model="selectedDate" />
                </label>

                <label class="filter-field filter-field--provider">
                    <span class="filter-field__label">ผู้ให้บริการ</span>
                    <select v-model="selectedProvider">
                        <option value="">ทั้งหมด</option>
                        <option
                            v-for="p in providers"
                            :key="p.health_med_provider_id"
                            :value="p.full_name"
                        >
                            {{ p.short_name || p.full_name }}
                        </option>
                    </select>
                </label>

                <button
                    class="btn btn-secondary"
                    :disabled="loading"
                    @click="search"
                >
                    <span
                        v-if="loading"
                        class="spinner"
                        style="width: 14px; height: 14px; border-width: 2px"
                    />
                    <Search :size="14" />
                    ค้นหา
                </button>

                <span class="toolbar-spacer" />

                <button
                    class="btn btn-export"
                    :disabled="filteredRows.length === 0 || loading"
                    @click="doExport"
                >
                    <Upload :size="14" />
                    ส่งออก CSV
                </button>
            </div>
        </div>

        <div v-if="error" class="alert alert-error" style="flex-shrink: 0">
            <AlertTriangle :size="14" /> {{ error }}
        </div>

        <div class="table-wrapper flex-1 overflow-auto">
            <table class="data-table" style="min-width: 1100px; table-layout: fixed">
                <thead>
                    <tr>
                        <th style="width: 40px">#</th>
                        <th style="width: 90px">HN</th>
                        <th style="width: 120px">CID</th>
                        <th style="width: 140px">ชื่อ-นามสกุล</th>
                        <th style="width: 70px">สิทธิ</th>
                        <th style="width: 130px">อาการสำคัญ</th>
                        <th style="width: 140px">การรักษา</th>
                        <th style="width: 120px">ผู้ให้บริการ</th>
                        <th style="width: 90px">รายได้ (฿)</th>
                        <th style="width: 110px">ค่าตอบแทน (฿)</th>
                        <th style="width: 60px">ลบ</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="(row, idx) in filteredRows" :key="row.id">
                        <td style="text-align: center" class="text-sm">
                            {{ idx + 1 }}
                        </td>
                                                <td class="text-sm" :title="`HN: ${row.hn} • VN: ${row.vn}`">{{ row.hn }}</td>
                        <td class="text-sm" :title="row.cid">{{ row.cid }}</td>
                        <td :title="`${row.first_name} ${row.last_name}`">
                            {{ row.first_name }} {{ row.last_name }}
                        </td>
                        <td :title="rightsTooltip(row.rights)">
                            {{ shortRightsDisplay(row.rights) }}
                        </td>
                        <td :title="row.symptoms">{{ row.symptoms }}</td>
                        <td :title="row.procedure">
                            {{ shortProcedure(row.procedure) }}
                        </td>
                        <td :title="row.therapist">
                            {{ shortTherapist(row.therapist) }}
                        </td>
                        <td style="text-align: right">
                            {{ row.total_revenue.toFixed(2) }}
                        </td>
                        <td
                            style="
                                text-align: right;
                                font-weight: 600;
                                color: var(--primary);
                            "
                        >
                            {{ row.payout_amount.toFixed(2) }}
                        </td>
                        <td class="actions-cell" style="text-align: center">
                            <button
                                class="btn btn-danger btn-sm"
                                @click="deleteRow(row.id)"
                                title="ลบรายการนี้"
                            >
                                <Trash2 :size="13" />
                            </button>
                        </td>
                    </tr>
                    <tr v-if="loading">
                        <td colspan="11">
                            <div class="empty-state">
                                <span class="spinner" />
                                <span class="empty-state__title">
                                    กำลังโหลดข้อมูล...
                                </span>
                            </div>
                        </td>
                    </tr>
                    <tr v-else-if="filteredRows.length === 0">
                        <td colspan="11">
                            <div class="empty-state">
                                <span class="empty-state__icon">
                                    <Upload :size="22" />
                                </span>
                                <span class="empty-state__title">
                                    ยังไม่มีข้อมูลรอส่งออก
                                </span>
                                <span class="empty-state__text">
                                    เมื่อบันทึกค่าตอบแทนจากหน้าข้อมูลผู้ป่วย
                                    รายการจะมาแสดงที่นี่
                                </span>
                            </div>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted } from "vue";
import { save } from "@tauri-apps/plugin-dialog";
import * as cmd from "@/composables/useCommands";
import { useAppStore } from "@/stores/app";
import { useToast } from "@/composables/useToast";

import CalendarPicker from "@/components/controls/CalendarPicker.vue";
import { Search, Upload, AlertTriangle, Trash2 } from "lucide-vue-next";
import type {
    PendingRow,
    ProviderConfig,
    ProcedureConfig,
    DrugConfig,
    PttypeConfig,
} from "@/types";
const store = useAppStore();
const emit = defineEmits<{ "record-deleted": [] }>();
const { show: showToast } = useToast();

const selectedDate = ref(todayStr());
const selectedProvider = ref("");
const allRows = ref<PendingRow[]>([]);
const providers = ref<ProviderConfig[]>([]);
const procedures = ref<ProcedureConfig[]>([]);
const drugs = ref<DrugConfig[]>([]);
const pttypes = ref<PttypeConfig[]>([]);
const loading = ref(false);
const error = ref("");

function todayStr() {
    return new Date().toISOString().slice(0, 10);
}

const filteredRows = computed(() => {
    if (!selectedProvider.value) return allRows.value;
    return allRows.value.filter((r) =>
        r.therapist.includes(selectedProvider.value),
    );
});

onMounted(async () => {
    try {
        const results = await Promise.allSettled([
            cmd.getAllProviders(),
            cmd.getAllProcedures(),
            cmd.getAllDrugs(),
            cmd.getAllPttypes(),
        ]);
        if (results[0].status === "fulfilled")
            providers.value = results[0].value as ProviderConfig[];
        if (results[1].status === "fulfilled")
            procedures.value = results[1].value as ProcedureConfig[];
        if (results[2].status === "fulfilled")
            drugs.value = results[2].value as DrugConfig[];
        if (results[3].status === "fulfilled")
            pttypes.value = results[3].value as PttypeConfig[];
    } catch (e) {
        console.error("load lookups:", e);
    }

    await search();
});

watch(
    () => store.pendingRefreshKey,
    () => search(),
);

function shortTherapist(names: string): string {
    return (names || "")
        .split(", ")
        .map((name) => {
            const found = providers.value.find(
                (p) =>
                    p.full_name === name ||
                    String(p.health_med_provider_id) === name,
            );
            return found?.short_name || name;
        })
        .filter(Boolean)
        .join(", ");
}

function shortProcedure(procedure: string): string {
    if (!procedure) return "";
    return procedure
        .split(", ")
        .map((name) => {
            const proc = procedures.value.find(
                (p) => p.name === name || p.icode === name,
            );
            if (proc?.short_name) return proc.short_name;
            const drug = drugs.value.find(
                (d) => d.name === name || d.icode === name,
            );
            if (drug?.short_name) return drug.short_name;
            return name;
        })
        .filter(Boolean)
        .join(", ");
}

function shortRightsDisplay(rights: string): string {
    if (!rights) return "";
    const found = pttypes.value.find(
        (p) =>
            p.short_name === rights ||
            p.name === rights ||
            p.hipdata_code === rights ||
            p.pttype === rights,
    );
    return found?.short_name || rights;
}

function rightsTooltip(rights: string): string {
    const found = pttypes.value.find(
        (p) =>
            p.short_name === rights ||
            p.name === rights ||
            p.hipdata_code === rights ||
            p.pttype === rights,
    );
    return found?.name || rights;
}

function csvEscape(s: string): string {
    if (s == null) return "";
    const v = String(s);
    if (v.includes(",") || v.includes('"') || v.includes("\n")) {
        return `"${v.replace(/"/g, '""')}"`;
    }
    return v;
}

async function search() {
    if (loading.value) return;
    error.value = "";
    loading.value = true;
    try {
        allRows.value = await cmd.getPendingExport(
            selectedDate.value,
            selectedDate.value,
        );
    } catch (e: any) {
        error.value = String(e);
    } finally {
        loading.value = false;
    }
}

async function deleteRow(id: number) {
    if (
        !confirm(
            "ต้องการลบรายการนี้ออกจากข้อมูลรอการส่งออกใช่หรือไม่?\n(การลบจะปลดล็อกรายการในหน้าแสดงข้อมูล)",
        )
    )
        return;
    try {
        await cmd.deletePendingById(id);
        allRows.value = allRows.value.filter((r) => r.id !== id);
        emit("record-deleted");
        store.triggerPendingRefresh();
        showToast("ลบรายการสำเร็จ", "success");
    } catch (e: any) {
        error.value = String(e);
    }
}

async function doExport() {
    error.value = "";
    try {
        const defaultName = `PayPerCase_${selectedDate.value}.csv`;
        const filePath = await save({
            defaultPath: defaultName,
            filters: [{ name: "CSV", extensions: ["csv"] }],
        });
        if (!filePath) return;

        const headers = [
            "visit_date",
            "hn",
            "cid",
            "first_name",
            "last_name",
            "gender",
            "age",
            "rights",
            "symptoms",
            "procedure",
            "therapist",
            "total_revenue",
            "payout_amount",
        ];

        const dataRows = filteredRows.value.map((r) => [
            r.visit_date,
            r.hn,
            r.cid,
            r.first_name,
            r.last_name,
            r.gender,
            r.age?.toString() ?? "",
            shortRightsDisplay(r.rights),
            r.symptoms,
            shortProcedure(r.procedure),
            shortTherapist(r.therapist),
            r.total_revenue.toFixed(2),
            r.payout_amount.toFixed(2),
        ]);

        const csvLines = [
            headers.join(","),
            ...dataRows.map((row) => row.map(csvEscape).join(",")),
        ];
        const csvContent = "\uFEFF" + csvLines.join("\n");

        const { writeTextFile } = await import("@tauri-apps/plugin-fs");
        await writeTextFile(filePath, csvContent);
        showToast(
            `ส่งออกสำเร็จ ${filteredRows.value.length} รายการ → ${filePath}`,
            "success",
            5000,
        );
    } catch (e: any) {
        error.value = String(e);
    }
}
</script>

<style scoped>
.table-wrapper {
    min-height: 120px;
}


</style>
