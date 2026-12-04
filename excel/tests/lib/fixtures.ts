import { readFile, readdir } from "node:fs/promises";

export async function fields(path: string | URL): Promise<string[][]> {
  return (await readFile(path, "utf8"))
    .trim()
    .split("\n")
    .filter((s) => !s.startsWith("#"))
    .map((s) => s.split("\t"));
}
export function numbers(field: string): number[] {
  if (field === "-") return [];
  const view = new DataView(new ArrayBuffer(8));
  return field.split(",").map((hex) => {
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export async function fixtureKeys(): Promise<Set<string>> {
  const root = new URL("../../../tests/", import.meta.url);
  const files = [
    "fixtures/exact.tsv",
    "fixtures/values.tsv",
    "fixtures/values_f32.tsv",
    ...(await readdir(new URL("data/", root)))
      .filter((f) => f.endsWith(".tsv"))
      .map((f) => `data/${f}`),
  ];
  const rows = await Promise.all(files.map((f) => fields(new URL(f, root))));
  return new Set(
    rows.flatMap((file) => file.slice(1).map((row) => `${String(row[0])}:${String(row[1])}`)),
  );
}
export function inputs(keys: string[], packed: number[]): (number | number[][])[] {
  const slices = keys.filter((k) => ["x", "y", "k", "lens", "nsr"].includes(k));
  const scalarCount = keys.length - slices.length;
  let scalar = 0;
  let offset = scalarCount + Math.max(0, slices.length - 1);
  let slice = 0;
  return keys.map((key) => {
    if (!slices.includes(key)) return Number(packed[scalar++]);
    const length =
      slice < slices.length - 1 ? Number(packed[scalarCount + slice]) : packed.length - offset;
    slice++;
    const values = packed.slice(offset, offset + length).map((n) => [n]);
    offset += length;
    return values;
  });
}
