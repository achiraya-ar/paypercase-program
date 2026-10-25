import { ref } from "vue";
import * as cmd from "./useCommands";
import type { SessionUser } from "../types";

const session = ref<SessionUser | null>(null);
const authChecked = ref(false);
let bootstrapPromise: Promise<void> | null = null;

export function useAuth() {
  async function bootstrap() {
    if (authChecked.value) return;
    if (!bootstrapPromise) {
      bootstrapPromise = (async () => {
        try {
          session.value = await cmd.currentSession();
        } catch (e) {
          console.warn("session bootstrap error:", e);
          session.value = null;
        } finally {
          authChecked.value = true;
        }
      })();
    }
    await bootstrapPromise;
  }

  async function login(username: string, password: string) {
    const user = await cmd.login(username, password);
    session.value = user;
    authChecked.value = true;
    return user;
  }

  async function logout() {
    try {
      await cmd.logout();
    } catch (e) {
      console.warn("logout error:", e);
    } finally {
      session.value = null;
    }
  }

  return {
    session,
    authChecked,
    bootstrap,
    login,
    logout,
  };
}
