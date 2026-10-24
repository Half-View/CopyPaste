import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { lockSaid, t } from "../locales";

export type LockStatus = {
  enabled: boolean;
  unlocked: boolean;
  idleMinutes: number;
};

type Props = {
  onOpened: (status: LockStatus) => void;
};

export default function LockGate({ onOpened }: Props) {
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [recover, setRecover] = useState(false);

  async function run(work: () => Promise<LockStatus>) {
    setBusy(true);
    setTrouble(null);
    try {
      const now = await work();
      setPassword("");
      onOpened(now);
    } catch (why) {
      setTrouble(lockSaid(why));
      setPassword("");
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key !== "Escape" || busy) {
        return;
      }
      event.preventDefault();
      void getCurrentWindow().close();
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [busy]);

  return (
    <div className="lock-gate">
      <div className="lock-gate-box">
        <h1>{t("lockGateTitle")}</h1>
        <p className="lock-gate-why">{t("lockGateWhy")}</p>
        <input
          type="password"
          autoFocus
          aria-label={t("lockPassword")}
          value={password}
          disabled={busy}
          onChange={(event) => setPassword(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && password && !busy) {
              void run(() => invoke("lock_unlock", { password }));
            }
          }}
        />
        <div className="lock-gate-actions">
          <button
            type="button"
            className="strong"
            disabled={busy || !password}
            onClick={() => void run(() => invoke("lock_unlock", { password }))}
          >
            {busy ? t("busy") : t("lockOpen")}
          </button>
        </div>
        <button
          type="button"
          className="mild lock-gate-forgot"
          disabled={busy}
          onClick={() => setRecover((on) => !on)}
        >
          {t("lockForgotUnlock")}
        </button>
        {recover && (
          <div className="lock-gate-recover">
            <p>{t("lockForgotWhy")}</p>
            <button
              type="button"
              className="strong"
              disabled={busy || !password}
              onClick={() => void run(() => invoke("lock_disable", { password }))}
            >
              {busy ? t("busy") : t("lockTurnOff")}
            </button>
          </div>
        )}
        {trouble && <div className="alarm">{trouble}</div>}
      </div>
    </div>
  );
}
