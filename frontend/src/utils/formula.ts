export const ELEMENT_LIST = [
  "C",
  "H",
  "O",
  "N",
  "F",
  "Si",
  "P",
  "S",
  "Cl",
  "Br",
  "I",
] as const;

export type ElementSymbol = (typeof ELEMENT_LIST)[number];

export interface Formula {
  c: number;
  h: number;
  o: number;
  n: number;
  f: number;
  si: number;
  p: number;
  s: number;
  cl: number;
  br: number;
  i: number;
}

export type FormulaKey = keyof Formula;

export function emptyFormula(): Formula {
  return {
    c: 0,
    h: 0,
    o: 0,
    n: 0,
    f: 0,
    si: 0,
    p: 0,
    s: 0,
    cl: 0,
    br: 0,
    i: 0,
  };
}

export function isZeroFormula(f: Formula | null | undefined): boolean {
  if (!f) return true;
  return (
    f.c === 0 &&
    f.h === 0 &&
    f.o === 0 &&
    f.n === 0 &&
    f.f === 0 &&
    f.si === 0 &&
    f.p === 0 &&
    f.s === 0 &&
    f.cl === 0 &&
    f.br === 0 &&
    f.i === 0
  );
}

export function formatFormulaParts(
  f: Formula | null | undefined
): Array<{ symbol: ElementSymbol; count: number }> {
  if (!f) return [];
  const parts: Array<{ symbol: ElementSymbol; count: number }> = [];
  for (const sym of ELEMENT_LIST) {
    const key = sym.toLowerCase() as FormulaKey;
    const count = f[key] ?? 0;
    if (count > 0) {
      parts.push({ symbol: sym, count });
    }
  }
  return parts;
}

export function formulaToPlainText(f: Formula | null | undefined): string {
  return formatFormulaParts(f)
    .map((p) => (p.count > 1 ? `${p.symbol}${p.count}` : p.symbol))
    .join("");
}

/**
 * Computes degree of unsaturation (DBE / Ω).
 * Returns null if the formula is empty/zero or has no carbon.
 */
export function calcDBE(f: Formula | null | undefined): number | null {
  if (!f || isZeroFormula(f) || f.c <= 0) return null;
  const halogens = f.f + f.cl + f.br + f.i;
  const dbe = f.c - (f.h + halogens) / 2 + (f.n + f.p) / 2 + 1;
  return Number.isFinite(dbe) ? dbe : null;
}

/**
 * Client-side molecular formula parser matching backend rules.
 */
export function parseFormula(
  input: string
): { formula: Formula; error: null } | { formula: null; error: string } {
  const cleaned = input.replace(/\s+/g, "");
  if (!cleaned) {
    return { formula: null, error: "请输入分子式" };
  }
  if (!/^[\x00-\x7F]+$/.test(cleaned)) {
    return { formula: null, error: "分子式仅支持英文字母和数字" };
  }

  const hasUpper = /[A-Z]/.test(cleaned);
  const formula = emptyFormula();
  let idx = 0;

  while (idx < cleaned.length) {
    let key: FormulaKey | null = null;
    if (hasUpper) {
      if (!/[A-Z]/.test(cleaned[idx])) {
        return {
          formula: null,
          error: `无法解析位置 ${idx + 1}: "${cleaned.slice(idx)}"`,
        };
      }
      if (idx + 1 < cleaned.length && /[a-z]/.test(cleaned[idx + 1])) {
        const two = cleaned.slice(idx, idx + 2);
        if (two === "Si" || two === "Cl" || two === "Br") {
          key = two.toLowerCase() as FormulaKey;
          idx += 2;
        } else {
          return { formula: null, error: `不支持的元素: ${two}` };
        }
      } else {
        const one = cleaned[idx];
        if ("CHONFPSI".includes(one)) {
          key = one.toLowerCase() as FormulaKey;
          idx += 1;
        } else {
          return { formula: null, error: `不支持的元素: ${one}` };
        }
      }
    } else {
      if (!/[a-z]/.test(cleaned[idx])) {
        return {
          formula: null,
          error: `无法解析位置 ${idx + 1}: "${cleaned.slice(idx)}"`,
        };
      }
      const two = cleaned.slice(idx, idx + 2);
      if (two === "si" || two === "cl" || two === "br") {
        key = two as FormulaKey;
        idx += 2;
      } else {
        const one = cleaned[idx];
        if ("chonfpsi".includes(one)) {
          key = one as FormulaKey;
          idx += 1;
        } else {
          return { formula: null, error: `不支持的元素: ${one}` };
        }
      }
    }

    const start = idx;
    while (idx < cleaned.length && /[0-9]/.test(cleaned[idx])) {
      idx += 1;
    }
    const count =
      start === idx ? 1 : Number.parseInt(cleaned.slice(start, idx), 10);
    if (!Number.isFinite(count) || count < 0) {
      return { formula: null, error: `元素 ${key} 数量无效` };
    }
    formula[key] += count;
  }

  return { formula, error: null };
}

export function imageUrl(filename: string): string {
  return `/images/${encodeURIComponent(filename)}`;
}

/**
 * Parses peak input like "72" or "70-75" or "70~75".
 */
export function parsePeakRange(
  input: string
):
  | { min: number; max: number; error: null }
  | { min: null; max: null; error: string | null } {
  const trimmed = input.trim();
  if (!trimmed) {
    return { min: null, max: null, error: null };
  }
  const single = /^\d+(?:\.\d+)?$/.exec(trimmed);
  if (single) {
    const val = Number.parseFloat(trimmed);
    return { min: val, max: val, error: null };
  }
  const range = /^(\d+(?:\.\d+)?)\s*[-~～]\s*(\d+(?:\.\d+)?)$/.exec(trimmed);
  if (range) {
    const a = Number.parseFloat(range[1]);
    const b = Number.parseFloat(range[2]);
    if (a > b) {
      return { min: null, max: null, error: "离子峰下界不能大于上界" };
    }
    return { min: a, max: b, error: null };
  }
  return { min: null, max: null, error: "请输入数字或区间，如 72 或 70-75" };
}
