import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { useKept, useTrouble, useWaiting } from "./core";
import { fill, panelTroubleSaid, t } from "./locales";
import About from "./ui/About";
import Appearance from "./ui/Appearance";
import Backup from "./ui/Backup";
import Chrome from "./ui/Chrome";
import General from "./ui/General";
import History from "./ui/History";
import { Brush, Clock, Gear, Info, Key, Vault } from "./ui/Icons";
import Keys from "./ui/Keys";
import LockGate, { type LockStatus } from "./ui/LockGate";
import Privacy from "./ui/Privacy";

const WHERE = [
  { key: "general", says: "railGeneral", icon: Gear },
  { key: "look", says: "railLook", icon: Brush },
  { key: "keys", says: "railKeys", icon: Key },
  { key: "history", says: "railHistory", icon: Clock },
  { key: "privacy", says: "railPrivacy", icon: Key },
  { key: "backup", says: "railBackup", icon: Vault },
] as const;

type Where = (typeof WHERE)[number]["key"] | "about";

export function landing(hash: string): Where {
  const asked = hash.replace(/^#/, "");
  return WHERE.some((one) => one.key === asked) || asked === "about" ? (asked as Where) : "general";
}

export default function App() {
  const [where, setWhere] = useState<Where>(() => landing(window.location.hash));
  const { kept, trouble, change, look } = useKept();
  const panelTrouble = useTrouble();
  const waiting = useWaiting();
  const [lock, setLock] = useState<LockStatus | null>(null);
  const [lockReady, setLockReady] = useState(false);

  const refreshLock = useCallback(async () => {
    try {
      setLock(await invoke<LockStatus>("lock_status"));
    } catch {
      setLock(null);
    } finally {
      setLockReady(true);
    }
  }, []);

  useEffect(() => {
    void refreshLock();
  }, [refreshLock]);

  useEffect(() => {
    const heard = listen("lock-sealed", () => {
      void refreshLock();
    });
    return () => {
      void heard.then((drop) => drop());
    };
  }, [refreshLock]);

  // Pick up panel unlock/seal via lock.sealed without a cross-process event.
  useEffect(() => {
    const tick = window.setInterval(() => {
      void refreshLock();
    }, 2000);
    const onFocus = () => {
      void refreshLock();
    };
    window.addEventListener("focus", onFocus);
    document.addEventListener("visibilitychange", onFocus);
    return () => {
      window.clearInterval(tick);
      window.removeEventListener("focus", onFocus);
      document.removeEventListener("visibilitychange", onFocus);
    };
  }, [refreshLock]);

  useEffect(() => {
    const asked = listen<string>("rail", (event) => {
      if (WHERE.some((one) => one.key === event.payload) || event.payload === "about") {
        setWhere(event.payload as Where);
      }
    });
    return () => {
      void asked.then((drop) => drop());
    };
  }, []);

  const locked = !!lock?.enabled && !lock.unlocked;

  return (
    <>
      <Chrome />
      {!lockReady ? (
        <div className="lock-gate" />
      ) : locked ? (
        <LockGate onOpened={setLock} />
      ) : (
        <div className="shell">
          <nav className="rail" aria-label={t("railSections")}>
            {WHERE.map((one) => {
              const Icon = one.icon;
              return (
                <button
                  key={one.key}
                  type="button"
                  aria-current={where === one.key}
                  onClick={() => setWhere(one.key)}
                >
                  <Icon />
                  {t(one.says)}
                </button>
              );
            })}
            <span className="spacer" />
            {waiting && where !== "about" && (
              <button
                type="button"
                className="waiting"
                aria-label={`${t("railAbout")} · ${t("updateWaiting")}`}
                onClick={() => setWhere("about")}
              >
                <i />
                {fill("updateGoTo", waiting)}
              </button>
            )}
            <button type="button" aria-current={where === "about"} onClick={() => setWhere("about")}>
              <Info />
              {t("railAbout")}
            </button>
          </nav>

          <main className="pane">
            {panelTrouble && <p className="alarm">{panelTroubleSaid(panelTrouble)}</p>}
            {trouble && (
              <p className="alarm">
                {trouble}
                <button type="button" className="mild" onClick={look}>
                  {t("tryAgain")}
                </button>
              </p>
            )}
            {kept && where === "general" && <General kept={kept} change={change} />}
            {kept && where === "look" && <Appearance kept={kept} change={change} />}
            {kept && where === "keys" && <Keys kept={kept} change={change} />}
            {kept && where === "history" && <History kept={kept} change={change} />}
            {where === "privacy" && <Privacy onLockChange={setLock} />}
            {where === "backup" && <Backup />}
            {where === "about" && <About />}
          </main>
        </div>
      )}
    </>
  );
}
