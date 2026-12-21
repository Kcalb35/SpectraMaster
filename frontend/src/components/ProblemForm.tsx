import { useRef, useState } from "react";
import { uploadImages, type ProblemInput } from "../api/client";
import {
  ELEMENT_LIST,
  calcDBE,
  emptyFormula,
  formulaToPlainText,
  imageUrl,
  parseFormula,
  type Formula,
  type FormulaKey,
} from "../utils/formula";
import { FormulaDisplay } from "./FormulaDisplay";

interface ProblemFormProps {
  initial?: ProblemInput;
  submitLabel: string;
  onSubmit: (input: ProblemInput) => Promise<void>;
  onCancel: () => void;
}

export function ProblemForm({
  initial,
  submitLabel,
  onSubmit,
  onCancel,
}: ProblemFormProps) {
  const [hasNmr, setHasNmr] = useState(initial?.has_nmr ?? true);
  const [hasMass, setHasMass] = useState(initial?.has_mass ?? false);
  const [formula, setFormula] = useState<Formula>(
    initial?.formula ?? emptyFormula()
  );
  const [formulaInput, setFormulaInput] = useState(
    initial?.formula ? formulaToPlainText(initial.formula) : ""
  );
  const [formulaError, setFormulaError] = useState<string | null>(null);
  const [ionPeak, setIonPeak] = useState<string>(
    initial?.ion_peak !== null && initial?.ion_peak !== undefined
      ? String(initial.ion_peak)
      : "0"
  );
  const [problemDesc, setProblemDesc] = useState(initial?.problem_desc ?? "");
  const [answerDesc, setAnswerDesc] = useState(initial?.answer_desc ?? "");
  const [problemPics, setProblemPics] = useState<string[]>(
    initial?.problem_pics ?? []
  );
  const [answerPics, setAnswerPics] = useState<string[]>(
    initial?.answer_pics ?? []
  );
  const [uploading, setUploading] = useState<"problem" | "answer" | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleFormulaInputChange = (val: string) => {
    setFormulaInput(val);
    const trimmed = val.trim();
    if (!trimmed) {
      setFormulaError(null);
      setFormula(emptyFormula());
      return;
    }
    const parsed = parseFormula(trimmed);
    if (parsed.error !== null) {
      setFormulaError(parsed.error);
    } else {
      setFormulaError(null);
      setFormula(parsed.formula);
    }
  };

  const handleAtomChange = (key: FormulaKey, raw: string) => {
    const n = raw === "" ? 0 : Number.parseInt(raw, 10);
    const nextVal = Number.isFinite(n) && n >= 0 ? n : 0;
    const next = { ...formula, [key]: nextVal };
    setFormula(next);
    setFormulaInput(formulaToPlainText(next));
    setFormulaError(null);
  };

  const handleFiles = async (kind: "problem" | "answer", files: File[]) => {
    const imageFiles = files.filter((f) => f.type.startsWith("image/"));
    if (imageFiles.length === 0) return;
    setError(null);
    setUploading(kind);
    try {
      const uploaded = await uploadImages(imageFiles);
      const names = uploaded.map((u) => u.filename);
      if (kind === "problem") {
        setProblemPics((prev) => [...prev, ...names]);
      } else {
        setAnswerPics((prev) => [...prev, ...names]);
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : "图片上传失败");
    } finally {
      setUploading(null);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    if (!hasNmr && !hasMass) {
      setError("请至少勾选核磁 (NMR) 或质谱 (MS) 之一");
      return;
    }
    if (hasNmr && formulaError) {
      setError(`分子式有误：${formulaError}`);
      return;
    }
    if (!problemDesc.trim()) {
      setError("请填写题目描述");
      return;
    }
    if (!answerDesc.trim()) {
      setError("请填写题目解析");
      return;
    }

    let parsedPeak: number | null = null;
    if (hasMass) {
      const val = Number.parseFloat(ionPeak);
      if (!Number.isFinite(val) || val < 0) {
        setError("分子离子峰请输入非负数（无峰填 0）");
        return;
      }
      parsedPeak = val;
    }

    setSubmitting(true);
    try {
      await onSubmit({
        has_nmr: hasNmr,
        has_mass: hasMass,
        ion_peak: parsedPeak,
        formula: hasNmr ? formula : null,
        problem_desc: problemDesc.trim(),
        answer_desc: answerDesc.trim(),
        problem_pics: problemPics,
        answer_pics: answerPics,
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : "保存失败");
    } finally {
      setSubmitting(false);
    }
  };

  const dbe = hasNmr ? calcDBE(formula) : null;

  return (
    <form onSubmit={handleSubmit} className="space-y-6">
      {error && (
        <div className="rounded border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700">
          {error}
        </div>
      )}

      {/* Type toggles */}
      <div className="flex flex-wrap items-center gap-6 border-b border-zinc-200 pb-4">
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            checked={hasNmr}
            onChange={(e) => setHasNmr(e.target.checked)}
            className="h-4 w-4 accent-zinc-900"
          />
          <span>包含核磁 (NMR)</span>
        </label>
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            checked={hasMass}
            onChange={(e) => setHasMass(e.target.checked)}
            className="h-4 w-4 accent-zinc-900"
          />
          <span>包含质谱 (MS)</span>
        </label>
      </div>

      {/* NMR fields */}
      {hasNmr && (
        <section className="space-y-3 rounded border border-zinc-200 bg-zinc-50/60 p-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h3 className="text-sm font-medium text-zinc-900">核磁分子式</h3>
            <button
              type="button"
              onClick={() => {
                setFormula(emptyFormula());
                setFormulaInput("");
                setFormulaError(null);
              }}
              className="text-xs text-zinc-500 underline underline-offset-2 hover:text-zinc-900"
            >
              设为无分子式 (全 0)
            </button>
          </div>
          <div className="flex flex-wrap items-center gap-3">
            <input
              type="text"
              value={formulaInput}
              onChange={(e) => handleFormulaInputChange(e.target.value)}
              placeholder="快速输入，如 C7H14O（可小写）"
              className="w-64 rounded border border-zinc-300 bg-white px-3 py-1.5 text-sm outline-none focus:border-zinc-500"
            />
            <div className="text-sm text-zinc-600">
              预览：<FormulaDisplay formula={formula} />
              {dbe !== null && (
                <span className="ml-2 tabular-nums text-xs text-zinc-400">
                  Ω = {dbe}
                </span>
              )}
            </div>
          </div>
          {formulaError && (
            <p className="text-xs text-red-700">{formulaError}</p>
          )}
          <div className="grid grid-cols-4 gap-2 sm:grid-cols-6 md:grid-cols-11">
            {ELEMENT_LIST.map((sym) => {
              const key = sym.toLowerCase() as FormulaKey;
              return (
                <label
                  key={sym}
                  className="flex flex-col gap-1 text-xs text-zinc-600"
                >
                  <span className="text-center font-medium">{sym}</span>
                  <input
                    type="number"
                    min={0}
                    value={formula[key]}
                    onChange={(e) => handleAtomChange(key, e.target.value)}
                    className="w-full rounded border border-zinc-300 bg-white px-1 py-1 text-center tabular-nums text-sm text-zinc-900 outline-none focus:border-zinc-500"
                  />
                </label>
              );
            })}
          </div>
        </section>
      )}

      {/* Mass fields */}
      {hasMass && (
        <section className="rounded border border-zinc-200 bg-zinc-50/60 p-4">
          <label className="flex flex-wrap items-center gap-3 text-sm">
            <span className="font-medium text-zinc-900">分子离子峰 m/z</span>
            <input
              type="number"
              step="any"
              min={0}
              value={ionPeak}
              onChange={(e) => setIonPeak(e.target.value)}
              className="w-36 rounded border border-zinc-300 bg-white px-3 py-1.5 tabular-nums text-sm outline-none focus:border-zinc-500"
            />
            <span className="text-xs text-zinc-500">无分子离子峰请填 0</span>
          </label>
        </section>
      )}

      {/* Descriptions */}
      <div className="space-y-4">
        <label className="block space-y-1.5">
          <span className="text-sm font-medium text-zinc-900">题目描述</span>
          <textarea
            rows={4}
            value={problemDesc}
            onChange={(e) => setProblemDesc(e.target.value)}
            placeholder="例如：质谱峰高、氢谱/碳谱提示等"
            className="w-full rounded border border-zinc-300 bg-white px-3 py-2 text-sm leading-relaxed outline-none focus:border-zinc-500"
          />
        </label>

        <label className="block space-y-1.5">
          <span className="text-sm font-medium text-zinc-900">题目解析</span>
          <textarea
            rows={6}
            value={answerDesc}
            onChange={(e) => setAnswerDesc(e.target.value)}
            placeholder="化合物名称及解谱推导过程"
            className="w-full rounded border border-zinc-300 bg-white px-3 py-2 text-sm leading-relaxed outline-none focus:border-zinc-500"
          />
        </label>
      </div>

      {/* Image pickers */}
      <ImageManager
        label="题目图片"
        files={problemPics}
        busy={uploading === "problem"}
        onUpload={(fs) => handleFiles("problem", fs)}
        onChange={setProblemPics}
      />
      <ImageManager
        label="解析图片"
        files={answerPics}
        busy={uploading === "answer"}
        onUpload={(fs) => handleFiles("answer", fs)}
        onChange={setAnswerPics}
      />

      {/* Actions */}
      <div className="flex items-center gap-3 border-t border-zinc-200 pt-4">
        <button
          type="submit"
          disabled={submitting || uploading !== null}
          className="rounded bg-zinc-900 px-5 py-2 text-sm font-medium text-white transition-colors hover:bg-zinc-700 disabled:opacity-50"
        >
          {submitting ? "保存中..." : submitLabel}
        </button>
        <button
          type="button"
          onClick={onCancel}
          className="rounded border border-zinc-300 px-4 py-2 text-sm text-zinc-700 transition-colors hover:bg-zinc-50"
        >
          取消
        </button>
      </div>
    </form>
  );
}

interface ImageManagerProps {
  label: string;
  files: string[];
  busy: boolean;
  onUpload: (files: File[]) => void;
  onChange: (next: string[]) => void;
}

function ImageManager({
  label,
  files,
  busy,
  onUpload,
  onChange,
}: ImageManagerProps) {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const [dragOver, setDragOver] = useState(false);

  const move = (idx: number, delta: number) => {
    const target = idx + delta;
    if (target < 0 || target >= files.length) return;
    const copy = [...files];
    [copy[idx], copy[target]] = [copy[target], copy[idx]];
    onChange(copy);
  };

  const remove = (idx: number) => {
    onChange(files.filter((_, i) => i !== idx));
  };

  const handlePaste = (e: React.ClipboardEvent) => {
    const items = Array.from(e.clipboardData.items);
    const pasted = items
      .filter((it) => it.type.startsWith("image/"))
      .map((it) => it.getAsFile())
      .filter((f): f is File => f !== null);
    if (pasted.length > 0) {
      e.preventDefault();
      onUpload(pasted);
    }
  };

  return (
    <div
      className="space-y-2 rounded border border-zinc-200 p-4 focus:border-zinc-400 focus:outline-none"
      tabIndex={0}
      onPaste={handlePaste}
      onDragOver={(e) => {
        e.preventDefault();
        setDragOver(true);
      }}
      onDragLeave={() => setDragOver(false)}
      onDrop={(e) => {
        e.preventDefault();
        setDragOver(false);
        onUpload(Array.from(e.dataTransfer.files));
      }}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <span className="text-sm font-medium text-zinc-900">{label}</span>
          <span className="ml-2 text-xs text-zinc-400">
            点击选择、拖拽至此，或选中本区域后 Ctrl+V 粘贴截图
          </span>
        </div>
        <button
          type="button"
          disabled={busy}
          onClick={() => inputRef.current?.click()}
          className="rounded border border-zinc-300 bg-white px-3 py-1 text-xs text-zinc-700 hover:bg-zinc-50 disabled:opacity-50"
        >
          {busy ? "上传中..." : "选择图片"}
        </button>
        <input
          ref={inputRef}
          type="file"
          accept="image/png,image/jpeg,image/webp,image/gif"
          multiple
          className="hidden"
          onChange={(e) => {
            if (e.target.files) {
              onUpload(Array.from(e.target.files));
              e.target.value = "";
            }
          }}
        />
      </div>

      {files.length === 0 ? (
        <div
          className={`rounded border border-dashed px-4 py-6 text-center text-xs text-zinc-400 ${
            dragOver ? "border-zinc-900 bg-zinc-100" : "border-zinc-200"
          }`}
        >
          暂无图片
        </div>
      ) : (
        <div className="grid grid-cols-2 gap-3 pt-1 sm:grid-cols-3 md:grid-cols-4">
          {files.map((filename, idx) => (
            <div
              key={`${filename}-${idx}`}
              className="group relative flex flex-col overflow-hidden rounded border border-zinc-200 bg-zinc-50"
            >
              <img
                src={imageUrl(filename)}
                alt={`${label} ${idx + 1}`}
                className="h-28 w-full bg-white object-contain p-1"
              />
              <div className="flex items-center justify-between border-t border-zinc-200 bg-white px-1.5 py-1 text-xs text-zinc-500">
                <div className="flex items-center gap-1">
                  <button
                    type="button"
                    disabled={idx === 0}
                    onClick={() => move(idx, -1)}
                    className="rounded px-1 hover:bg-zinc-100 disabled:opacity-30"
                    title="前移"
                  >
                    ←
                  </button>
                  <button
                    type="button"
                    disabled={idx === files.length - 1}
                    onClick={() => move(idx, 1)}
                    className="rounded px-1 hover:bg-zinc-100 disabled:opacity-30"
                    title="后移"
                  >
                    →
                  </button>
                </div>
                <button
                  type="button"
                  onClick={() => remove(idx)}
                  className="rounded px-1 text-red-700 hover:bg-red-50"
                  title="移除"
                >
                  移除
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
