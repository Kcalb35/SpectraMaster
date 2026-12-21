import { useEffect, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";
import { getProblem, getToken, type ProblemDetail } from "../api/client";
import { FormulaDisplay } from "../components/FormulaDisplay";
import { ImageLightbox } from "../components/ImageLightbox";
import { calcDBE, imageUrl } from "../utils/formula";

export function ProblemDetailPage() {
  const { id } = useParams();
  const navigate = useNavigate();
  const numericId = Number.parseInt(id || "", 10);

  const [problem, setProblem] = useState<ProblemDetail | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [lightbox, setLightbox] = useState<{
    images: string[];
    index: number;
  } | null>(null);

  const isAuthed = Boolean(getToken());

  useEffect(() => {
    if (!Number.isFinite(numericId) || numericId <= 0) {
      setError("无效的题目编号");
      setLoading(false);
      return;
    }

    let active = true;
    setLoading(true);
    setError(null);
    getProblem(numericId)
      .then((data) => {
        if (active) setProblem(data);
      })
      .catch((err) => {
        if (active) {
          setError(err instanceof Error ? err.message : "加载题目失败");
          setProblem(null);
        }
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [numericId]);

  if (loading) {
    return (
      <div className="py-16 text-center text-sm text-zinc-400">正在加载...</div>
    );
  }

  if (error || !problem) {
    return (
      <div className="space-y-4 py-16 text-center">
        <p className="text-sm text-zinc-500">{error || "未找到该题目"}</p>
        <button
          type="button"
          onClick={() => navigate("/")}
          className="rounded border border-zinc-300 px-4 py-1.5 text-sm text-zinc-700 hover:bg-zinc-50"
        >
          返回题库
        </button>
      </div>
    );
  }

  const dbe = problem.has_nmr ? calcDBE(problem.formula) : null;

  return (
    <div className="space-y-8">
      {/* Navigation bar */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-200 pb-3 text-sm">
        <Link
          to="/"
          className="text-zinc-500 transition-colors hover:text-zinc-900"
        >
          ← 返回题库
        </Link>
        <div className="flex items-center gap-3 text-xs">
          {problem.prev_id !== null ? (
            <Link
              to={`/problem/${problem.prev_id}`}
              className="rounded border border-zinc-200 px-2.5 py-1 text-zinc-600 hover:bg-zinc-50 hover:text-zinc-900"
            >
              上一题 #{problem.prev_id}
            </Link>
          ) : (
            <span className="rounded border border-zinc-100 px-2.5 py-1 text-zinc-300">
              上一题
            </span>
          )}
          {problem.next_id !== null ? (
            <Link
              to={`/problem/${problem.next_id}`}
              className="rounded border border-zinc-200 px-2.5 py-1 text-zinc-600 hover:bg-zinc-50 hover:text-zinc-900"
            >
              下一题 #{problem.next_id}
            </Link>
          ) : (
            <span className="rounded border border-zinc-100 px-2.5 py-1 text-zinc-300">
              下一题
            </span>
          )}
          {isAuthed && (
            <Link
              to={`/admin/edit/${problem.id}`}
              className="rounded border border-zinc-300 px-2.5 py-1 font-medium text-zinc-800 hover:bg-zinc-100"
            >
              编辑
            </Link>
          )}
        </div>
      </div>

      {/* Metadata header */}
      <div className="space-y-2">
        <div className="flex flex-wrap items-center gap-2.5">
          <span className="tabular-nums text-sm font-medium text-zinc-400">
            #{problem.id}
          </span>
          {problem.has_nmr && (
            <span className="rounded-sm border border-zinc-300 px-1.5 py-0.5 text-[11px] font-medium text-zinc-700">
              NMR
            </span>
          )}
          {problem.has_mass && (
            <span className="rounded-sm border border-zinc-300 px-1.5 py-0.5 text-[11px] font-medium text-zinc-700">
              MS
            </span>
          )}
        </div>
        <div className="flex flex-wrap items-baseline gap-x-6 gap-y-1">
          {problem.has_nmr && (
            <div className="text-xl text-zinc-900">
              <FormulaDisplay formula={problem.formula} />
              {dbe !== null && (
                <span className="ml-2 tabular-nums text-sm font-normal text-zinc-500">
                  不饱和度 Ω = {dbe}
                </span>
              )}
            </div>
          )}
          {problem.has_mass && problem.ion_peak !== null && (
            <div className="tabular-nums text-lg text-zinc-800">
              <span className="text-xs font-normal text-zinc-500">
                分子离子峰 m/z{" "}
              </span>
              {problem.ion_peak === 0 ? "无分子离子峰" : problem.ion_peak}
            </div>
          )}
        </div>
      </div>

      {/* Problem section */}
      <section className="space-y-4 rounded border border-zinc-200 p-5">
        <h2 className="border-b border-zinc-100 pb-2 text-xs font-semibold tracking-wider text-zinc-500 uppercase">
          题目描述
        </h2>
        <div className="whitespace-pre-wrap text-sm leading-relaxed text-zinc-800">
          {problem.problem_desc}
        </div>
        {problem.problem_pics.length > 0 && (
          <div className="grid grid-cols-1 gap-4 pt-1 sm:grid-cols-2">
            {problem.problem_pics.map((pic, idx) => (
              <button
                key={pic}
                type="button"
                onClick={() =>
                  setLightbox({ images: problem.problem_pics, index: idx })
                }
                className="group overflow-hidden rounded border border-zinc-200 bg-zinc-50 p-2 text-left transition-colors hover:border-zinc-400"
              >
                <img
                  src={imageUrl(pic)}
                  alt={`题目图片 ${idx + 1}`}
                  className="mx-auto max-h-96 w-full bg-white object-contain"
                />
                <span className="mt-1.5 block text-center text-[11px] text-zinc-400 group-hover:text-zinc-600">
                  点击放大查看（{idx + 1}/{problem.problem_pics.length}）
                </span>
              </button>
            ))}
          </div>
        )}
      </section>

      {/* Answer section (expanded by default as requested) */}
      <section className="space-y-4 rounded border border-zinc-200 bg-zinc-50/50 p-5">
        <h2 className="border-b border-zinc-200/80 pb-2 text-xs font-semibold tracking-wider text-zinc-500 uppercase">
          题目解析
        </h2>
        <div className="whitespace-pre-wrap text-sm leading-relaxed text-zinc-800">
          {problem.answer_desc}
        </div>
        {problem.answer_pics.length > 0 && (
          <div className="grid grid-cols-1 gap-4 pt-1 sm:grid-cols-2">
            {problem.answer_pics.map((pic, idx) => (
              <button
                key={pic}
                type="button"
                onClick={() =>
                  setLightbox({ images: problem.answer_pics, index: idx })
                }
                className="group overflow-hidden rounded border border-zinc-200 bg-white p-2 text-left transition-colors hover:border-zinc-400"
              >
                <img
                  src={imageUrl(pic)}
                  alt={`解析图片 ${idx + 1}`}
                  className="mx-auto max-h-96 w-full object-contain"
                />
                <span className="mt-1.5 block text-center text-[11px] text-zinc-400 group-hover:text-zinc-600">
                  点击放大查看（{idx + 1}/{problem.answer_pics.length}）
                </span>
              </button>
            ))}
          </div>
        )}
      </section>

      {lightbox && (
        <ImageLightbox
          images={lightbox.images}
          initialIndex={lightbox.index}
          onClose={() => setLightbox(null)}
        />
      )}
    </div>
  );
}
