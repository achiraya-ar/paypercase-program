<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  AlertCircle,
  ArrowRight,
  Eye,
  EyeOff,
  LockKeyhole,
  Settings2,
  Upload,
} from "lucide-vue-next";
import { useAuth } from "@/composables/useAuth";

const props = defineProps<{
  configured: boolean;
}>();

const emit = defineEmits<{
  openSettings: [];
  openImport: [];
}>();

const { login } = useAuth();

const username = ref("");
const password = ref("");
const showPassword = ref(false);
const busy = ref(false);
const error = ref("");
const usernameInput = ref<HTMLInputElement | null>(null);
const year = new Date().getFullYear();

const statusLabel = computed(() =>
  props.configured
    ? "เชื่อมต่อ HOSxP พร้อมใช้งาน"
    : "ยังไม่ได้ตั้งค่าการเชื่อมต่อ",
);

function clearError() {
  if (error.value) error.value = "";
}

async function handleSubmit() {
  if (busy.value) return;

  error.value = "";
  if (username.value.trim() === "") {
    error.value = "กรุณากรอกชื่อผู้ใช้";
    usernameInput.value?.focus();
    return;
  }
  if (password.value === "") {
    error.value = "กรุณากรอกรหัสผ่าน";
    return;
  }
  if (!props.configured) {
    error.value = "ยังไม่ได้ตั้งค่าการเชื่อมต่อ HOSxP";
    return;
  }

  busy.value = true;

  // Give the disabled/loading button a frame to paint before the IPC call.
  await new Promise<void>((resolve) => {
    requestAnimationFrame(() => resolve());
  });

  try {
    await login(username.value.trim(), password.value);
    password.value = "";
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = false;
  }
}

onMounted(() => usernameInput.value?.focus());
</script>

<template>
  <div class="login">
    <aside class="login__brand">
      <div class="login__aurora login__aurora--one" aria-hidden="true" />
      <div class="login__aurora login__aurora--two" aria-hidden="true" />
      <div class="login__grid" aria-hidden="true" />

      <header class="login__brand-top">
        <img src="/app-icon.svg" alt="" class="login__brand-mark" />
        <div class="login__brand-titles">
          <span class="login__brand-name">PayPerCase</span>
          <span class="login__brand-sub"
            >ระบบจัดการค่าตอบแทนพนักงานนวดแผนไทย</span
          >
        </div>
      </header>

      <div class="login__stage">
        <h1 class="login__headline">
          ค่าตอบแทน<br />
          <span>ที่ตรวจสอบได้</span>
        </h1>

        <div class="login__art" aria-hidden="true">
          <img
            src="/login-money.svg"
            alt=""
            class="login__art-illustration"
          />
        </div>

      </div>

      <p class="login__brand-foot">
        © {{ year }} rxdevman · PayPerCase
      </p>
    </aside>

    <main class="login__main">
      <div class="login__card-wrap">
        <div class="login__mobile-brand">
          <img src="/app-icon.svg" alt="" />
          <div>
            <strong>PayPerCase</strong>
            <span>ระบบจัดการค่าตอบแทนพนักงานนวดแผนไทย</span>
          </div>
        </div>

        <section class="login__card" :aria-busy="busy">
          <header class="login__card-head">
            <div>
              <h2 class="login__card-title">เข้าสู่ระบบ</h2>
              <p class="login__card-sub">
                <span class="status-dot">
                  <span
                    class="status-dot__dot"
                    :class="{ ready: configured }"
                    aria-hidden="true"
                  />
                </span>
                {{ statusLabel }}
              </p>
            </div>
            <span class="login__lock">
              <LockKeyhole :size="20" />
            </span>
          </header>

          <Transition name="notice">
            <div v-if="!configured" class="login__notice" role="status">
              <div>
                <b>ยังไม่ได้ตั้งค่าการเชื่อมต่อ HOSxP</b>
                <small>
                  เปิดการตั้งค่าเพื่อเชื่อมต่อ HOSxP ก่อนเข้าสู่ระบบ
                </small>
              </div>
              <button
                type="button"
                class="login__notice-action"
                @click="emit('openSettings')"
              >
                <Settings2 :size="13" />
                ตั้งค่าการเชื่อมต่อ
              </button>
              <button
                type="button"
                class="login__notice-action"
                @click="emit('openImport')"
              >
                <Upload :size="13" />
                นำเข้าไฟล์ตั้งค่าจากเครื่องเดิม
              </button>
            </div>
          </Transition>

          <form class="login__form" novalidate @submit.prevent="handleSubmit">
            <label class="login__field">
              <span>ชื่อผู้ใช้</span>
              <input
                ref="usernameInput"
                v-model="username"
                class="login__input"
                type="text"
                autocomplete="username"
                autocapitalize="off"
                spellcheck="false"
                :disabled="busy"
                @input="clearError"
              />
            </label>

            <label class="login__field">
              <span>รหัสผ่าน</span>
              <span class="login__password">
                <input
                  v-model="password"
                  class="login__input"
                  :type="showPassword ? 'text' : 'password'"
                  autocomplete="current-password"
                  :disabled="busy"
                  @input="clearError"
                />
                <button
                  type="button"
                  class="login__eye"
                  :aria-label="showPassword ? 'ซ่อนรหัสผ่าน' : 'แสดงรหัสผ่าน'"
                  :title="showPassword ? 'ซ่อนรหัสผ่าน' : 'แสดงรหัสผ่าน'"
                  @click="showPassword = !showPassword"
                >
                  <EyeOff v-if="showPassword" :size="16" />
                  <Eye v-else :size="16" />
                </button>
              </span>
            </label>

            <Transition name="notice">
              <p v-if="error" class="login__error" role="alert">
                <AlertCircle :size="15" />
                <span>{{ error }}</span>
              </p>
            </Transition>

            <button
              type="submit"
              class="login__submit"
              :class="{ 'is-busy': busy }"
              :disabled="busy || !configured"
            >
              <ArrowRight :size="18" />
              <span>เข้าสู่ระบบ</span>
            </button>
          </form>
        </section>

        <p class="login__foot">© {{ year }} rxdevman · PayPerCase</p>
      </div>
    </main>
  </div>
</template>

<style scoped>
.login {
  display: grid;
  grid-template-columns: minmax(400px, 0.92fr) minmax(520px, 1.08fr);
  min-height: 100vh;
  background: var(--bg-surface);
}

/* ── Brand panel ───────────────────────────────────────────────────────── */
.login__brand {
  position: relative;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  overflow: hidden;
  padding: 44px 42px 30px;
  background:
    radial-gradient(circle at 92% 8%, rgba(124, 58, 237, 0.11), transparent 34%),
    radial-gradient(circle at 8% 94%, rgba(255, 171, 145, 0.2), transparent 40%),
    linear-gradient(165deg, #f6f1ff 0%, #fdf6ef 58%, #ffffff 100%);
  border-right: 1px solid var(--border);
}

.login__aurora {
  position: absolute;
  border-radius: 50%;
  pointer-events: none;
  filter: blur(64px);
}

.login__aurora--one {
  top: -22%;
  right: -18%;
  width: 66%;
  aspect-ratio: 1;
  background: rgba(124, 58, 237, 0.14);
  animation: login-drift 22s ease-in-out infinite alternate;
}

.login__aurora--two {
  bottom: -28%;
  left: -20%;
  width: 70%;
  aspect-ratio: 1;
  background: rgba(255, 171, 145, 0.2);
  animation: login-drift 28s ease-in-out infinite alternate-reverse;
}

.login__grid {
  position: absolute;
  inset: 0;
  background-image:
    linear-gradient(rgba(76, 29, 149, 0.045) 1px, transparent 1px),
    linear-gradient(90deg, rgba(76, 29, 149, 0.045) 1px, transparent 1px);
  background-size: 56px 56px;
  -webkit-mask-image: radial-gradient(ellipse at 50% 45%, #000 5%, transparent 72%);
  mask-image: radial-gradient(ellipse at 50% 45%, #000 5%, transparent 72%);
  pointer-events: none;
}

.login__brand-top {
  position: relative;
  z-index: 2;
  display: flex;
  align-items: center;
  gap: 12px;
}

.login__brand-mark {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  box-shadow: 0 12px 26px rgba(49, 16, 85, 0.16);
}

.login__brand-titles {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.login__brand-name {
  font-size: 19px;
  font-weight: 700;
  letter-spacing: -0.3px;
  color: var(--text-primary);
}

.login__brand-sub {
  font-size: 11.5px;
  color: var(--text-muted);
}

.login__stage {
  position: relative;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  margin: 16px 0;
  animation: login-rise 0.6s ease both;
}

.login__headline {
  margin: 0;
  text-align: center;
  font-size: clamp(30px, 3vw, 36px);
  font-weight: 700;
  line-height: 1.18;
  letter-spacing: -0.8px;
  color: var(--text-primary);
}

.login__headline span {
  background: linear-gradient(100deg, #4c1d95 10%, #7c3aed 48%, #f08a6b);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}

.login__art {
  position: relative;
  width: min(100%, 520px);
  margin-top: 2px;
  animation: login-float 9s ease-in-out infinite;
}

.login__art-illustration {
  display: block;
  width: 100%;
  height: auto;
  filter: drop-shadow(0 18px 32px rgba(49, 16, 85, 0.08));
}

.login__brand-foot {
  position: relative;
  z-index: 2;
  font-size: 10.5px;
  color: var(--text-gray);
}

/* ── Form panel ────────────────────────────────────────────────────────── */
.login__main {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  min-height: 100vh;
  overflow-y: auto;
  padding: 64px 40px 40px;
  background:
    radial-gradient(620px 460px at 86% 10%, rgba(124, 58, 237, 0.05), transparent 62%),
    radial-gradient(480px 380px at 12% 94%, rgba(255, 171, 145, 0.08), transparent 65%),
    var(--bg-surface-soft);
}

.login__card-wrap {
  width: 100%;
  max-width: 460px;
  animation: login-rise 0.55s ease both;
}

.login__mobile-brand {
  display: none;
  align-items: center;
  justify-content: center;
  gap: 11px;
  margin-bottom: 22px;
}

.login__mobile-brand img {
  width: 42px;
  height: 42px;
  border-radius: 11px;
}

.login__mobile-brand div {
  display: flex;
  flex-direction: column;
  line-height: 1.25;
}

.login__mobile-brand strong {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
}

.login__mobile-brand span {
  font-size: 10.5px;
  color: var(--text-muted);
}

.login__card {
  position: relative;
  padding: 32px;
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  background: var(--bg-surface);
  box-shadow: var(--shadow-lg);
}

.login__card-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 24px;
}

.login__card-title {
  margin: 0;
  font-size: 26px;
  font-weight: 700;
  line-height: 1.2;
  letter-spacing: -0.5px;
  color: var(--text-primary);
}

.login__card-sub {
  display: flex;
  align-items: center;
  gap: 7px;
  margin-top: 5px;
  font-size: 12.5px;
  color: var(--text-muted);
}

.status-dot {
  display: inline-flex;
  align-items: center;
  flex-shrink: 0;
}

.status-dot__dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: #f4b000;
  box-shadow: 0 0 0 3px rgba(244, 176, 0, 0.12);
}

.status-dot__dot.ready {
  background: var(--success);
  box-shadow: 0 0 0 3px var(--success-soft);
}

.login__lock {
  display: grid;
  place-items: center;
  width: 42px;
  height: 42px;
  flex-shrink: 0;
  border: 1px solid var(--border);
  border-radius: 12px;
  background: var(--primary-soft-2);
  color: var(--primary);
}

.login__notice {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-bottom: 18px;
  padding: 12px 14px;
  border: 1px solid var(--warn-border);
  border-radius: 10px;
  background: var(--warn-bg);
  color: #8a6420;
}

.login__notice b {
  display: block;
  font-size: 12.5px;
  font-weight: 600;
}

.login__notice small {
  display: block;
  margin-top: 2px;
  font-size: 11.5px;
  line-height: 1.45;
}

.login__notice-action {
  align-self: flex-start;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 6px 12px;
  border: 1px solid #e9c46a;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.7);
  color: #7a5700;
  font-family: var(--font);
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
}

.login__notice-action:hover {
  background: #fff;
  color: var(--text-primary);
}

.login__form {
  display: grid;
  gap: 15px;
}

.login__field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  font-size: 11.5px;
  font-weight: 600;
  color: var(--text-secondary);
}

.login__input {
  width: 100%;
  height: 42px;
  padding: 0 13px;
  border: 1px solid var(--border-input);
  border-radius: var(--radius);
  background: var(--bg-surface);
  color: var(--text-primary);
  font-family: var(--font);
  font-size: 14px;
  font-weight: 400;
  outline: none;
  transition:
    border-color 0.15s ease,
    box-shadow 0.15s ease;
}

.login__input:focus {
  border-color: var(--primary);
  box-shadow: 0 0 0 3px rgba(76, 29, 149, 0.12);
}

.login__input:disabled {
  opacity: 0.65;
  cursor: not-allowed;
}

.login__password {
  position: relative;
  display: block;
}

.login__password .login__input {
  padding-right: 44px;
}

.login__eye {
  position: absolute;
  top: 50%;
  right: 8px;
  display: grid;
  place-items: center;
  width: 30px;
  height: 30px;
  padding: 0;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--text-gray);
  cursor: pointer;
  transform: translateY(-50%);
  transition:
    background 0.15s ease,
    color 0.15s ease;
}

.login__eye:hover {
  background: var(--primary-soft-2);
  color: var(--primary);
}

.login__error {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  padding: 9px 11px;
  border: 1px solid #f7b6b0;
  border-radius: 8px;
  background: var(--error-soft);
  color: var(--error);
  font-size: 11.5px;
  line-height: 1.45;
}

.login__error svg {
  flex-shrink: 0;
  margin-top: 1px;
}

.login__submit {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  width: 100%;
  height: 44px;
  margin-top: 2px;
  border: none;
  border-radius: 999px;
  background: var(--primary);
  color: #fff;
  font-family: var(--font);
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  box-shadow: 0 10px 24px rgba(76, 29, 149, 0.2);
  transition:
    background 0.15s ease,
    box-shadow 0.15s ease,
    transform 0.15s ease,
    opacity 0.15s ease;
}

.login__submit:hover:not(:disabled) {
  background: var(--primary-hover);
  box-shadow: 0 12px 28px rgba(76, 29, 149, 0.26);
}

.login__submit:active:not(:disabled) {
  transform: translateY(1px);
}

.login__submit:disabled {
  background: #ddd6ee;
  color: #6f6685;
  box-shadow: none;
  cursor: not-allowed;
}

.login__submit.is-busy {
  cursor: progress;
}

.login__foot {
  margin-top: 22px;
  text-align: center;
  font-size: 10.5px;
  color: var(--text-gray);
}

.notice-enter-active,
.notice-leave-active {
  transition:
    opacity 0.18s ease,
    transform 0.18s ease;
}

.notice-enter-from,
.notice-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}

@keyframes login-rise {
  from {
    opacity: 0;
    transform: translateY(14px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

@keyframes login-drift {
  to {
    transform: translate3d(26px, 22px, 0) scale(1.06);
  }
}

@keyframes login-float {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(-7px);
  }
}

@media (max-height: 760px) {
  .login__main {
    padding: 60px 32px 28px;
  }

  .login__art {
    width: min(100%, 410px);
  }

  .login__headline {
    font-size: 30px;
  }

  .login__card {
    padding: 26px;
  }
}

@media (max-width: 1000px) {
  .login {
    grid-template-columns: 1fr;
  }

  .login__brand {
    display: none;
  }

  .login__main {
    padding: 56px 24px 24px;
  }

  .login__mobile-brand {
    display: flex;
  }
}

@media (max-width: 700px) {
  .login__card {
    padding: 24px;
    border-radius: 14px;
  }

  .login__card-title {
    font-size: 23px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .login__stage,
  .login__card-wrap,
  .login__aurora,
  .login__art {
    animation: none;
  }

  .notice-enter-active,
  .notice-leave-active {
    transition: none;
  }
}
</style>
