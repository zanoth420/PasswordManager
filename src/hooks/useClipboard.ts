import { useEffect, useRef } from "react";
import type { Dispatch, SetStateAction } from "react";
import {
  clear,
  readText,
  writeSecret,
} from "@tauri-apps/plugin-clipboard-manager";

const CLIPBOARD_TIMEOUT_MS = 30 * 1000;

// Copies secrets to the clipboard and clears them again after a timeout.
export function useClipboard(setError: Dispatch<SetStateAction<string>>) {
  // Clipboard state is kept outside React rendering.
  const clipboardTimerRef = useRef<number | null>(null);
  const copiedPasswordRef = useRef<string | null>(null);
  const clipboardOperationRef = useRef(0);
  const clipboardWritePromiseRef = useRef<Promise<void>>(Promise.resolve());

  // Clears the clipboard only if it still contains our copied password.
  async function clearCopiedPassword() {
    const copiedPassword = copiedPasswordRef.current;

    if (clipboardTimerRef.current !== null) {
      window.clearTimeout(clipboardTimerRef.current);
      clipboardTimerRef.current = null;
    }

    copiedPasswordRef.current = null;

    if (copiedPassword === null) {
      return;
    }

    try {
      const currentClipboard = await readText();

      if (currentClipboard === copiedPassword) {
        await clear();
      }
    } catch {
      // If clipboard access fails, do not risk clearing unknown contents.
    }
  }

  // Invalidates pending copies, waits for any active write, then cleans up.
  async function clearClipboardOnExit() {
    clipboardOperationRef.current += 1;

    try {
      await clipboardWritePromiseRef.current;
    } catch {
      // Continue with cleanup even if the previous write failed.
    }

    await clearCopiedPassword();
  }

  // Copies a password as sensitive clipboard content.
  async function copyPassword(passwordToCopy: string) {
    const operationId = ++clipboardOperationRef.current;
    const previousPassword = copiedPasswordRef.current;

    if (clipboardTimerRef.current !== null) {
      window.clearTimeout(clipboardTimerRef.current);
      clipboardTimerRef.current = null;
    }

    copiedPasswordRef.current = passwordToCopy;

    const writePromise = writeSecret(passwordToCopy);
    clipboardWritePromiseRef.current = writePromise;

    try {
      await writePromise;

      if (operationId !== clipboardOperationRef.current) {
        return;
      }

      copiedPasswordRef.current = passwordToCopy;

      clipboardTimerRef.current = window.setTimeout(() => {
        void clearCopiedPassword();
      }, CLIPBOARD_TIMEOUT_MS);

      setError("");
    } catch {
      if (operationId === clipboardOperationRef.current) {
        copiedPasswordRef.current = previousPassword;
        setError("Unable to copy password to clipboard.");
      }
    }
  }

  // Best-effort clipboard cleanup when the application unmounts.
  useEffect(() => {
    return () => {
      void clearClipboardOnExit();
    };
  }, []);

  return { copyPassword, clearClipboardOnExit };
}
