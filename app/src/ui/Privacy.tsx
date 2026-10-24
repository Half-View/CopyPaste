import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { lockSaid, t } from "../locales";
import { Band, Knob, Line } from "./Bits";
import type { LockStatus } from "./LockGate";

const IDLE_CHOICES = [1, 5, 15, 30, 60];

type Props = {
  onLockChange?: (status: LockStatus) => void;
};

export default function Privacy({ onLockChange }: Props) {
  const [status, setStatus] = useState<LockStatus | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [unlock, setUnlock] = useState("");
  const [recovery, setRecovery] = useState("");
  const [password, setPassword] = useState("");
  const [nextUnlock, setNextUnlock] = useState("");
  const [nextRecovery, setNextRecovery] = useState("");
  const [idle, setIdle] = useState(15);
  const [busy, setBusy] = useState(false);

  const refresh = useCallback(async () => {
    try {
      const now = await invoke<LockStatus>("lock_status");
      setStatus(now);
      setIdle(now.idleMinutes);
      onLockChange?.(now);
      setTrouble(null);
    } catch (why) {
      setTrouble(lockSaid(why));
    }
  }, [onLockChange]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    const heard = listen("lock-sealed", () => {
      void refresh();
    });
    return () => {
      void heard.then((drop) => drop());
    };
  }, [refresh]);

  async function run(work: () => Promise<LockStatus>) {
    setBusy(true);
    setTrouble(null);
    try {
      const now = await work();
      setStatus(now);
      setIdle(now.idleMinutes);
      onLockChange?.(now);
      setUnlock("");
      setRecovery("");
      setPassword("");
      setNextUnlock("");
      setNextRecovery("");
    } catch (why) {
      setTrouble(lockSaid(why));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <h1>{t("railPrivacy")}</h1>

      <Band says={t("bandLock")} />

      <Line says={t("lockOn")} why={t("lockOnWhy")}>
        <Knob
          on={!!status?.enabled}
          says={t("lockOn")}
          asleep={busy}
          onPress={() => {
            if (status?.enabled) {
              if (!password) {
                setTrouble(t("lockNeedPassword"));
                return;
              }
              void run(() => invoke("lock_disable", { password }));
            } else {
              if (!unlock || !recovery) {
                setTrouble(t("lockNeedBoth"));
                return;
              }
              void run(() =>
                invoke("lock_enable", {
                  unlock,
                  recovery,
                  idleMinutes: idle,
                }),
              );
            }
          }}
        />
      </Line>

      {!status?.enabled && (
        <>
          <Line says={t("lockUnlock")} why={t("lockUnlockWhy")} stacked>
            <input
              type="password"
              aria-label={t("lockUnlock")}
              value={unlock}
              disabled={busy}
              onChange={(event) => setUnlock(event.target.value)}
            />
          </Line>
          <Line says={t("lockRecovery")} why={t("lockRecoveryWhy")} stacked>
            <input
              type="password"
              aria-label={t("lockRecovery")}
              value={recovery}
              disabled={busy}
              onChange={(event) => setRecovery(event.target.value)}
            />
          </Line>
          <Line says={t("lockIdle")} why={t("lockIdleWhy")}>
            <select
              aria-label={t("lockIdle")}
              value={idle}
              disabled={busy}
              onChange={(event) => setIdle(Number(event.target.value))}
            >
              {IDLE_CHOICES.map((one) => (
                <option key={one} value={one}>
                  {t("lockIdleMinutes").replace("{n}", String(one))}
                </option>
              ))}
            </select>
          </Line>
        </>
      )}

      {status?.enabled && (
        <>
          <Line says={t("lockPassword")} why={t("lockPasswordWhy")} stacked>
            <input
              type="password"
              aria-label={t("lockPassword")}
              value={password}
              disabled={busy}
              onChange={(event) => setPassword(event.target.value)}
            />
          </Line>

          <Line says={t("lockIdle")} why={t("lockIdleWhy")}>
            <select
              aria-label={t("lockIdle")}
              value={idle}
              disabled={busy}
              onChange={(event) => {
                const minutes = Number(event.target.value);
                setIdle(minutes);
                void run(() => invoke("lock_idle", { idleMinutes: minutes }));
              }}
            >
              {IDLE_CHOICES.map((one) => (
                <option key={one} value={one}>
                  {t("lockIdleMinutes").replace("{n}", String(one))}
                </option>
              ))}
            </select>
          </Line>

          <Band says={t("bandLockChange")} />

          <Line says={t("lockNewUnlock")} why={t("lockNewUnlockWhy")} stacked>
            <input
              type="password"
              aria-label={t("lockNewUnlock")}
              value={nextUnlock}
              disabled={busy}
              onChange={(event) => setNextUnlock(event.target.value)}
            />
            <button
              type="button"
              className="strong"
              disabled={busy || !password || !nextUnlock}
              onClick={() => {
                if (!password) {
                  setTrouble(t("lockNeedPassword"));
                  return;
                }
                void run(() =>
                  invoke("lock_change_unlock", {
                    password,
                    newUnlock: nextUnlock,
                  }),
                );
              }}
            >
              {busy ? t("busy") : t("lockSaveUnlock")}
            </button>
          </Line>

          <Line says={t("lockNewRecovery")} why={t("lockNewRecoveryWhy")} stacked>
            <input
              type="password"
              aria-label={t("lockNewRecovery")}
              value={nextRecovery}
              disabled={busy}
              onChange={(event) => setNextRecovery(event.target.value)}
            />
            <button
              type="button"
              className="strong"
              disabled={busy || !password || !nextRecovery}
              onClick={() => {
                if (!password) {
                  setTrouble(t("lockNeedPassword"));
                  return;
                }
                void run(() =>
                  invoke("lock_change_recovery", {
                    password,
                    newRecovery: nextRecovery,
                  }),
                );
              }}
            >
              {busy ? t("busy") : t("lockSaveRecovery")}
            </button>
          </Line>
        </>
      )}

      {trouble && <div className="alarm">{trouble}</div>}
    </>
  );
}
