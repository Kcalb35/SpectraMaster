import {
  formatFormulaParts,
  isZeroFormula,
  type Formula,
} from "../utils/formula";

interface FormulaDisplayProps {
  formula: Formula | null | undefined;
  emptyLabel?: string;
  className?: string;
}

export function FormulaDisplay({
  formula,
  emptyLabel = "无分子式",
  className = "",
}: FormulaDisplayProps) {
  if (!formula || isZeroFormula(formula)) {
    return (
      <span className={`text-zinc-400 italic ${className}`}>{emptyLabel}</span>
    );
  }
  const parts = formatFormulaParts(formula);
  return (
    <span className={`font-medium tracking-tight ${className}`}>
      {parts.map((part) => (
        <span key={part.symbol}>
          {part.symbol}
          {part.count > 1 && <sub className="text-[0.75em]">{part.count}</sub>}
        </span>
      ))}
    </span>
  );
}
