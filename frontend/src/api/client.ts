import type { Formula } from "../utils/formula";

export const TOKEN_KEY = "spectra_master_token";

export class ApiError extends Error {
  status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

export interface Stats {
  total: number;
  nmr: number;
  mass: number;
  both: number;
}

export interface ProblemSummary {
  id: number;
  has_nmr: boolean;
  has_mass: boolean;
  ion_peak: number | null;
  formula: Formula | null;
  formula_text: string;
  problem_desc: string;
  problem_pics: string[];
  answer_pic_count: number;
  updated_at: string;
}

export interface ProblemDetail {
  id: number;
  has_nmr: boolean;
  has_mass: boolean;
  ion_peak: number | null;
  formula: Formula | null;
  formula_text: string;
  problem_desc: string;
  answer_desc: string;
  problem_pics: string[];
  answer_pics: string[];
  prev_id: number | null;
  next_id: number | null;
  created_at: string;
  updated_at: string;
}

export interface ProblemListResponse {
  items: ProblemSummary[];
  total: number;
  page: number;
  page_size: number;
}

export interface ProblemInput {
  has_nmr: boolean;
  has_mass: boolean;
  ion_peak: number | null;
  formula: Formula | null;
  problem_desc: string;
  answer_desc: string;
  problem_pics: string[];
  answer_pics: string[];
}

export interface LoginResponse {
  token: string;
  username: string;
  expires_at: number;
}

export interface UploadedFile {
  filename: string;
  url: string;
}

export type ProblemKind = "all" | "nmr" | "mass" | "both";
export type SortOrder = "id_asc" | "id_desc" | "carbon_asc" | "peak_asc";

export interface ListParams {
  kind?: ProblemKind;
  q?: string;
  formula?: string;
  no_formula?: boolean;
  no_peak?: boolean;
  peak_min?: number | null;
  peak_max?: number | null;
  sort?: SortOrder;
  page?: number;
  page_size?: number;
}

export function getToken(): string | null {
  try {
    return localStorage.getItem(TOKEN_KEY);
  } catch {
    return null;
  }
}

export function setToken(token: string | null): void {
  try {
    if (token) {
      localStorage.setItem(TOKEN_KEY, token);
    } else {
      localStorage.removeItem(TOKEN_KEY);
    }
  } catch {
    // ignore storage errors
  }
}

async function request<T>(
  path: string,
  options: RequestInit & { auth?: boolean } = {}
): Promise<T> {
  const headers = new Headers(options.headers);
  if (options.auth) {
    const token = getToken();
    if (token) {
      headers.set("Authorization", `Bearer ${token}`);
    }
  }
  if (
    options.body &&
    !(options.body instanceof FormData) &&
    !headers.has("Content-Type")
  ) {
    headers.set("Content-Type", "application/json");
  }

  const res = await fetch(`/api${path}`, {
    ...options,
    headers,
  });

  if (!res.ok) {
    let msg = `请求失败 (${res.status})`;
    try {
      const errData = (await res.json()) as { error?: string };
      if (errData?.error) msg = errData.error;
    } catch {
      // ignore json parse failure
    }
    if (res.status === 401 && options.auth) {
      setToken(null);
    }
    throw new ApiError(res.status, msg);
  }

  return (await res.json()) as T;
}

export function getStats(): Promise<Stats> {
  return request<Stats>("/stats");
}

export function listProblems(
  params: ListParams
): Promise<ProblemListResponse> {
  const sp = new URLSearchParams();
  if (params.kind && params.kind !== "all") sp.set("kind", params.kind);
  if (params.q?.trim()) sp.set("q", params.q.trim());
  if (params.no_formula) {
    sp.set("no_formula", "true");
  } else if (params.formula?.trim()) {
    sp.set("formula", params.formula.trim());
  }
  if (params.no_peak) {
    sp.set("no_peak", "true");
  } else {
    if (params.peak_min !== null && params.peak_min !== undefined) {
      sp.set("peak_min", String(params.peak_min));
    }
    if (params.peak_max !== null && params.peak_max !== undefined) {
      sp.set("peak_max", String(params.peak_max));
    }
  }
  if (params.sort && params.sort !== "id_asc") sp.set("sort", params.sort);
  if (params.page && params.page > 1) sp.set("page", String(params.page));
  if (params.page_size) sp.set("page_size", String(params.page_size));

  const qs = sp.toString();
  return request<ProblemListResponse>(`/problems${qs ? `?${qs}` : ""}`);
}

export function getProblem(id: number): Promise<ProblemDetail> {
  return request<ProblemDetail>(`/problems/${id}`);
}

export function login(
  username: string,
  password: string
): Promise<LoginResponse> {
  return request<LoginResponse>("/auth/login", {
    method: "POST",
    body: JSON.stringify({ username, password }),
  });
}

export function getMe(): Promise<{ username: string }> {
  return request<{ username: string }>("/auth/me", { auth: true });
}

export async function uploadImages(files: File[]): Promise<UploadedFile[]> {
  const form = new FormData();
  for (const file of files) {
    form.append("file", file, file.name);
  }
  const res = await request<{ files: UploadedFile[] }>("/admin/images", {
    method: "POST",
    body: form,
    auth: true,
  });
  return res.files;
}

export function createProblem(input: ProblemInput): Promise<ProblemDetail> {
  return request<ProblemDetail>("/admin/problems", {
    method: "POST",
    body: JSON.stringify(input),
    auth: true,
  });
}

export function updateProblem(
  id: number,
  input: ProblemInput
): Promise<ProblemDetail> {
  return request<ProblemDetail>(`/admin/problems/${id}`, {
    method: "PUT",
    body: JSON.stringify(input),
    auth: true,
  });
}

export function deleteProblem(
  id: number
): Promise<{ deleted: boolean; removed_images: number }> {
  return request<{ deleted: boolean; removed_images: number }>(
    `/admin/problems/${id}`,
    {
      method: "DELETE",
      auth: true,
    }
  );
}
