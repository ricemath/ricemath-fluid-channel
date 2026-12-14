import { readFileSync } from "node:fs";

/** One `R` line of the results file (f64 only). */
export interface ResultLine {
  id: number;
  where: string;
  args: number[];
  out: number[];
  status: number;
  field: string;
}

const view = new DataView(new ArrayBuffer(8));

/** Turns 16 hex digits (little-endian bit pattern as written by the producer) into a double. */
export function fromBits(text: string): number {
  if (!/^[0-9a-f]{16}$/u.test(text)) {
    throw new Error(`bad bit pattern: ${text}`);
  }
  view.setBigUint64(0, BigInt(`0x${text}`), true);
  return view.getFloat64(0, true);
}

/** Reads a comma list of bit patterns; a `-` field is none. */
export function bitList(text: string): number[] {
  return text === "-" ? [] : text.split(",").map(fromBits);
}

/** Reads the `R` lines of precision f64. */
export function readResults(path: string): ResultLine[] {
  const lines: ResultLine[] = [];
  for (const line of readFileSync(path, "utf8").split("\n")) {
    if (!line.startsWith("R\t")) {
      continue;
    }
    const f = line.split("\t");
    if (f.length !== 8) {
      throw new Error(`bad R line: ${line}`);
    }
    const [, precision, id, where, args, out, status, field] = f as [
      string,
      string,
      string,
      string,
      string,
      string,
      string,
      string,
    ];
    if (precision !== "f64") {
      continue;
    }
    lines.push({
      id: Number(id),
      where,
      args: bitList(args),
      out: bitList(out),
      status: Number(status),
      field,
    });
  }
  return lines;
}

/** Reads a fixture file: `#` lines skipped, tab fields; returns the rows under the header. */
export function readFixture(path: string): Record<string, string>[] {
  const rows = readFileSync(path, "utf8")
    .split("\n")
    .filter((l) => l !== "" && !l.startsWith("#"))
    .map((l) => l.split("\t"));
  const header = rows.shift() ?? [];
  return rows.map((r) => Object.fromEntries(header.map((h, i) => [h, r[i] ?? ""])));
}
