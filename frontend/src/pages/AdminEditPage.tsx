import { useEffect, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import {
  ApiError,
  createProblem,
  getMe,
  getProblem,
  updateProblem,
  type ProblemInput,
} from "../api/client";
import { ProblemForm } from "../components/ProblemForm";

export function AdminEditPage() {
  const { id } = useParams();
  const navigate = useNavigate();
  const isEdit = Boolean(id);
  const numericId = id ? Number.parseInt(id, 10) : 0;

  const [initial, setInitial] = useState<ProblemInput | undefined>(undefined);
  const [loading, setLoading] = useState(isEdit);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getMe().catch(() => {
      navigate("/login", { replace: true });
    });
  }, [navigate]);

  useEffect(() => {
    if (!isEdit) return;
    if (!Number.isFinite(numericId) || numericId <= 0) {
      setError("无效的题目编号");
      setLoading(false);
      return;
    }

    let active = true;
    setLoading(true);
    getProblem(numericId)
      .then((data) => {
        if (!active) return;
        setInitial({
          has_nmr: data.has_nmr,
          has_mass: data.has_mass,
          ion_peak: data.ion_peak,
          formula: data.formula,
          problem_desc: data.problem_desc,
          answer_desc: data.answer_desc,
          problem_pics: data.problem_pics,
          answer_pics: data.answer_pics,
        });
      })
      .catch((err) => {
        if (!active) return;
        setError(err instanceof Error ? err.message : "加载题目失败");
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [isEdit, numericId]);

  const handleSubmit = async (input: ProblemInput) => {
    try {
      const saved = isEdit
        ? await updateProblem(numericId, input)
        : await createProblem(input);
      navigate(`/problem/${saved.id}`);
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        navigate("/login", { replace: true });
        return;
      }
      throw err;
    }
  };

  if (loading) {
    return (
      <div className="py-16 text-center text-sm text-zinc-400">正在加载...</div>
    );
  }

  if (error) {
    return (
      <div className="space-y-3 py-12 text-center">
        <p className="text-sm text-red-700">{error}</p>
        <button
          type="button"
          onClick={() => navigate("/admin")}
          className="rounded border border-zinc-300 px-4 py-1.5 text-sm text-zinc-700 hover:bg-zinc-50"
        >
          返回列表
        </button>
      </div>
    );
  }

  return (
    <div className="space-y-5">
      <div className="border-b border-zinc-200 pb-3">
        <h1 className="text-xl font-semibold tracking-tight text-zinc-900">
          {isEdit ? `编辑题目 #${numericId}` : "新建题目"}
        </h1>
      </div>
      <ProblemForm
        initial={initial}
        submitLabel={isEdit ? "保存修改" : "发布题目"}
        onSubmit={handleSubmit}
        onCancel={() => navigate(isEdit ? `/problem/${numericId}` : "/admin")}
      />
    </div>
  );
}
