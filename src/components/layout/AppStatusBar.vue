<template>
    <div class="status-bar">
        <span class="text-sm" style="color: #9fa8da"> © 2026 rxdevman </span>
        <span class="flex-1" />
        <span
            class="status-indicator"
            :class="
                isConnected
                    ? 'status-bar__connected'
                    : 'status-bar__disconnected'
            "
            :title="statusText"
        >
            <Wifi v-if="isConnected" :size="14" />
            <WifiOff v-else :size="14" />
        </span>
    </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useAppStore } from "@/stores/app";
import { Wifi, WifiOff } from "lucide-vue-next";

const store = useAppStore();
const isConnected = computed(() => store.isConnected);
const statusText = computed(() => store.statusText);
</script>

<style scoped>
.status-indicator {
    display: inline-flex;
    align-items: center;
    gap: 5px;
}
</style>
