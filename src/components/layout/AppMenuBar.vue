<template>
    <header class="top-bar">
        <div class="top-bar__left">
            <button
                type="button"
                class="top-bar__brand"
                title="ตั้งค่าระบบ"
                aria-label="เปิดการตั้งค่า PayPerCase"
                @click="emit('open-settings')"
            >
                <img src="/app-icon.svg" alt="" />
                <span class="top-bar__titles">
                    <span class="top-bar__name">PayPerCase</span>
                    <span class="top-bar__sub"
                        >ระบบจัดการค่าตอบแทนพนักงานนวดแผนไทย</span
                    >
                </span>
            </button>

            <span
                class="top-bar__health"
                :class="connected ? 'is-online' : 'is-offline'"
                :title="statusText"
                role="status"
            >
                <span class="top-bar__health-dot" aria-hidden="true" />
                HOSxP
            </span>
        </div>

        <nav class="top-bar__nav" aria-label="เมนูหลัก">
            <!-- Menu: การเชื่อมต่อ -->
            <div
                class="menu-bar__item"
                :class="{ active: openMenu === 'conn' }"
                @click="toggleMenu('conn')"
            >
                การเชื่อมต่อ
                <div v-if="openMenu === 'conn'" class="dropdown-menu">
                    <div
                        class="dropdown-menu__item"
                        @click.stop="closeAndEmit('open-connection')"
                    >
                        ตั้งค่าการเชื่อมต่อ HOSxP
                    </div>
                    <div class="dropdown-menu__separator" />
                    <div
                        class="dropdown-menu__item"
                        @click.stop="closeAndEmit('reconnect')"
                    >
                        เชื่อมต่อใหม่
                    </div>
                    <div
                        class="dropdown-menu__item"
                        @click.stop="closeAndEmit('disconnect')"
                    >
                        ตัดการเชื่อมต่อ
                    </div>
                </div>
            </div>

            <!-- Menu: การตั้งค่า -->
            <div
                class="menu-bar__item"
                :class="{ active: openMenu === 'settings' }"
                @click="toggleMenu('settings')"
            >
                การตั้งค่า
                <div v-if="openMenu === 'settings'" class="dropdown-menu">
                    <div
                        class="dropdown-menu__item"
                        @click.stop="closeAndEmit('open-settings')"
                    >
                        ตั้งค่าระบบ
                    </div>
                </div>
            </div>

            <!-- Menu: เกี่ยวกับ -->
            <div
                class="menu-bar__item"
                :class="{ active: openMenu === 'about' }"
                @click="toggleMenu('about')"
            >
                เกี่ยวกับ
                <div v-if="openMenu === 'about'" class="dropdown-menu">
                    <div
                        class="dropdown-menu__item"
                        @click.stop="closeAndEmit('show-safety')"
                    >
                        นโยบายความปลอดภัย HOSxP
                    </div>
                    <div
                        class="dropdown-menu__item"
                        @click.stop="openDisclaimer"
                    >
                        ข้อจำกัดความรับผิดชอบ
                    </div>
                    <div class="dropdown-menu__separator" />
                    <div class="dropdown-menu__item" @click.stop="closeMenu">
                        <span>PayPerCase</span>
                    </div>
                </div>
            </div>
        </nav>

        <div class="top-bar__right">
            <div v-if="userName" class="user-chip">
                <span class="user-chip__avatar">{{ avatarInitial }}</span>
                <span class="user-chip__text">
                    <span
                        class="user-chip__name"
                        :title="`${userName} (${userLogin})`"
                        >{{ userName }}</span
                    >
                    <span class="user-chip__role">เจ้าหน้าที่</span>
                </span>
            </div>
            <button
                type="button"
                class="top-bar__logout"
                title="ออกจากระบบ"
                aria-label="ออกจากระบบ"
                @click="handleLogout"
            >
                <LogOut :size="14" />
                <span>ออกจากระบบ</span>
            </button>
        </div>
    </header>

    <!-- Disclaimer Modal -->
    <div
        v-if="showDisclaimer"
        class="modal-backdrop"
        @click.self="closeDisclaimer"
    >
        <div
            class="modal"
            role="dialog"
            aria-modal="true"
            aria-label="ข้อจำกัดความรับผิดชอบ"
        >
            <header class="modal__header">
                <span>ข้อจำกัดความรับผิดชอบ</span>
                <button class="modal__close-btn" @click="closeDisclaimer">
                    <X :size="16" />
                </button>
            </header>
            <div class="modal__body">
                ผู้พัฒนาไม่รับผิดชอบต่อความเสียหายหรือการสูญเสียใด ๆ
                ที่อาจเกิดขึ้นจากการใช้งานซอฟต์แวร์นี้
            </div>
            <footer class="modal__footer">
                <button class="btn" @click="closeDisclaimer">ปิด</button>
            </footer>
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed, ref, onMounted, onUnmounted } from "vue";
import { useAppStore } from "@/stores/app";
import { LogOut, X } from "lucide-vue-next";

const props = defineProps<{
    userName?: string;
    userLogin?: string;
}>();

type MenuEmitEvent =
    | "open-connection"
    | "open-settings"
    | "show-safety"
    | "reconnect"
    | "disconnect"
    | "exit";

const emit = defineEmits<{
    "open-connection": [];
    "open-settings": [];
    "show-safety": [];
    reconnect: [];
    disconnect: [];
    exit: [];
    logout: [];
}>();

const store = useAppStore();
const connected = computed(() => store.isConnected);
const statusText = computed(() => store.statusText);

const openMenu = ref<string | null>(null);
const showDisclaimer = ref(false);

const avatarInitial = computed(() => {
    const name = props.userName?.trim() || props.userLogin?.trim() || "";
    return Array.from(name)[0]?.toUpperCase() || "?";
});

function toggleMenu(name: string) {
    openMenu.value = openMenu.value === name ? null : name;
}

function closeMenu() {
    openMenu.value = null;
}

function closeAndEmit(event: MenuEmitEvent) {
    closeMenu();
    switch (event) {
        case "open-connection":
            emit("open-connection");
            break;
        case "open-settings":
            emit("open-settings");
            break;
        case "show-safety":
            emit("show-safety");
            break;
        case "reconnect":
            emit("reconnect");
            break;
        case "disconnect":
            emit("disconnect");
            break;
        case "exit":
            emit("exit");
            break;
    }
}

function openDisclaimer() {
    closeMenu();
    showDisclaimer.value = true;
}

function closeDisclaimer() {
    showDisclaimer.value = false;
}

function handleLogout() {
    closeMenu();
    emit("logout");
}

function onClickOutside(e: MouseEvent) {
    const target = e.target as HTMLElement;
    if (!target.closest(".menu-bar__item")) {
        closeMenu();
    }
}

onMounted(() => document.addEventListener("click", onClickOutside));
onUnmounted(() => document.removeEventListener("click", onClickOutside));
</script>

<style scoped>
.top-bar {
    display: flex;
    align-items: center;
    gap: 18px;
    height: 56px;
    padding: 0 18px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
}

.top-bar__left {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
}

.top-bar__brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0;
    border: none;
    background: transparent;
    cursor: pointer;
    text-align: left;
}

.top-bar__brand img {
    width: 32px;
    height: 32px;
    border-radius: 9px;
    flex-shrink: 0;
}

.top-bar__titles {
    display: flex;
    flex-direction: column;
    line-height: 1.2;
    min-width: 0;
}

.top-bar__name {
    font-size: 15px;
    font-weight: 700;
    letter-spacing: -0.25px;
    color: var(--text-primary);
}

.top-bar__sub {
    max-width: 280px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 10.5px;
    color: var(--text-gray);
}

.top-bar__health {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 9px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--bg-surface-soft);
    color: var(--text-muted);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.03em;
    white-space: nowrap;
    cursor: default;
}

.top-bar__health-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--text-gray);
    flex-shrink: 0;
}

.top-bar__health.is-online .top-bar__health-dot {
    background: var(--success);
    box-shadow: 0 0 0 3px var(--success-soft);
}

.top-bar__health.is-offline .top-bar__health-dot {
    background: var(--text-gray);
    box-shadow: 0 0 0 3px var(--border-light);
}

.top-bar__nav {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-left: 4px;
}

.menu-bar__item {
    position: relative;
    padding: 7px 12px;
    border-radius: 999px;
    color: var(--text-secondary);
    font-size: 12.5px;
    cursor: pointer;
    user-select: none;
    transition:
        background 0.15s,
        color 0.15s;
}

.menu-bar__item:hover {
    background: var(--primary-soft-2);
    color: var(--primary);
}

.menu-bar__item.active {
    background: var(--primary-soft);
    color: var(--primary);
}

.top-bar__right {
    display: flex;
    align-items: center;
    gap: 9px;
    margin-left: auto;
}

.user-chip {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 4px 12px 4px 4px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--bg-surface-soft);
}

.user-chip__avatar {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: var(--primary-soft);
    color: var(--primary);
    font-size: 11px;
    font-weight: 700;
    flex-shrink: 0;
}

.user-chip__text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.35;
}

.user-chip__name {
    max-width: 180px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-primary);
}

.user-chip__role {
    font-size: 9.5px;
    color: var(--text-gray);
}

.top-bar__logout {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 7px 12px;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: transparent;
    color: var(--text-secondary);
    font-family: var(--font);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    transition:
        background 0.15s,
        border-color 0.15s,
        color 0.15s;
}

.top-bar__logout:hover {
    background: var(--primary-soft-2);
    border-color: var(--secondary);
    color: var(--primary);
}

@media (max-width: 1180px) {
    .top-bar__sub {
        display: none;
    }

    .user-chip__role {
        display: none;
    }

    .top-bar__logout span {
        display: none;
    }
}

/* Disclaimer modal */
.modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(31, 22, 51, 0.38);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
    z-index: 1000;
}
.modal {
    background: var(--bg-surface);
    border-radius: var(--radius-lg);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-lg);
    width: 420px;
    max-width: calc(100% - 40px);
    overflow: hidden;
}
.modal__header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border);
    font-weight: 600;
    font-size: 15px;
    color: var(--text-primary);
}
.modal__close-btn {
    background: none;
    border: none;
    cursor: pointer;
    color: var(--text-gray);
    padding: 6px;
    border-radius: 999px;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.15s;
}
.modal__close-btn:hover {
    background: var(--primary-soft-2);
    color: var(--primary);
}
.modal__body {
    font-size: 13px;
    color: var(--text-primary);
    line-height: 1.7;
    padding: 20px;
}
.modal__footer {
    text-align: right;
    padding: 12px 20px;
    border-top: 1px solid var(--border);
}
.btn {
    background: var(--primary);
    color: #fff;
    border: none;
    padding: 7px 17px;
    border-radius: 9999px;
    cursor: pointer;
    font-size: 13px;
    font-family: var(--font);
    transition: background 0.15s;
}
.btn:hover {
    background: var(--primary-hover);
}
</style>
