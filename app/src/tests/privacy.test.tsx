import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { adopt, lockSaid } from "../locales";
import Privacy from "../ui/Privacy";

describe("lockSaid", () => {
  afterEach(() => adopt("es"));

  it("maps known lock codes in every language", () => {
    for (const locale of ["es", "en", "zh"] as const) {
      adopt(locale);
      expect(lockSaid("lock-bad-password").length).toBeGreaterThan(0);
      expect(lockSaid("lock-need-unlock").length).toBeGreaterThan(0);
      expect(lockSaid("lock-same-passwords")).not.toBe(lockSaid("nope"));
      expect(lockSaid("mystery")).toBe(lockSaid("lock-unknown-code"));
    }
  });

  it("reads the code out of a Tauri-shaped error object", () => {
    adopt("zh");
    expect(lockSaid({ message: "lock-bad-password" })).toBe("密码不正确");
    expect(lockSaid(new Error("lock-file"))).toBe("无法保存面板锁定");
  });
});

describe("Privacy", () => {
  beforeEach(() => {
    adopt("es");
  });

  afterEach(() => {
    cleanup();
  });

  it("asks for both passwords before turning the lock on", async () => {
    const who = userEvent.setup();
    render(<Privacy />);
    expect(await screen.findByRole("heading", { level: 1 })).toHaveTextContent("Privacidad");
    await who.click(screen.getByRole("switch", { name: "Pedir contraseña" }));
    expect(await screen.findByText("Escribe la de desbloqueo y la de recuperación")).toBeDefined();
    expect(
      vi.mocked(invoke).mock.calls.some(([what]) => what === "lock_enable"),
    ).toBe(false);
  });

  it("turns the lock on when both passwords are filled", async () => {
    const who = userEvent.setup();
    render(<Privacy />);
    await screen.findByRole("heading", { level: 1 });
    await who.type(screen.getByLabelText("Contraseña de desbloqueo"), "unlock-one");
    await who.type(screen.getByLabelText("Contraseña de recuperación"), "recover-one");
    await who.click(screen.getByRole("switch", { name: "Pedir contraseña" }));
    await waitFor(() =>
      expect(vi.mocked(invoke)).toHaveBeenCalledWith(
        "lock_enable",
        expect.objectContaining({
          unlock: "unlock-one",
          recovery: "recover-one",
          idleMinutes: 15,
        }),
      ),
    );
  });

  it("refreshes when the OS seal event arrives", async () => {
    let onSealed: (() => void) | undefined;
    vi.mocked(listen).mockImplementation((name, handler) => {
      if (name === "lock-sealed") {
        onSealed = () => handler({ event: "lock-sealed", id: 0, payload: undefined });
      }
      return Promise.resolve(() => {});
    });
    vi.mocked(invoke).mockImplementation((what: string) => {
      if (what === "lock_status") {
        return Promise.resolve({ enabled: true, unlocked: true, idleMinutes: 15 });
      }
      return Promise.reject(new Error(`sin simular: ${what}`));
    });

    render(<Privacy />);
    await screen.findByRole("heading", { level: 1 });
    expect(screen.queryByRole("button", { name: "Desbloquear" })).toBeNull();
    const before = vi.mocked(invoke).mock.calls.filter(([what]) => what === "lock_status").length;
    expect(onSealed).toBeDefined();
    onSealed?.();
    await waitFor(() =>
      expect(
        vi.mocked(invoke).mock.calls.filter(([what]) => what === "lock_status").length,
      ).toBeGreaterThan(before),
    );
  });
});
