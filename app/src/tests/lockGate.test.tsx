import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { adopt } from "../locales";
import LockGate from "../ui/LockGate";

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: vi.fn(() => ({
    close: vi.fn(() => Promise.resolve()),
  })),
}));

describe("LockGate", () => {
  beforeEach(() => {
    adopt("es");
    vi.mocked(invoke).mockImplementation((what: string) => {
      if (what === "lock_unlock" || what === "lock_disable") {
        return Promise.resolve({ enabled: what === "lock_unlock", unlocked: true, idleMinutes: 15 });
      }
      return Promise.reject(new Error(`sin simular: ${what}`));
    });
  });

  afterEach(() => {
    cleanup();
  });

  it("unlocks with the password", async () => {
    const who = userEvent.setup();
    const opened = vi.fn();
    render(<LockGate onOpened={opened} />);
    await who.type(screen.getByLabelText("Contraseña actual"), "unlock-one");
    await who.click(screen.getByRole("button", { name: "Desbloquear" }));
    await waitFor(() =>
      expect(vi.mocked(invoke)).toHaveBeenCalledWith("lock_unlock", { password: "unlock-one" }),
    );
    expect(opened).toHaveBeenCalledWith(
      expect.objectContaining({ unlocked: true }),
    );
  });

  it("can turn the lock off after forgetting the unlock password", async () => {
    const who = userEvent.setup();
    const opened = vi.fn();
    render(<LockGate onOpened={opened} />);
    await who.type(screen.getByLabelText("Contraseña actual"), "recover-one");
    await who.click(screen.getByRole("button", { name: "¿Olvidaste la de desbloqueo?" }));
    await who.click(screen.getByRole("button", { name: "Quitar el bloqueo" }));
    await waitFor(() =>
      expect(vi.mocked(invoke)).toHaveBeenCalledWith("lock_disable", { password: "recover-one" }),
    );
    expect(opened).toHaveBeenCalled();
  });

  it("closes the settings window on Escape", async () => {
    const who = userEvent.setup();
    const opened = vi.fn();
    render(<LockGate onOpened={opened} />);
    await who.keyboard("{Escape}");
    expect(vi.mocked(getCurrentWindow).mock.results[0]?.value.close).toHaveBeenCalled();
  });
});
