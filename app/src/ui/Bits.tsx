import { Children, cloneElement, isValidElement, type ReactNode } from "react";
import { t } from "../locales";

function failCode(why: unknown): string {
  if (typeof why === "string") {
    return why;
  }
  if (why instanceof Error) {
    return why.message;
  }
  if (why && typeof why === "object") {
    const one = why as { message?: unknown; error?: unknown };
    if (typeof one.message === "string") {
      return one.message;
    }
    if (typeof one.error === "string") {
      return one.error;
    }
  }
  return String(why);
}

const FAIL_NEEDLES: [string, "failNotBackup" | "failBusy" | "failLocked" | "failNewer"][] = [
  ["not a copanda backup", "failNotBackup"],
  ["already being written", "failBusy"],
  ["already being brought", "failBusy"],
  ["database is locked", "failLocked"],
  ["disk i/o", "failLocked"],
  ["stayed locked", "failLocked"],
  ["from the future", "failNewer"],
  ["backup is at format", "failNewer"],
  ["database is at version", "failNewer"],
];

export function failSaid(why: unknown): string {
  const raw = failCode(why).replace(/^Error:\s*/i, "").trim().toLowerCase();
  for (const [needle, key] of FAIL_NEEDLES) {
    if (raw.includes(needle)) {
      return t(key);
    }
  }
  return t("inTheLog");
}

export function wentWrong(
  key: "failedLook" | "failedOut" | "failedIn" | "failedCross" | "failedDrop" | "failedEmpty",
  why: unknown,
): string {
  console.error(key, why);
  return `${t(key)} · ${failSaid(why)}`;
}

export function asProse(parts: string[]): string {
  return parts
    .map((one) => one.trim())
    .filter((one) => one.length > 0)
    .map((one) => (/[.!?。！？：:]$/.test(one) ? one : `${one}.`))
    .join(" ");
}

export function Band({ says }: { says: string }) {
  return <div className="band">{says}</div>;
}

export function Line({
  says,
  why,
  more,
  stacked,
  children,
}: {
  says: string;
  why?: ReactNode;
  more?: ReactNode;
  stacked?: boolean;
  children?: ReactNode;
}) {
  const named = `why-${says.replace(/\W+/g, "-").toLowerCase()}`;
  return (
    <div className={stacked ? "line stacked" : "line"}>
      <div className="what">
        <b>{says}</b>
        {why && <span id={named}>{why}</span>}
        {more}
      </div>
      <div className="does">
        {children && <Told named={why ? named : undefined}>{children}</Told>}
      </div>
    </div>
  );
}

function Told({ named, children }: { named?: string; children: ReactNode }) {
  if (!named) return <>{children}</>;
  return (
    <>
      {Children.map(children, (one) =>
        isValidElement<{ "aria-describedby"?: string }>(one)
          ? cloneElement(one, { "aria-describedby": named })
          : one,
      )}
    </>
  );
}

export function Knob({
  on,
  says,
  asleep,
  onPress,
}: {
  on: boolean;
  says: string;
  asleep?: boolean;
  onPress: () => void;
}) {
  return (
    <button
      type="button"
      className="knob"
      role="switch"
      aria-checked={on}
      aria-label={says}
      disabled={asleep}
      onClick={onPress}
    />
  );
}
