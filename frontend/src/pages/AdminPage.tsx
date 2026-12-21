import { useEffect, useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import {
  ApiError,
  deleteProblem,
  getMe,
  listProblems,
  type ProblemKind,
  type ProblemSummary,
} from "../api/client";
import { FormulaDisplay } from "../components/FormulaDisplay";
import { imageUrl } from "../utils/formula";

const PAGE_SIZE = 30;

export function AdminPage() {
  const navigate = useNavigate();
  const [items, setItems] = useState<ProblemSummary[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [kind, setKind] = useState<ProblemKind>("all");
  const [q, setQ] = useState("");
  const [activeQ, setActiveQ] = useState("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [confirmId, setConfirmId] = useState<number | null>(null);
  const [deleting, setDeleting] = useState(false);

  const load = async (targetPage = page, targetKind = kind, targetQ = activeQ) => {
    setLoading(true);
    setError(null);
    try {
      const res = await listProblems({
        kind: targetKind,
        q: targetQ,
        sort: "id_desc",
        page: targetPage,
        page_size: PAGE_SIZE,
      });
      setItems(res.items);
      setTotal(res.total);
    } catch (err) {
      setError(err instanceof Error ? err.message : "加载列表失败");
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    getMe().catch(() => {
      navigate("/login", { replace: true });
    });
  }, [navigate]);

  useEffect(() => {
    load(page, kind, activeQ);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [page, kind, activeQ]);

  const handleDelete = async (id: number) => {
    setDeleting(true);
    setError(null);
    try {
      await deleteProblem(id);
      setConfirmId(null);
      await load(page, kind, activeQ);
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        navigate("/login", { replace: true });
        return;
      }
      setError(err instanceof Error ? err.message : "删除失败");
    } finally {
      setDeleting(false);
    }
  };

  const totalPages = Math.max(1, Math.ceil(total / PAGE_SIZE));

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-200 pb-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight text-zinc-900">
            题解管理
          </h1>
          <p className="tabular-nums text-xs text-zinc-500">共 {total} 条记录</p>
        </div>
        <Link
          to="/admin/new"
          className="rounded bg-zinc-900 px-4 py-1.5 text-sm font-medium text-white transition-colors hover:bg-zinc-700"
        >
          新建题目
        </Link>
      </div>

      {/* Filters */}
      <form
        onSubmit={(e) => {
          e.preventDefault();
          setPage(1);
          setActiveQ(q.trim());
        }}
        className="flex flex-wrap items-center gap-2"
      >
        <select
          value={kind}
          onChange={(e) => {
            setKind(e.target.value as ProblemKind);
            setPage(1);
          }}
          className="rounded border border-zinc-300 bg-white px-2.5 py-1.5 text-sm outline-none focus:border-zinc-500"
        >
          <option value="all">全部类型</option>
          <option value="nmr">核磁</option>
          <option value="mass">质谱</option>
          <option value="both">综合</option>
        </select>
        <input
          type="text"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="搜索关键词或 #题号"
          className="w-64 max-w-full rounded border border-zinc-300 bg-white px-3 py-1.5 text-sm outline-none focus:border-zinc-500"
        />
        <button
          type="submit"
          className="rounded border border-zinc-300 bg-white px-3 py-1.5 text-sm text-zinc-700 hover:bg-zinc-50"
        >
          搜索
        </button>
        {activeQ && (
          <button
            type="button"
            onClick={() => {
              setQ("");
              setActiveQ("");
              setPage(1);
            }}
            className="text-xs text-zinc-500 underline underline-offset-2 hover:text-zinc-900"
          >
            清除
          </button>
        )}
      </form>

      {error && (
        <div className="rounded border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700">
          {error}
        </div>
      )}

      {/* Table */}
      <div className="overflow-x-auto rounded border border-zinc-200">
        <table className="w-full text-left text-sm">
          <thead className="border-b border-zinc-200 bg-zinc-50 text-xs text-zinc-500">
            <tr>
              <th className="w-16 px-3 py-2.5 font-medium">ID</th>
              <th className="w-32 px-3 py-2.5 font-medium">特征</th>
              <th className="px-3 py-2.5 font-medium">题目描述</th>
              <th className="hidden w-28 px-3 py-2.5 font-medium sm:table-cell">
                题图
              </th>
              <th className="w-40 px-3 py-2.5 text-right font-medium">操作</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-zinc-200">
            {loading ? (
              <tr>
                <td colSpan={5} className="py-10 text-center text-xs text-zinc-400">
                  正在加载...
                </td>
              </tr>
            ) : items.length === 0 ? (
              <tr>
                <td colSpan={5} className="py-10 text-center text-xs text-zinc-400">
                  暂无数据
                </td>
              </tr>
            ) : (
              items.map((item) => (
                <tr key={item.id} className="hover:bg-zinc-50/70">
                  <td className="px-3 py-2.5 tabular-nums text-xs text-zinc-500">
                    #{item.id}
                  </td>
                  <td className="px-3 py-2.5 text-xs">
                    <div className="space-y-0.5">
                      {item.has_nmr && (
                        <div>
                          <FormulaDisplay formula={item.formula} />
                        </div>
                      )}
                      {item.has_mass && item.ion_peak !== null && (
                        <div className="tabular-nums text-zinc-600">
                          m/z {item.ion_peak}
                        </div>
                      )}
                    </div>
                  </td>
                  <td className="max-w-xs px-3 py-2.5">
                    <p className="line-clamp-2 text-xs text-zinc-700">
                      {item.problem_desc}
                    </p>
                  </td>
                  <td className="hidden px-3 py-2.5 sm:table-cell">
                    {item.problem_pics[0] ? (
                      <img
                        src={imageUrl(item.problem_pics[0])}
                        alt=""
                        loading="lazy"
                        className="h-10 w-16 rounded border border-zinc-200 bg-white object-contain"
                      />
                    ) : (
                      <span className="text-xs text-zinc-300">无</span>
                    )}
                  </td>
                  <td className="px-3 py-2.5 text-right text-xs">
                    {confirmId === item.id ? (
                      <div className="inline-flex items-center gap-2">
                        <button
                          type="button"
                          disabled={deleting}
                          onClick={() => handleDelete(item.id)}
                          className="rounded bg-red-700 px-2 py-1 text-white hover:bg-red-800 disabled:opacity-50"
                        >
                          确认删除
                        </button>
                        <button
                          type="button"
                          onClick={() => setConfirmId(null)}
                          className="rounded border border-zinc-300 px-2 py-1 text-zinc-600 hover:bg-zinc-100"
                        >
                          取消
                        </button>
                      </div>
                    ) : (
                      <div className="inline-flex items-center gap-3">
                        <Link
                          to={`/problem/${item.id}`}
                          className="text-zinc-500 hover:text-zinc-900"
                        >
                          查看
                        </Link>
                        <Link
                          to={`/admin/edit/${item.id}`}
                          className="text-zinc-700 hover:text-zinc-900"
                        >
                          编辑
                        </Link>
                        <button
                          type="button"
                          onClick={() => setConfirmId(item.id)}
                          className="text-red-700 hover:text-red-900"
                        >
                          删除
                        </button>
                      </div>
                    )}
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>

      {totalPages > 1 && (
        <div className="flex items-center justify-center gap-2 text-xs">
          <button
            type="button"
            disabled={page <= 1}
            onClick={() => setPage((p) => p - 1)}
            className="rounded border border-zinc-300 px-3 py-1 text-zinc-700 hover:bg-zinc-50 disabled:opacity-40"
          >
            上一页
          </button>
          <span className="tabular-nums text-zinc-500">
            {page} / {totalPages}
          </span>
          <button
            type="button"
            disabled={page >= totalPages}
            onClick={() => setPage((p) => p + 1)}
            className="rounded border border-zinc-300 px-3 py-1 text-zinc-700 hover:bg-zinc-50 disabled:opacity-40"
          >
            下一页
          </button>
        </div>
      )}
    </div>
  );
}
