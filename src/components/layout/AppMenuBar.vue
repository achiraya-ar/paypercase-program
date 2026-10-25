<template>
    <header class="top-bar">
        <div class="top-bar__left">
            <div class="top-bar__brand-wrap">
                <button
                    type="button"
                    class="top-bar__brand"
                    title="ตั้งค่าโปรแกรม"
                    aria-haspopup="menu"
                    :aria-expanded="showAppMenu"
                    @click="toggleAppMenu"
                >
                    <img src="/app-icon.svg" alt="" />
                    <span class="top-bar__titles">
                        <span class="top-bar__name-row">
                            <span class="top-bar__name">PayPerCase</span>
                            <span
                                class="top-bar__health-dot"
                                :class="connected ? 'is-online' : 'is-offline'"
                                :title="healthTitle"
                                :aria-label="healthTitle"
                                role="status"
                            />
                        </span>
                        <span class="top-bar__sub"
                            >ระบบจัดการค่าตอบแทนพนักงานนวดแผนไทย</span
                        >
                    </span>
                </button>

                <Transition name="dropdown">
                    <div
                        v-if="showAppMenu"
                        class="dropdown-menu top-bar__app-menu"
                        role="menu"
                    >
                        <div
                            class="dropdown-menu__item"
                            role="menuitem"
                            @click="handleAppAction('connection')"
                        >
                            <Settings :size="14" />
                            ตั้งค่าการเชื่อมต่อ
                        </div>
                        <div
                            class="dropdown-menu__item"
                            role="menuitem"
                            @click="handleAppAction('settings')"
                        >
                            <SlidersHorizontal :size="14" />
                            ตั้งค่าระบบ
                        </div>
                    </div>
                </Transition>
            </div>
        </div>

        <nav class="top-bar__nav" role="tablist" aria-label="เมนูหลัก">
            <button
                v-for="item in navItems"
                :key="item.key"
                type="button"
                class="nav-pill"
                :class="[
                    `nav-pill--${item.tone}`,
                    { active: store.activeTab === item.key },
                ]"
                role="tab"
                :aria-selected="store.activeTab === item.key"
                :title="item.title"
                @click="store.setTab(item.key)"
            >
                <component :is="item.icon" :size="14" />
                {{ item.label }}
            </button>
        </nav>

        <div class="top-bar__right">
            <div v-if="userName" class="user-chip">
                <span class="user-chip__avatar">{{ avatarInitial }}</span>
                <span class="user-chip__text">
                    <span class="user-chip__name">{{ userName }}</span>
                    <span class="user-chip__login">{{ userLogin }}</span>
                </span>
                <span class="user-chip__divider" aria-hidden="true" />
                <button
                    type="button"
                    class="user-chip__logout"
                    title="ออกจากระบบ"
                    aria-label="ออกจากระบบ"
                    @click="handleLogout"
                >
                    <LogOut :size="15" />
                </button>
            </div>
        </div>
    </header>
</template>

<script setup lang="ts">
import { computed, ref, onMounted, onUnmounted } from "vue";
import { useAppStore } from "@/stores/app";
import {
    ClipboardList,
    LogOut,
    Settings,
    SlidersHorizontal,
    Trash2,
    Upload,
} from "lucide-vue-next";

const props = defineProps<{
    userName?: string;
    userLogin?: string;
}>();

const emit = defineEmits<{
    "open-connection": [];
    "open-settings": [];
    logout: [];
}>();

const store = useAppStore();
const connected = computed(() => store.isConnected);
const healthTitle = computed(() =>
    connected.value
        ? "เชื่อมต่อ HOSxP แล้ว · READ-ONLY"
        : "ยังไม่ได้เชื่อมต่อ HOSxP",
);

const navItems = [
    {
        key: "data",
        label: "บันทึกค่าตอบแทน",
        title: "ข้อมูลผู้ป่วย · บันทึกค่าตอบแทน",
        tone: "data",
        icon: ClipboardList,
    },
    {
        key: "pending",
        label: "ส่งออกข้อมูล",
        title: "ข้อมูลรอส่งออก · ตรวจสอบและส่งออก",
        tone: "pending",
        icon: Upload,
    },
    {
        key: "delete",
        label: "ลบข้อมูล",
        title: "ลบข้อมูลย้อนหลัง",
        tone: "danger",
        icon: Trash2,
    },
] as const;

const showAppMenu = ref(false);

const avatarInitial = computed(() => {
    const name = props.userLogin?.trim() || props.userName?.trim() || "";
    return Array.from(name)[0]?.toUpperCase() || "?";
});

function toggleAppMenu() {
    showAppMenu.value = !showAppMenu.value;
}

function closeAppMenu() {
    showAppMenu.value = false;
}

function handleAppAction(action: "connection" | "settings") {
    closeAppMenu();
    if (action === "connection") emit("open-connection");
    else if (action === "settings") emit("open-settings");
}

function handleLogout() {
    closeAppMenu();
    emit("logout");
}

function onClickOutside(e: MouseEvent) {
    const target = e.target as HTMLElement;
    if (!target.closest(".top-bar__brand-wrap")) {
        closeAppMenu();
    }
}

onMounted(() => document.addEventListener("click", onClickOutside));
onUnmounted(() => document.removeEventListener("click", onClickOutside));
</script>

<style scoped>
.top-bar {
    display: flex;
    align-items: center;
    gap: 16px;
    height: 56px;
    padding: 0 18px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
}

.top-bar__left {
    display: flex;
    align-items: center;
    min-width: 0;
}

.top-bar__brand-wrap {
    position: relative;
}

.top-bar__brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 6px;
    border: 1px solid transparent;
    border-radius: 10px;
    background: transparent;
    text-align: left;
    cursor: pointer;
    font-family: var(--font);
    transition:
        background 0.15s,
        border-color 0.15s;
}

.top-bar__brand:hover {
    border-color: var(--border);
    background: var(--primary-soft-2);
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

.top-bar__name-row {
    display: flex;
    align-items: center;
    gap: 6px;
}

.top-bar__name {
    font-size: 15px;
    font-weight: 700;
    letter-spacing: -0.25px;
    color: var(--text-primary);
}

.top-bar__health-dot {
    width: 7px;
    height: 7px;
    flex-shrink: 0;
    border-radius: 50%;
    background: var(--text-gray);
    box-shadow: 0 0 0 3px var(--border-light);
}

.top-bar__health-dot.is-online {
    background: var(--success);
    box-shadow: 0 0 0 3px var(--success-soft);
}

.top-bar__health-dot.is-offline {
    background: var(--text-gray);
    box-shadow: 0 0 0 3px var(--border-light);
}

.top-bar__sub {
    max-width: 280px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 10.5px;
    color: var(--text-gray);
}

.top-bar__app-menu {
    top: calc(100% + 8px);
    left: 6px;
    min-width: 218px;
}

.top-bar__nav {
    display: flex;
    align-items: center;
    gap: 3px;
    padding: 4px;
    flex-shrink: 0;
    border: 1px solid var(--border);
    border-radius: 999px;
    background: var(--primary-soft-2);
}

.nav-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border: none;
    border-radius: 999px;
    background: transparent;
    color: var(--text-muted);
    font-family: var(--font);
    font-size: 11.5px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    transition:
        background 0.15s,
        color 0.15s,
        box-shadow 0.15s;
}

.nav-pill:hover {
    background: rgba(255, 255, 255, 0.7);
    color: var(--primary);
}

.nav-pill.active {
    background: var(--bg-surface);
    font-weight: 600;
    box-shadow: 0 1px 3px rgba(49, 16, 85, 0.13);
}

.nav-pill--data.active {
    color: var(--primary);
}

.nav-pill--pending.active {
    color: #9a3412;
}

.nav-pill--danger.active {
    color: var(--error);
}

.top-bar__right {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
}

.user-chip {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 4px 5px 4px 4px;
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

.user-chip__login {
    max-width: 180px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 9.5px;
    color: var(--text-gray);
}

.user-chip__divider {
    width: 1px;
    height: 20px;
    flex-shrink: 0;
    background: var(--border);
}

.user-chip__logout {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    transition:
        background 0.15s,
        color 0.15s;
}

.user-chip__logout:hover {
    background: var(--error-soft);
    color: var(--error);
}

.dropdown-enter-active,
.dropdown-leave-active {
    transition:
        opacity 0.14s ease,
        transform 0.14s ease;
}

.dropdown-enter-from,
.dropdown-leave-to {
    opacity: 0;
    transform: translateY(-3px);
}

@media (max-width: 1180px) {
    .top-bar__sub {
        display: none;
    }
}
</style>
