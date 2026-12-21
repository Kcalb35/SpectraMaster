import { useEffect, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import {
  getStats,
  listProblems,
  type ProblemKind,
  type ProblemSummary,
  type SortOrder,
  type Stats,
} from "../api/client";
import { FormulaDisplay } from "../components/FormulaDisplay";
import {
  ELEMENT_LIST,
  calcDBE,
  emptyFormula,
  formulaToPlainText,
  imageUrl,
  parseFormula,
  parsePeakRange,
  type Formula,
  type FormulaKey,
} from "../utils/formula";

const PAGE_SIZE = 20;

const KIND_TABS: Array<{ value: ProblemKind; label: string }> = [
  { value: "all", label: "全部" },
  { value: "nmr", label: "核磁" },
  { value: "mass", label: "质谱" },
  { value: "both", label: "综合" },
];

export function HomePage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const [stats, setStats] = useState<Stats | null>(null);
  const [items, setItems] = useState<ProblemSummary[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // Derived active filter state from URL
  const urlKind = (searchParams.get("kind") as ProblemKind) || "all";
  const urlQ = searchParams.get("q") || "";
  const urlFormula = searchParams.get("formula") || "";
  const urlPeak = searchParams.get("peak") || "";
  const urlSort = (searchParams.get("sort") as SortOrder) || "id_asc";
  const urlPage = Math.max(1, Number.parseInt(searchParams.get("page") || "1", 10) || 1);

  // Local input states synced from URL
  const [qInput, setQInput] = useState(urlQ);
  const [formulaInput, setFormulaInput] = useState(urlFormula);
  const [peakInput, setPeakInput] = useState(urlPeak);
  const [showElements, setShowElements] = useState(false);
  const [elements, setElements] = useState<Formula>(() => {
    if (urlFormula) {
      const parsed = parseFormula(urlFormula);
      if (parsed.formula) return parsed.formula;
    }
    return emptyFormula();
  });

  useEffect(() => {
    setQInput(urlQ);
    setFormulaInput(urlFormula);
    setPeakInput(urlPeak);
    if (urlFormula) {
      const parsed = parseFormula(urlFormula);
      if (parsed.formula) setElements(parsed.formula);
    } else {
      setElements(emptyFormula());
    }
  }, [urlQ, urlFormula, urlPeak]);

  useEffect(() => {
    getStats()
      .then(setStats)
      .catch(() => {});
  }, []);

  useEffect(() => {
    let active = true;
    const peakParsed = parsePeakRange(urlPeak);

    if (peakParsed.error) {
      setError(peakParsed.error);
      setItems([]);
      setTotal(0);
      setLoading(false);
      return;
    }

    setLoading(true);
    setError(null);
    listProblems({
      kind: urlKind,
      q: urlQ,
      formula: urlFormula,
      peak_min: peakParsed.min,
      peak_max: peakParsed.max,
      sort: urlSort,
      page: urlPage,
      page_size: PAGE_SIZE,
    })
      .then((res) => {
        if (!active) return;
        setItems(res.items);
        setTotal(res.total);
      })
      .catch((err) => {
        if (!active) return;
        setError(err instanceof Error ? err.message : "加载题库失败");
        setItems([]);
        setTotal(0);
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [urlKind, urlQ, urlFormula, urlPeak, urlSort, urlPage]);

  const updateParams = (patch: Record<string, string | null>) => {
    const next = new URLSearchParams(searchParams);
    for (const [k, v] of Object.entries(patch)) {
      if (v === null || v === "") {
        next.delete(k);
      } else {
        next.set(k, v);
      }
    }
    if (!("page" in patch)) {
      next.delete("page");
    }
    setSearchParams(next);
  };

  const handleSearchSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const peakParsed = parsePeakRange(peakInput);
    if (peakParsed.error) {
      setError(peakParsed.error);
      return;
    }
    updateParams({
      q: qInput.trim() || null,
      formula: formulaInput.trim() || null,
      peak: peakInput.trim() || null,
    });
  };

  const handleReset = () => {
    setQInput("");
    setFormulaInput("");
    setPeakInput("");
    setElements(emptyFormula());
    setSearchParams({});
  };

  const handleElementChange = (key: FormulaKey, raw: string) => {
    const n = raw === "" ? 0 : Number.parseInt(raw, 10);
    const next = {
      ...elements,
      [key]: Number.isFinite(n) && n >= 0 ? n : 0,
    };
    setElements(next);
    setFormulaInput(formulaToPlainText(next));
  };

  const totalPages = Math.max(1, Math.ceil(total / PAGE_SIZE));
  const hasFilters = Boolean(urlKind !== "all" || urlQ || urlFormula || urlPeak);

  return (
    <div className="space-y-6">
      {/* Filter workspace */}
      <form
        onSubmit={handleSearchSubmit}
        className="space-y-3 rounded border border-zinc-200 bg-zinc-50/70 p-4"
      >
        {/* Top row: kind tabs + sort */}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="inline-flex rounded border border-zinc-200 bg-white p-0.5 text-xs">
            {KIND_TABS.map((tab) => {
              const active = urlKind === tab.value;
              return (
                <button
                  key={tab.value}
                  type="button"
                  onClick={() =>
                    updateParams({
                      kind: tab.value === "all" ? null : tab.value,
                    })
                  }
                  className={`rounded-sm px-3 py-1 transition-colors ${
                    active
                      ? "bg-zinc-900 text-white font-medium"
                      : "text-zinc-600 hover:text-zinc-900"
                  }`}
                >
                  {tab.label}
                </button>
              );
            })}
          </div>

          <div className="flex items-center gap-2 text-xs">
            <span className="text-zinc-500">排序</span>
            <select
              value={urlSort}
              onChange={(e) =>
                updateParams({
                  sort: e.target.value === "id_asc" ? null : e.target.value,
                })
              }
              className="rounded border border-zinc-300 bg-white px-2.5 py-1 text-xs text-zinc-800 outline-none focus:border-zinc-500"
            >
              <option value="id_asc">题号升序</option>
              <option value="id_desc">题号降序</option>
              <option value="carbon_asc">按碳数</option>
              <option value="peak_asc">按离子峰</option>
            </select>
          </div>
        </div>

        {/* Inputs row */}
        <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-12">
          <input
            type="text"
            value={qInput}
            onChange={(e) => setQInput(e.target.value)}
            placeholder="关键词、化合物名或 #题号"
            className="rounded border border-zinc-300 bg-white px-3 py-1.5 text-sm outline-none focus:border-zinc-500 sm:col-span-4"
          />
          <input
            type="text"
            value={formulaInput}
            onChange={(e) => setFormulaInput(e.target.value)}
            placeholder="分子式，如 C7H14O"
            className="rounded border border-zinc-300 bg-white px-3 py-1.5 text-sm outline-none focus:border-zinc-500 sm:col-span-3"
          />
          <input
            type="text"
            value={peakInput}
            onChange={(e) => setPeakInput(e.target.value)}
            placeholder="离子峰，如 72 或 70-75"
            className="rounded border border-zinc-300 bg-white px-3 py-1.5 tabular-nums text-sm outline-none focus:border-zinc-500 sm:col-span-3"
          />
          <div className="flex items-center gap-2 sm:col-span-2">
            <button
              type="submit"
              className="flex-1 rounded bg-zinc-900 px-3 py-1.5 text-sm font-medium text-white transition-colors hover:bg-zinc-700"
            >
              筛选
            </button>
            {hasFilters && (
              <button
                type="button"
                onClick={handleReset}
                className="rounded border border-zinc-300 bg-white px-2.5 py-1.5 text-xs text-zinc-600 hover:bg-zinc-100"
              >
                重置
              </button>
            )}
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
          <button
            type="button"
            onClick={() => setShowElements((v) => !v)}
            className="text-zinc-500 underline underline-offset-2 hover:text-zinc-900"
          >
            {showElements ? "收起按元素输入" : "按 11 种元素精确输入"}
          </button>
          {stats && (
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 tabular-nums text-zinc-500">
              <span>共 {stats.total} 题</span>
              <span className="text-zinc-300">·</span>
              <span>核磁 {stats.nmr}</span>
              <span className="text-zinc-300">·</span>
              <span>质谱 {stats.mass}</span>
              <span className="text-zinc-300">·</span>
              <span>综合 {stats.both}</span>
            </div>
          )}
        </div>

        {/* Optional 11-element drawer */}
        {showElements && (
          <div className="grid grid-cols-4 gap-2 border-t border-zinc-200 pt-3 sm:grid-cols-6 md:grid-cols-11">
            {ELEMENT_LIST.map((sym) => {
              const key = sym.toLowerCase() as FormulaKey;
              return (
                <label
                  key={sym}
                  className="flex flex-col gap-0.5 text-xs text-zinc-500"
                >
                  <span className="text-center font-medium text-zinc-700">
                    {sym}
                  </span>
                  <input
                    type="number"
                    min={0}
                    value={elements[key] || ""}
                    placeholder="0"
                    onChange={(e) => handleElementChange(key, e.target.value)}
                    className="w-full rounded border border-zinc-300 bg-white px-1 py-1 text-center tabular-nums text-xs text-zinc-900 outline-none focus:border-zinc-500"
                  />
                </label>
              );
            })}
          </div>
        )}
      </form>

      {/* Error banner */}
      {error && (
        <div className="rounded border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700">
          {error}
        </div>
      )}

      {/* Results count */}
      <div className="flex items-center justify-between text-xs text-zinc-500">
        <span className="tabular-nums">
          {loading ? "正在加载..." : `匹配 ${total} 道题目`}
        </span>
        {totalPages > 1 && (
          <span className="tabular-nums">
            第 {urlPage} / {totalPages} 页
          </span>
        )}
      </div>

      {/* Results list */}
      {!loading && items.length === 0 ? (
        <div className="rounded border border-dashed border-zinc-200 py-14 text-center text-sm text-zinc-400">
          没有符合条件的题目，请尝试调整筛选条件。
        </div>
      ) : (
        <div className="divide-y divide-zinc-200 border-y border-zinc-200">
          {items.map((item) => {
            const dbe = item.has_nmr ? calcDBE(item.formula) : null;
            return (
              <Link
                key={item.id}
                to={`/problem/${item.id}`}
                className="flex flex-col gap-3 py-4 transition-colors hover:bg-zinc-50 sm:flex-row sm:items-start sm:justify-between sm:px-2"
              >
                <div className="min-w-0 flex-1 space-y-1.5">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="tabular-nums text-xs font-medium text-zinc-400">
                      #{item.id}
                    </span>
                    {item.has_nmr && (
                      <span className="rounded-sm border border-zinc-300 px-1.5 py-0.5 text-[10px] font-medium tracking-wide text-zinc-700">
                        NMR
                      </span>
                    )}
                    {item.has_mass && (
                      <span className="rounded-sm border border-zinc-300 px-1.5 py-0.5 text-[10px] font-medium tracking-wide text-zinc-700">
                        MS
                      </span>
                    )}
                    {item.has_nmr && (
                      <span className="text-sm text-zinc-900">
                        <FormulaDisplay formula={item.formula} />
                        {dbe !== null && (
                          <span className="ml-1.5 tabular-nums text-xs text-zinc-400">
                            Ω={dbe}
                          </span>
                        )}
                      </span>
                    )}
                    {item.has_mass && item.ion_peak !== null && (
                      <span className="tabular-nums text-sm text-zinc-800">
                        <span className="text-xs text-zinc-400">m/z </span>
                        {item.ion_peak === 0 ? "无分子离子峰" : item.ion_peak}
                      </span>
                    )}
                  </div>
                  <p className="line-clamp-2 text-sm leading-relaxed text-zinc-600">
                    {item.problem_desc}
                  </p>
                  <div className="flex items-center gap-3 tabular-nums text-xs text-zinc-400">
                    <span>题图 {item.problem_pics.length}</span>
                    <span>解析图 {item.answer_pic_count}</span>
                  </div>
                </div>

                {item.problem_pics.length > 0 && (
                  <div className="flex shrink-0 items-center gap-2">
                    {item.problem_pics.slice(0, 2).map((pic) => (
                      <img
                        key={pic}
                        src={imageUrl(pic)}
                        alt={`题目 ${item.id} 缩略图`}
                        loading="lazy"
                        className="h-16 w-24 rounded border border-zinc-200 bg-white object-contain p-0.5"
                      />
                    ))}
                  </div>
                )}
              </Link>
            );
          })}
        </div>
      )}

      {/* Pagination */}
      {totalPages > 1 && (
        <div className="flex items-center justify-center gap-2 pt-2 text-sm">
          <button
            type="button"
            disabled={urlPage <= 1}
            onClick={() => updateParams({ page: String(urlPage - 1) })}
            className="rounded border border-zinc-300 px-3 py-1 text-xs text-zinc-700 hover:bg-zinc-50 disabled:opacity-40"
          >
            上一页
          </button>
          <span className="px-2 tabular-nums text-xs text-zinc-500">
            {urlPage} / {totalPages}
          </span>
          <button
            type="button"
            disabled={urlPage >= totalPages}
            onClick={() => updateParams({ page: String(urlPage + 1) })}
            className="rounded border border-zinc-300 px-3 py-1 text-xs text-zinc-700 hover:bg-zinc-50 disabled:opacity-40"
          >
            下一页
          </button>
        </div>
      )}
    </div>
  );
}
