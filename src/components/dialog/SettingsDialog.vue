<template>
    <div class="modal-overlay" @click.self="$emit('close')">
        <div class="modal" style="width: 860px; height: 680px">
            <div class="modal__header">
                <span class="modal__title"
                    ><Settings :size="16" /> การตั้งค่าระบบ</span
                >
                <button class="modal__close" @click="$emit('close')">
                    <X :size="16" />
                </button>
            </div>

            <div
                class="modal__body"
                style="
                    padding: 0;
                    display: flex;
                    flex-direction: column;
                    flex: 1;
                    overflow: hidden;
                "
            >
                <!-- Sub-tabs -->
                <div
                    class="sub-tabs"
                    style="flex-shrink: 0; border-bottom: 1px solid var(--border)"
                >
                    <div
                        v-for="tab in tabs"
                        :key="tab.key"
                        class="sub-tab"
                        :class="{ active: activeSubTab === tab.key }"
                        @click="activeSubTab = tab.key"
                    >
                        <component :is="tab.icon" :size="13" />
                        {{ tab.label }}
                    </div>
                </div>

                <!-- Tab content -->
                <div style="flex: 1; overflow: auto; padding: 16px">
                    <PttypeTab v-if="activeSubTab === 'pttype'" />
                    <ProcedureTab v-else-if="activeSubTab === 'procedure'" />
                    <DrugTab v-else-if="activeSubTab === 'drug'" />
                    <ProviderTab v-else-if="activeSubTab === 'provider'" />
                    <PayoutTab v-else-if="activeSubTab === 'payout'" />
                    <TransferTab v-else-if="activeSubTab === 'transfer'" />
                </div>
            </div>

            <div class="modal__footer">
                <button class="btn btn-secondary" @click="$emit('close')">
                    ปิด
                </button>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref } from "vue";
import {
    Settings,
    X,
    CreditCard,
    Stethoscope,
    Pill,
    User,
    Banknote,
    ArrowDownUp,
} from "lucide-vue-next";
import PttypeTab from "@/components/settings/PttypeTab.vue";
import ProcedureTab from "@/components/settings/ProcedureTab.vue";
import DrugTab from "@/components/settings/DrugTab.vue";
import ProviderTab from "@/components/settings/ProviderTab.vue";
import PayoutTab from "@/components/settings/PayoutTab.vue";
import TransferTab from "@/components/settings/TransferTab.vue";

defineEmits<{ close: [] }>();

const activeSubTab = ref("pttype");
const tabs = [
    { key: "pttype", label: "สิทธิการรักษา", icon: CreditCard },
    { key: "procedure", label: "หัตถการ", icon: Stethoscope },
    { key: "drug", label: "ยาสมุนไพร", icon: Pill },
    { key: "provider", label: "พนักงาน", icon: User },
    { key: "payout", label: "ค่าตอบแทน", icon: Banknote },
    { key: "transfer", label: "นำเข้า/ส่งออก", icon: ArrowDownUp },
];
</script>
