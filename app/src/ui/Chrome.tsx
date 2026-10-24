import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef, useState } from "react";
import { onMac } from "../core";
import { t } from "../locales";

export default function Chrome({ knobs = true }: { knobs?: boolean }) {
  const held = useRef<ReturnType<typeof getCurrentWindow>>(null);
  held.current ??= getCurrentWindow();
  const win = held.current;
  const mac = onMac();
  const drawn = knobs && !mac;
  const [wide, setWide] = useState(false);

  useEffect(() => {
    if (!drawn) {
      return;
    }
    let stop = () => {};
    void win.isMaximized().then(setWide);
    void win
      .onResized(() => {
        void win.isMaximized().then(setWide);
      })
      .then((off) => {
        stop = off;
      });
    return () => stop();
  }, [drawn, win]);

  return (
    <div className={`chrome${mac ? " mac" : ""}${knobs ? "" : " bare"}`} data-tauri-drag-region>
      <span className="chrome-who" data-tauri-drag-region>
        CoPanda
      </span>
      {drawn && (
        <div className="chrome-does">
          <button
            type="button"
            className="chrome-knob"
            aria-label={t("chromeMinimise")}
            onClick={() => {
              void win.minimize();
            }}
          >
            <svg viewBox="0 0 10 10" aria-hidden="true">
              <path d="M2.4 5h5.2" />
            </svg>
          </button>
          <button
            type="button"
            className="chrome-knob"
            aria-label={wide ? t("chromeRestore") : t("chromeMaximise")}
            onClick={() => {
              void win.toggleMaximize();
            }}
          >
            {wide ? (
              <svg viewBox="0 0 10 10" aria-hidden="true">
                <path d="M3.2 3.8h3.8v3.8H3.2z" />
                <path d="M4.2 3.8V2.4h3.8v3.8H6.6" />
              </svg>
            ) : (
              <svg viewBox="0 0 10 10" aria-hidden="true">
                <path d="M2.4 2.4h5.2v5.2H2.4z" />
              </svg>
            )}
          </button>
          <button
            type="button"
            className="chrome-knob shut"
            aria-label={t("chromeClose")}
            onClick={() => {
              void win.close();
            }}
          >
            <svg viewBox="0 0 10 10" aria-hidden="true">
              <path d="M3.1 3.1l3.8 3.8M6.9 3.1L3.1 6.9" />
            </svg>
          </button>
        </div>
      )}
    </div>
  );
}
