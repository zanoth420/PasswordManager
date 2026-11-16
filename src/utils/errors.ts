// Tauri commands reject with a plain string; anything else gets the fallback.
export function errorMessage(err: unknown, fallback: string): string {
  return typeof err === "string" ? err : fallback;
}
