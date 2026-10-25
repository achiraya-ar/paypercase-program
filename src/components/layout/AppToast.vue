<template>
    <Teleport to="body">
        <div class="toast-container">
            <TransitionGroup name="toast">
                <div
                    v-for="t in toasts"
                    :key="t.id"
                    class="toast"
                    :class="`toast--${t.type}`"
                    @click="dismiss(t.id)"
                >
                    <span class="toast__icon">
                        <CheckCircle2 v-if="t.type === 'success'" :size="16" />
                        <XCircle v-else-if="t.type === 'error'" :size="16" />
                        <AlertTriangle
                            v-else-if="t.type === 'warning'"
                            :size="16"
                        />
                        <Info v-else :size="16" />
                    </span>
                    <span class="toast__msg">{{ t.message }}</span>
                    <button class="toast__close" @click.stop="dismiss(t.id)">
                        <X :size="14" />
                    </button>
                </div>
            </TransitionGroup>
        </div>
    </Teleport>
</template>

<script setup lang="ts">
import { useToast } from "@/composables/useToast";
import { CheckCircle2, XCircle, AlertTriangle, Info, X } from "lucide-vue-next";

const { toasts, dismiss } = useToast();
</script>

<style scoped>
.toast-container {
    position: fixed;
    bottom: 28px;
    right: 24px;
    z-index: 99999;
    display: flex;
    flex-direction: column;
    gap: 10px;
    pointer-events: none;
}

.toast {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 260px;
    max-width: 410px;
    padding: 12px 14px;
    border: 1px solid var(--border);
    border-left-width: 3px;
    border-radius: 12px;
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--shadow-lg);
    font-family: var(--font);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    pointer-events: all;
    user-select: none;
    line-height: 1.45;
}

.toast--success {
    border-left-color: var(--success);
}
.toast--success .toast__icon {
    color: var(--success);
}

.toast--error {
    border-left-color: var(--error);
}
.toast--error .toast__icon {
    color: var(--error);
}

.toast--warning {
    border-left-color: #d97706;
}
.toast--warning .toast__icon {
    color: #d97706;
}

.toast--info {
    border-left-color: var(--primary);
}
.toast--info .toast__icon {
    color: var(--primary);
}

.toast__icon {
    display: flex;
    align-items: center;
    flex-shrink: 0;
}

.toast__msg {
    flex: 1;
}

.toast__close {
    background: none;
    border: none;
    color: var(--text-gray);
    cursor: pointer;
    padding: 0 2px;
    line-height: 1;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
}

.toast__close:hover {
    color: var(--text-primary);
}

/* Transition */
.toast-enter-active {
    transition: all 0.28s cubic-bezier(0.34, 1.3, 0.64, 1);
}

.toast-leave-active {
    transition: all 0.22s ease-in;
}

.toast-enter-from {
    opacity: 0;
    transform: translateX(60px);
}

.toast-leave-to {
    opacity: 0;
    transform: translateX(60px);
}
</style>
