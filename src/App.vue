<script setup lang="ts">
import { ref, onMounted, watch } from "vue";
import { useAppStore } from "@/stores/app";
import { useAuth } from "@/composables/useAuth";
import AppMenuBar from "@/components/layout/AppMenuBar.vue";
import DataViewTab from "@/components/tabs/DataViewTab.vue";
import PendingExportTab from "@/components/tabs/PendingExportTab.vue";
import DeleteDataTab from "@/components/tabs/DeleteDataTab.vue";
import ConnectionDialog from "@/components/dialog/ConnectionDialog.vue";
import SettingsDialog from "@/components/dialog/SettingsDialog.vue";
import LoginView from "@/components/LoginView.vue";
import AppToast from "@/components/layout/AppToast.vue";
import * as cmd from "@/composables/useCommands";
import {
    ClipboardList,
    Upload,
    Trash2,
    Shield,
    ShieldCheck,
    X,
} from "lucide-vue-next";

const store = useAppStore();
const { session, authChecked, bootstrap, logout } = useAuth();

const showConnection = ref(false);
const showSettings = ref(false);
const showSafetyInfo = ref(false);
const connectionConfigured = ref(false);

async function refreshConnectionConfigured() {
    try {
        connectionConfigured.value = await cmd.connectionConfigured();
    } catch {
        connectionConfigured.value = false;
    }
}

async function syncConnectionState() {
    try {
        const connected = await cmd.isHosxpConnected();
        if (connected) {
            store.setConnected("", "เชื่อมต่อ HOSxP สำเร็จ");
            return;
        }

        const result = await cmd.autoConnect();
        if (result.ok) {
            store.setConnected("", result.message);
        } else {
            store.setDisconnected(result.message);
        }
    } catch (e) {
        store.setDisconnected(String(e));
    }
}

onMounted(async () => {
    await refreshConnectionConfigured();
    await bootstrap();
    if (session.value) {
        await syncConnectionState();
    }
});

watch(session, async (value, previous) => {
    if (value && !previous) {
        await syncConnectionState();
    }
});

async function handleLogout() {
    await logout();
    store.setDisconnected();
    showConnection.value = false;
    showSettings.value = false;
    showSafetyInfo.value = false;
    await refreshConnectionConfigured();
}

function handleConnectionClose() {
    showConnection.value = false;
    void refreshConnectionConfigured();
    if (session.value) void syncConnectionState();
}

async function handleMenuEvent(event: string) {
    if (event === "open-connection") showConnection.value = true;
    else if (event === "open-settings") showSettings.value = true;
    else if (event === "show-safety") showSafetyInfo.value = true;
    else if (event === "reconnect") {
        try {
            const result = await cmd.autoConnect();
            if (result.ok) {
                store.setConnected("", result.message);
            } else {
                showConnection.value = true;
            }
        } catch {
            showConnection.value = true;
        }
    } else if (event === "disconnect") {
        try {
            await cmd.disconnectHosxp();
            store.setDisconnected();
        } catch {}
    } else if (event === "exit") {
        const { exit } = await import("@tauri-apps/plugin-process");
        await exit(0);
    }
}
</script>

<template>
    <div v-if="!authChecked" class="boot-screen">
        <img src="/app-icon.svg" alt="" />
        <span class="boot-spinner" />
    </div>

    <LoginView
        v-else-if="!session"
        :configured="connectionConfigured"
        @open-settings="showConnection = true"
    />

    <div v-else class="app-layout">
        <!-- Menu bar -->
        <AppMenuBar
            :user-name="session.displayName"
            :user-login="session.loginName"
            @open-connection="handleMenuEvent('open-connection')"
            @open-settings="handleMenuEvent('open-settings')"
            @show-safety="handleMenuEvent('show-safety')"
            @reconnect="handleMenuEvent('reconnect')"
            @disconnect="handleMenuEvent('disconnect')"
            @exit="handleMenuEvent('exit')"
            @logout="handleLogout"
        />

        <!-- Command bar -->
        <div class="tab-bar">
            <div class="tab-group" role="tablist" aria-label="เมนูหลัก">
                <button
                    class="tab-btn"
                    :class="{ active: store.activeTab === 'data' }"
                    @click="store.activeTab = 'data'"
                >
                    <ClipboardList :size="14" />
                    ข้อมูลผู้ป่วย
                </button>
                <button
                    class="tab-btn"
                    :class="{ active: store.activeTab === 'pending' }"
                    @click="store.activeTab = 'pending'"
                >
                    <Upload :size="14" />
                    ข้อมูลรอส่งออก
                </button>
                <button
                    class="tab-btn"
                    :class="{ active: store.activeTab === 'delete' }"
                    @click="store.activeTab = 'delete'"
                >
                    <Trash2 :size="14" />
                    ลบข้อมูล
                </button>
            </div>
            <span class="flex-1" />
            <span class="tab-badge">
                <ShieldCheck :size="13" />
                HOSxP READ-ONLY
            </span>
        </div>

        <!-- Main panel — wrapper divs keep components alive so dates & filters are preserved -->
        <div class="main-panel">
            <div class="tab-pane" v-show="store.activeTab === 'data'">
                <DataViewTab />
            </div>
            <div class="tab-pane" v-show="store.activeTab === 'pending'">
                <PendingExportTab />
            </div>
            <div class="tab-pane" v-show="store.activeTab === 'delete'">
                <DeleteDataTab />
            </div>
        </div>

        <!-- Safety info modal -->
        <div
            v-if="showSafetyInfo"
            class="modal-overlay"
            @click.self="showSafetyInfo = false"
        >
            <div class="modal" style="max-width: 620px">
                <div class="modal__header">
                    <span class="modal__title">
                        <Shield :size="16" />
                        ความปลอดภัยของฐานข้อมูล HOSxP
                    </span>
                    <button
                        class="modal__close"
                        @click="showSafetyInfo = false"
                    >
                        <X :size="16" />
                    </button>
                </div>
                <div
                    class="modal__body"
                    style="font-size: 13px; line-height: 1.8"
                >
                    <p>
                        <strong
                            >โปรแกรม PayPerCase อ่านข้อมูลจาก HOSxP แบบ
                            READ-ONLY เท่านั้น</strong
                        >
                    </p>
                    <ul style="margin-top: 10px; padding-left: 20px">
                        <li>
                            ไม่มีการ INSERT, UPDATE หรือ DELETE ข้อมูลใดๆ ใน
                            HOSxP
                        </li>
                        <li>ใช้เพียง SELECT เพื่อดึงข้อมูลมาแสดงผลเท่านั้น</li>
                        <li>
                            ข้อมูลที่บันทึกทั้งหมดจะถูกเก็บในฐานข้อมูลของโปรแกรมนี้แยกต่างหาก
                            (paypercase.db)
                        </li>
                        <li>ไม่กระทบต่อการทำงานของ HOSxP แต่อย่างใด</li>
                    </ul>
                </div>
                <div class="modal__footer">
                    <button
                        class="btn btn-primary"
                        @click="showSafetyInfo = false"
                    >
                        รับทราบ
                    </button>
                </div>
            </div>
        </div>

        <!-- Toast notifications -->
        <AppToast />
    </div>

    <!-- Dialogs shared between the login screen and the main app -->
    <ConnectionDialog v-if="showConnection" @close="handleConnectionClose" />
    <SettingsDialog
        v-if="showSettings && session"
        @close="showSettings = false"
    />
</template>

<style>
/* ── Global Reset (supplement theme.css) ──────────────────────────────── */
*,
*::before,
*::after {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

html,
body,
#app {
    height: 100%;
    font-family: var(--font);
    font-size: 13px;
    color: var(--text-primary);
    background: var(--bg-main);
    overflow: hidden;
    -webkit-font-smoothing: antialiased;
    text-rendering: optimizeLegibility;
}

/* ── Boot Screen ───────────────────────────────────────────────────────── */
.boot-screen {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 22px;
    height: 100vh;
    width: 100vw;
    background:
        radial-gradient(620px 460px at 72% 16%, rgba(124, 58, 237, 0.1), transparent 62%),
        radial-gradient(520px 400px at 24% 88%, rgba(255, 171, 145, 0.16), transparent 66%),
        linear-gradient(160deg, #faf7ff 0%, #fdf8f3 100%);
}

.boot-screen img {
    width: 76px;
    height: 76px;
    border-radius: 20px;
    box-shadow: 0 18px 42px rgba(49, 16, 85, 0.18);
}

.boot-spinner {
    width: 22px;
    height: 22px;
    border: 2px solid rgba(76, 29, 149, 0.14);
    border-top-color: #4c1d95;
    border-radius: 50%;
    animation: boot-spin 0.8s linear infinite;
}

@keyframes boot-spin {
    to {
        transform: rotate(360deg);
    }
}

/* ── App Shell ─────────────────────────────────────────────────────────── */
.app-layout {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    background: var(--bg-main);
}

/* ── Command / tab bar ─────────────────────────────────────────────────── */
.tab-bar {
    display: flex;
    align-items: center;
    gap: 12px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border);
    padding: 10px 16px;
    flex-shrink: 0;
}

.tab-group {
    display: flex;
    align-items: center;
    gap: 3px;
    padding: 4px;
    background: var(--primary-soft-2);
    border: 1px solid var(--border);
    border-radius: 999px;
}

.tab-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 7px 16px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    font-family: var(--font);
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    border-radius: 999px;
    transition:
        background 0.15s,
        color 0.15s,
        box-shadow 0.15s;
}

.tab-btn:hover {
    color: var(--primary);
    background: rgba(255, 255, 255, 0.7);
}

.tab-btn.active {
    background: var(--bg-surface);
    color: var(--primary);
    font-weight: 600;
    box-shadow: 0 1px 3px rgba(49, 16, 85, 0.13);
}

.tab-badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 11px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--bg-surface-soft);
    color: var(--primary);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.07em;
    white-space: nowrap;
}

/* ── Main Panel ────────────────────────────────────────────────────────── */
.main-panel {
    flex: 1;
    overflow: hidden;
    padding: 14px 16px 16px;
    background:
        radial-gradient(800px 500px at 90% -10%, rgba(124, 58, 237, 0.07), transparent 60%),
        radial-gradient(600px 400px at 5% 110%, rgba(255, 171, 145, 0.09), transparent 62%),
        var(--bg-main);
}

/* Each tab-pane wrapper fills the entire panel height */
.tab-pane {
    height: 100%;
    overflow: hidden;
    background: var(--bg-surface);
    border: 1px solid var(--border);
    border-radius: 16px;
    box-shadow: var(--shadow);
}
</style>
