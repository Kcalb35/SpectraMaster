import { Link, NavLink, useNavigate } from "react-router-dom";
import { getToken, setToken } from "../api/client";

interface LayoutProps {
  children: React.ReactNode;
}

export function Layout({ children }: LayoutProps) {
  const navigate = useNavigate();
  const isAuthed = Boolean(getToken());

  const navClass = ({ isActive }: { isActive: boolean }) =>
    isActive
      ? "text-zinc-900 font-medium"
      : "text-zinc-500 hover:text-zinc-900 transition-colors";

  const handleLogout = () => {
    setToken(null);
    navigate("/");
  };

  return (
    <div className="flex min-h-screen flex-col bg-white text-zinc-900">
      <header className="sticky top-0 z-30 border-b border-zinc-200 bg-white/95 backdrop-blur-sm">
        <div className="mx-auto flex h-14 max-w-5xl items-center justify-between px-4 sm:px-6">
          <Link
            to="/"
            className="text-base font-semibold tracking-tight text-zinc-900"
          >
            SpectraMaster
          </Link>
          <nav className="flex items-center gap-5 text-sm">
            <NavLink to="/" end className={navClass}>
              题库
            </NavLink>
            <NavLink to="/about" className={navClass}>
              关于
            </NavLink>
            {isAuthed ? (
              <>
                <NavLink to="/admin" className={navClass}>
                  管理
                </NavLink>
                <button
                  type="button"
                  onClick={handleLogout}
                  className="text-zinc-400 transition-colors hover:text-zinc-900"
                >
                  退出
                </button>
              </>
            ) : (
              <NavLink to="/login" className={navClass}>
                管理
              </NavLink>
            )}
          </nav>
        </div>
      </header>

      <main className="mx-auto w-full max-w-5xl flex-1 px-4 py-6 sm:px-6 sm:py-8">
        {children}
      </main>

      <footer className="border-t border-zinc-100 py-6 text-center text-xs text-zinc-400">
        祝所有人都能成为解谱小专家
      </footer>
    </div>
  );
}
