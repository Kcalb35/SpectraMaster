import { useEffect, useRef, useState } from "react";
import { imageUrl } from "../utils/formula";

interface ImageLightboxProps {
  images: string[];
  initialIndex: number;
  onClose: () => void;
}

export function ImageLightbox({
  images,
  initialIndex,
  onClose,
}: ImageLightboxProps) {
  const [index, setIndex] = useState(initialIndex);
  const [scale, setScale] = useState(1);
  const [offset, setOffset] = useState({ x: 0, y: 0 });
  const dragRef = useRef<{
    startX: number;
    startY: number;
    origX: number;
    origY: number;
  } | null>(null);

  const resetView = () => {
    setScale(1);
    setOffset({ x: 0, y: 0 });
  };

  useEffect(() => {
    resetView();
  }, [index]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
      if (e.key === "ArrowLeft" && images.length > 1) {
        setIndex((i) => (i - 1 + images.length) % images.length);
      }
      if (e.key === "ArrowRight" && images.length > 1) {
        setIndex((i) => (i + 1) % images.length);
      }
      if (e.key === "+" || e.key === "=") {
        setScale((s) => Math.min(5, Number((s + 0.25).toFixed(2))));
      }
      if (e.key === "-") {
        setScale((s) => Math.max(0.5, Number((s - 0.25).toFixed(2))));
      }
      if (e.key === "0") {
        resetView();
      }
    };
    window.addEventListener("keydown", onKey);
    const prevOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      window.removeEventListener("keydown", onKey);
      document.body.style.overflow = prevOverflow;
    };
  }, [images.length, onClose]);

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    const delta = e.deltaY < 0 ? 0.2 : -0.2;
    setScale((s) => Math.min(5, Math.max(0.5, Number((s + delta).toFixed(2)))));
  };

  const handlePointerDown = (e: React.PointerEvent) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    dragRef.current = {
      startX: e.clientX,
      startY: e.clientY,
      origX: offset.x,
      origY: offset.y,
    };
  };

  const handlePointerMove = (e: React.PointerEvent) => {
    if (!dragRef.current) return;
    setOffset({
      x: dragRef.current.origX + (e.clientX - dragRef.current.startX),
      y: dragRef.current.origY + (e.clientY - dragRef.current.startY),
    });
  };

  const handlePointerUp = () => {
    dragRef.current = null;
  };

  const current = images[index];

  return (
    <div
      className="fixed inset-0 z-50 flex flex-col bg-zinc-950/90 text-zinc-100"
      role="dialog"
      aria-modal="true"
      aria-label="谱图预览"
      onClick={onClose}
    >
      {/* Top toolbar */}
      <div
        className="flex items-center justify-between border-b border-zinc-800 px-4 py-2.5 text-sm"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="tabular-nums text-zinc-300">
          {index + 1} / {images.length}
        </div>
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            className="rounded border border-zinc-700 px-2.5 py-1 hover:bg-zinc-800"
            onClick={() =>
              setScale((s) => Math.max(0.5, Number((s - 0.25).toFixed(2))))
            }
            title="缩小 (-)"
          >
            −
          </button>
          <span className="w-12 text-center tabular-nums text-xs text-zinc-300">
            {Math.round(scale * 100)}%
          </span>
          <button
            type="button"
            className="rounded border border-zinc-700 px-2.5 py-1 hover:bg-zinc-800"
            onClick={() =>
              setScale((s) => Math.min(5, Number((s + 0.25).toFixed(2))))
            }
            title="放大 (+)"
          >
            +
          </button>
          <button
            type="button"
            className="rounded border border-zinc-700 px-2.5 py-1 text-xs hover:bg-zinc-800"
            onClick={resetView}
          >
            重置
          </button>
          <button
            type="button"
            className="ml-2 rounded border border-zinc-700 px-2.5 py-1 hover:bg-zinc-800"
            onClick={onClose}
            aria-label="关闭"
          >
            关闭
          </button>
        </div>
      </div>

      {/* Image viewport */}
      <div
        className="relative flex flex-1 cursor-grab items-center justify-center overflow-hidden active:cursor-grabbing"
        onWheel={handleWheel}
        onClick={(e) => e.stopPropagation()}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
      >
        {images.length > 1 && (
          <button
            type="button"
            className="absolute left-3 z-10 rounded border border-zinc-700 bg-zinc-900/80 px-3 py-2 text-sm hover:bg-zinc-800"
            onClick={(e) => {
              e.stopPropagation();
              setIndex((i) => (i - 1 + images.length) % images.length);
            }}
            aria-label="上一张"
          >
            ←
          </button>
        )}
        <img
          src={imageUrl(current)}
          alt={`谱图 ${index + 1}`}
          draggable={false}
          className="max-h-[85vh] max-w-[90vw] select-none bg-white object-contain p-1"
          style={{
            transform: `translate(${offset.x}px, ${offset.y}px) scale(${scale})`,
            transition: dragRef.current ? "none" : "transform 0.1s ease-out",
          }}
        />
        {images.length > 1 && (
          <button
            type="button"
            className="absolute right-3 z-10 rounded border border-zinc-700 bg-zinc-900/80 px-3 py-2 text-sm hover:bg-zinc-800"
            onClick={(e) => {
              e.stopPropagation();
              setIndex((i) => (i + 1) % images.length);
            }}
            aria-label="下一张"
          >
            →
          </button>
        )}
      </div>

      <div
        className="border-t border-zinc-800 px-4 py-2 text-center text-xs text-zinc-400"
        onClick={(e) => e.stopPropagation()}
      >
        滚轮缩放 · 拖拽移动 · 左右方向键切换 · Esc 关闭
      </div>
    </div>
  );
}
