import { readFileSync } from "node:fs";

// Number forms have no custom functions: Office cells cannot carry bigint ratios
// or select a distinct single precision cell type. Check only inventory names.
const inventory = readFileSync(new URL("../../../docs/number-forms.tsv", import.meta.url), "utf8")
  .trimEnd()
  .split("\n")
  .slice(1)
  .map((line) => line.split("\t"));

export function numberFormBase(member: string): string | undefined {
  const match = /^(.*)(F32|Ratio|I64)$/.exec(member);
  if (!match) return undefined;
  const column = match[2] === "F32" ? 3 : match[2] === "Ratio" ? 5 : 6;
  const row = inventory.find(
    (r) => r[1]?.replace(/_([a-z0-9])/g, (_, c: string) => c.toUpperCase()) === match[1],
  );
  return row && row[column] !== "-" ? match[1] : undefined;
}
