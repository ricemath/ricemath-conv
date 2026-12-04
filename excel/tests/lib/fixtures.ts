import { readFile, readdir } from "node:fs/promises";
export async function fields(path: string | URL): Promise<string[][]> {
  const lines = (await readFile(path, "utf8")).trim().split("\n");
  return lines.filter((s) => !s.startsWith("#")).map((s) => s.split("\t"));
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
  const directories = ["fixtures/", "data/"];
  const paths = await Promise.all(
    directories.map(async (d) =>
      (await readdir(new URL(d, root)))
        .filter((f) => f.endsWith(".tsv"))
        .map((f) => new URL(d + f, root)),
    ),
  );
  const rows = await Promise.all(paths.flat().map(fields));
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
  const args = keys.map((key) => {
    if (!slices.includes(key)) return Number(packed[scalar++]);
    const length =
      slice < slices.length - 1 ? Number(packed[scalarCount + slice]) : packed.length - offset;
    slice++;
    const values = packed.slice(offset, offset + length);
    offset += length;
    return [values.slice(0, 2), values.slice(2)];
  });
  if (keys.includes("cols")) args.splice(1, 2, [[Number(args[1]), Number(args[2])]]);
  return args;
}
export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

/** Native success cannot replay when an integer input or returned count exceeds wasm32. */
export function exceedsWasmSize(
  keys: string[],
  packed: number[],
  result: number[],
  status: string,
): boolean {
  if (status !== "0") return false;
  const slices = ["x", "y", "k", "lens", "nsr"];
  const scalars = keys.filter((key) => !slices.includes(key));
  const sizes = ["nx", "nk", "ny", "block", "rows", "cols", "k_rows", "iterations"];
  if (scalars.some((key, i) => sizes.includes(key) && Number(packed[i]) > 4294967295)) return true;
  if (keys.includes("lens")) {
    const lens = inputs(keys, packed)[keys.indexOf("lens")];
    if (Array.isArray(lens) && lens.flat().some((n) => n > 4294967295)) return true;
  }
  return keys.every((key) => !slices.includes(key)) && result.some((n) => n > 4294967295);
}
