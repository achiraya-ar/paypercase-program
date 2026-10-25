<template>
    <div class="tab-content tab-content--scroll">
        <div class="toolbar-card">
            <div class="filter-bar">
                <div class="command-intro">
                    <span class="command-icon command-icon--danger">
                        <Trash2 :size="17" />
                    </span>
                    <span class="command-copy">
                        <span class="command-title">ลบข้อมูล</span>
                        <span class="command-sub"
                            >เลือกช่วงวันที่และตรวจสอบก่อนลบ</span
                        >
                    </span>
                </div>
                <span class="command-divider" />

                <label class="filter-field">
                    <span class="filter-field__label">วันที่เริ่มต้น</span>
                    <CalendarPicker v-model="dateFrom" />
                </label>
                <label class="filter-field">
                    <span class="filter-field__label">วันที่สิ้นสุด</span>
                    <CalendarPicker v-model="dateTo" />
                </label>

                <span class="toolbar-spacer" />

                <div class="toolbar-actions">
                    <button class="btn btn-secondary" @click="previewRange">
                        <Search :size="14" />
                        ดูรายการที่จะลบ
                    </button>
                    <button
                        class="btn btn-danger"
                        :disabled="previewRows.length === 0"
                        @click="deleteRange"
                    >
                        <Trash2 :size="14" />
                        ลบข้อมูล
                        <span v-if="previewRows.length > 0">
                            ({{ previewRows.length }})
                        </span>
                    </button>
                </div>
            </div>

            <div
                v-if="rangeInfo"
                class="alert"
                :class="
                    rangeInfo.type === 'info'
                        ? 'alert-info'
                        : 'alert-warning'
                "
                style="margin: 12px 0 0"
            >
                {{ rangeInfo.text }}
            </div>

            <div
                v-if="previewRows.length > 0"
                class="table-wrapper"
                style="max-height: 220px; margin-top: 12px"
            >
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>#</th>
                            <th>วันที่</th>
                            <th>VN</th>
                            <th>HN</th>
                            <th>ชื่อ-นามสกุล</th>
                            <th>ผู้ให้บริการ</th>
                            <th>ค่าตอบแทน (฿)</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="(r, i) in previewRows" :key="r.id">
                            <td>{{ i + 1 }}</td>
                            <td>{{ r.visit_date }}</td>
                            <td>{{ r.vn }}</td>
                            <td>{{ r.hn }}</td>
                            <td>{{ r.first_name }} {{ r.last_name }}</td>
                            <td>{{ r.therapist }}</td>
                            <td style="text-align: right">
                                {{ r.payout_amount.toFixed(2) }}
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </div>

        <div v-if="error" class="alert alert-error">
            <AlertTriangle :size="14" /> {{ error }}
        </div>

        <div
            class="toolbar-card"
            style="flex: 1; min-height: 260px; display: flex; flex-direction: column"
        >
            <div class="section-heading">
                สถิติรายเดือน
                <span class="toolbar-spacer" />
                <button class="btn btn-secondary btn-sm" @click="loadStats">
                    <RefreshCw :size="13" /> รีเฟรช
                </button>
            </div>
            <div class="table-wrapper flex-1 overflow-auto" style="margin-top: 10px">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th class="sortable" @click="sortStats('month')">
                                เดือน {{ sortIcon("month") }}
                            </th>
                            <th class="sortable" @click="sortStats('count')">
                                จำนวน (ราย) {{ sortIcon("count") }}
                            </th>
                            <th
                                class="sortable"
                                @click="sortStats('total_revenue')"
                            >
                                รายได้รวม (฿) {{ sortIcon("total_revenue") }}
                            </th>
                            <th
                                class="sortable"
                                @click="sortStats('total_payout')"
                            >
                                ค่าตอบแทนรวม (฿) {{ sortIcon("total_payout") }}
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="s in sortedStats" :key="s.month">
                            <td>{{ s.month }}</td>
                            <td style="text-align: right">{{ s.count }}</td>
                            <td style="text-align: right">
                                {{ s.total_revenue.toFixed(2) }}
                            </td>
                            <td
                                style="
                                    text-align: right;
                                    font-weight: 600;
                                    color: var(--primary);
                                "
                            >
                                {{ s.total_payout.toFixed(2) }}
                            </td>
                        </tr>
                        <tr v-if="stats.length === 0">
                            <td colspan="4">
                                <div class="empty-state">
                                    <span class="empty-state__title">
                                        ยังไม่มีข้อมูลสถิติ
                                    </span>
                                    <span class="empty-state__text">
                                        เมื่อมีการบันทึกค่าตอบแทน
                                        สถิติรายเดือนจะแสดงที่นี่
                                    </span>
                                </div>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import * as cmd from "@/composables/useCommands";
import type { PendingRow, MonthlyStats } from "@/types";
import { useToast } from "@/composables/useToast";
import CalendarPicker from "@/components/controls/CalendarPicker.vue";
import { Search, Trash2, AlertTriangle, RefreshCw } from "lucide-vue-next";

const { show: showToast } = useToast();
const emit = defineEmits<{ "data-deleted": [] }>();

const dateFrom = ref(todayStr());
const dateTo = ref(todayStr());
const previewRows = ref<PendingRow[]>([]);
const rangeInfo = ref<{ type: string; text: string } | null>(null);
const stats = ref<MonthlyStats[]>([]);
const error = ref("");
const sortCol = ref<keyof MonthlyStats>("month");
const sortAsc = ref(false);

function todayStr() {
    return new Date().toISOString().slice(0, 10);
}

const sortedStats = computed(() => {
    return [...stats.value].sort((a, b) => {
        const av = a[sortCol.value] as any;
        const bv = b[sortCol.value] as any;
        return sortAsc.value ? (av > bv ? 1 : -1) : av < bv ? 1 : -1;
    });
});

function sortStats(col: keyof MonthlyStats) {
    if (sortCol.value === col) sortAsc.value = !sortAsc.value;
    else {
        sortCol.value = col;
        sortAsc.value = false;
    }
}

function sortIcon(col: string) {
    if (sortCol.value !== col) return "";
    return sortAsc.value ? "▲" : "▼";
}

onMounted(loadStats);

async function loadStats() {
    try {
        stats.value = await cmd.getMonthlyStats();
    } catch (e: any) {
        error.value = String(e);
    }
}

async function previewRange() {
    error.value = "";
    rangeInfo.value = null;
    try {
        previewRows.value = await cmd.previewDeleteRange(
            dateFrom.value,
            dateTo.value,
        );
        rangeInfo.value =
            previewRows.value.length > 0
                ? {
                      type: "warning",
                      text: `พบ ${previewRows.value.length} รายการที่จะถูกลบในช่วงวันที่นี้`,
                  }
                : { type: "info", text: "ไม่พบข้อมูลในช่วงวันที่ที่เลือก" };
    } catch (e: any) {
        error.value = String(e);
    }
}

async function deleteRange() {
    if (
        !confirm(
            `ต้องการลบข้อมูล ${previewRows.value.length} รายการในช่วงวันที่ ${dateFrom.value} ถึง ${dateTo.value} ใช่หรือไม่?\n\nการกระทำนี้ไม่สามารถย้อนกลับได้`,
        )
    )
        return;
    error.value = "";
    try {
        const n = await cmd.deletePendingRange(dateFrom.value, dateTo.value);
        showToast(`ลบ ${n} รายการสำเร็จ`, "success");
        previewRows.value = [];
        rangeInfo.value = null;
        await loadStats();
        emit("data-deleted");
    } catch (e: any) {
        error.value = String(e);
    }
}
</script>
