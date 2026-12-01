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
import ImportSettingsDialog from "@/components/dialog/ImportSettingsDialog.vue";
import LoginView from "@/components/LoginView.vue";
import AppToast from "@/components/layout/AppToast.vue";
import * as cmd from "@/composables/useCommands";

const store = useAppStore();
const { session, authChecked, bootstrap, logout } = useAuth();

const showConnection = ref(false);
const showSettings = ref(false);
const showImport = ref(false);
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
    } else if (connectionConfigured.value) {
        // Warm the HOSxP pool while the user is typing their credentials.
        void cmd
            .autoConnect()
            .then((result) => {
                if (result.ok) {
                    store.setConnected("", result.message);
                }
            })
            .catch(() => {});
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
    await refreshConnectionConfigured();
}

function handleConnectionClose() {
    showConnection.value = false;
    void refreshConnectionConfigured();
    if (session.value) void syncConnectionState();
}

function handleImportClose() {
    showImport.value = false;
    void refreshConnectionConfigured();
}

function handleSettingsImported() {
    void refreshConnectionConfigured();
    if (session.value) void syncConnectionState();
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
        @open-import="showImport = true"
    />

    <div v-else class="app-layout">
        <!-- Menu bar -->
        <AppMenuBar
            :user-name="session.displayName"
            :user-login="session.loginName"
            @open-connection="showConnection = true"
            @open-settings="showSettings = true"
            @logout="handleLogout"
        />

        <div class="workspace">
            <!-- Wrapper divs keep components alive so dates & filters are preserved -->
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
        </div>

        <!-- Toast notifications -->
        <AppToast />
    </div>

    <!-- Dialogs shared between the login screen and the main app -->
    <ImportSettingsDialog
        v-if="showImport"
        @close="handleImportClose"
        @imported="handleSettingsImported"
    />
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

/* ── Workspace ─────────────────────────────────────────────────────────── */
.workspace {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    padding: 12px 14px 14px;
    overflow: hidden;
    background:
        radial-gradient(800px 500px at 92% -10%, rgba(124, 58, 237, 0.07), transparent 60%),
        radial-gradient(600px 400px at 4% 108%, rgba(255, 171, 145, 0.09), transparent 62%),
        var(--bg-main);
}

.main-panel {
    flex: 1;
    min-height: 0;
    overflow: hidden;
}

.tab-pane {
    height: 100%;
    overflow: hidden;
    background: var(--bg-surface);
    border: 1px solid var(--border);
    border-radius: 16px;
    box-shadow: var(--shadow);
}

</style>
