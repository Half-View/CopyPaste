import { describe, expect, it } from "vitest";
import { adopt, t } from "../locales";
import { asProse, failSaid, wentWrong } from "../ui/Bits";

describe("asProse", () => {
  it("closes every sentence, since loose ones read glued together", () => {
    expect(asProse(["una cosa", "otra cosa"])).toBe("una cosa. otra cosa.");
  });

  it("does not double the full stop of a sentence that already has one", () => {
    expect(asProse(["ya termina.", "y esta no"])).toBe("ya termina. y esta no.");
  });

  it("respects colons and closing marks", () => {
    expect(asProse(["mira esto:", "¿seguro?", "¡claro!"])).toBe("mira esto: ¿seguro? ¡claro!");
  });

  it("drops what is empty instead of leaving a stray full stop", () => {
    expect(asProse(["", "   ", "solo esto"])).toBe("solo esto.");
    expect(asProse([])).toBe("");
  });

  it("leaves the CopyPaste 2 summary as one paragraph with full stops", () => {
    const said = asProse([
      t("formerKeeps"),
      t("formerLosesPlain"),
      t("formerKeepsSecrets"),
      t("formerPanelRests"),
      t("formerStays"),
    ]);
    expect(said.endsWith(".")).toBe(true);
    expect(said).toContain("la pegaste. El resto");
    expect(said).toContain("ya no los tiene. La 2");
    expect(said).toContain("cruza igual. El panel");
  });
});

describe("failSaid", () => {
  it("maps known backup failures instead of only pointing at the log", () => {
    adopt("zh");
    expect(failSaid("the file is not a CoPanda backup")).toBe(t("failNotBackup"));
    expect(failSaid("database is locked")).toBe(t("failLocked"));
    expect(wentWrong("failedIn", "the history is already being written to")).toContain(
      t("failBusy"),
    );
  });

  it("falls back to the log line when the reason is unknown", () => {
    adopt("en");
    expect(failSaid("something odd")).toBe(t("inTheLog"));
  });
});
