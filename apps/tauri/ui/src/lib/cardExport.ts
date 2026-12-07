import { getAndroidBridge } from "./androidBridge";
import { api, isTauriRuntime } from "./api";
import { canvasToPngBlob } from "./lyricsCard";
import { device } from "./stores/device.svelte";

export function canvasToBase64Png(canvas: HTMLCanvasElement): string {
  const dataUrl = canvas.toDataURL("image/png");
  const comma = dataUrl.indexOf(",");
  return comma >= 0 ? dataUrl.slice(comma + 1) : dataUrl;
}

export async function saveCardPng(
  canvas: HTMLCanvasElement,
  filename: string,
): Promise<{ ok: boolean; error?: string }> {
  const bridge = getAndroidBridge();
  if (device.isAndroid && bridge?.saveImageToGallery) {
    const base64 = canvasToBase64Png(canvas);
    const res = bridge.saveImageToGallery(filename, base64);
    if (res === "ok") {
      return { ok: true };
    }
    return { ok: false, error: res.replace(/^error:/, "") || undefined };
  }

  const blob = await canvasToPngBlob(canvas);
  if (!blob) return { ok: false };

  if (isTauriRuntime() && !device.isAndroid) {
    try {
      const bytes = new Uint8Array(await blob.arrayBuffer());
      await api.saveLyricsCardPng(filename, bytes);
      return { ok: true };
    } catch (err) {
      console.warn("[Gyro] saveLyricsCardPng failed, falling back to browser download:", err);
    }
  }

  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
  return { ok: true };
}

export async function shareCardPng(
  canvas: HTMLCanvasElement,
  opts: { filename: string; title: string; text: string },
): Promise<{ ok: boolean; savedFallback?: boolean; cancelled?: boolean; error?: string }> {
  const bridge = getAndroidBridge();
  if (device.isAndroid && bridge?.shareImage) {
    const base64 = canvasToBase64Png(canvas);
    const res = bridge.shareImage(opts.filename, base64, opts.title);
    if (res === "ok") {
      return { ok: true };
    }
  }

  const blob = await canvasToPngBlob(canvas);
  if (!blob) return { ok: false };
  const file = new File([blob], opts.filename, { type: "image/png" });
  if (
    typeof navigator !== "undefined" &&
    typeof navigator.share === "function" &&
    (!navigator.canShare || navigator.canShare({ files: [file] }))
  ) {
    try {
      await navigator.share({
        files: [file],
        title: opts.title,
        text: opts.text,
      });
      return { ok: true };
    } catch (err) {
      if ((err as { name?: string })?.name === "AbortError") {
        return { ok: false, cancelled: true };
      }
    }
  }

  const saved = await saveCardPng(canvas, opts.filename);
  return { ...saved, savedFallback: saved.ok };
}

export async function copyCardPng(
  canvas: HTMLCanvasElement,
  fallbackText: string,
): Promise<{ ok: boolean; error?: string }> {
  const blob = await canvasToPngBlob(canvas);
  if (!blob) return { ok: false };

  if (
    typeof navigator !== "undefined" &&
    navigator.clipboard &&
    typeof ClipboardItem !== "undefined"
  ) {
    try {
      await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
      return { ok: true };
    } catch {
    }
  }

  await navigator.clipboard.writeText(fallbackText);
  return { ok: true };
}
