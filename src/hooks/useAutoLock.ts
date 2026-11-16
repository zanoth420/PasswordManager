import { useEffect, useRef } from "react";

const INACTIVITY_TIMEOUT_MS = 5 * 60 * 1000;

const ACTIVITY_EVENTS = [
  "mousedown",
  "mousemove",
  "keydown",
  "scroll",
  "touchstart",
  "wheel",
] as const;

// Calls onLock after five minutes without user activity while enabled.
export function useAutoLock(enabled: boolean, onLock: () => Promise<void>) {
  const onLockRef = useRef(onLock);

  // Keep the latest lock handler available to the inactivity timer.
  useEffect(() => {
    onLockRef.current = onLock;
  });

  useEffect(() => {
    if (!enabled) return;

    let timeoutId: number | undefined;
    let lastActivity = Date.now();
    let lockRequested = false;

    function checkInactivity() {
      if (lockRequested) return;

      if (timeoutId !== undefined) {
        window.clearTimeout(timeoutId);
      }

      const elapsed = Date.now() - lastActivity;
      const remaining = INACTIVITY_TIMEOUT_MS - elapsed;

      if (remaining <= 0) {
        lockRequested = true;
        void onLockRef.current();
        return;
      }

      timeoutId = window.setTimeout(checkInactivity, remaining);
    }

    function resetInactivityTimer() {
      if (lockRequested) return;

      lastActivity = Date.now();

      if (timeoutId !== undefined) {
        window.clearTimeout(timeoutId);
      }

      timeoutId = window.setTimeout(checkInactivity, INACTIVITY_TIMEOUT_MS);
    }

    function handleVisibilityChange() {
      if (document.visibilityState === "visible") {
        checkInactivity();
      }
    }

    ACTIVITY_EVENTS.forEach((event) => {
      window.addEventListener(event, resetInactivityTimer);
    });

    document.addEventListener("visibilitychange", handleVisibilityChange);

    resetInactivityTimer();

    return () => {
      if (timeoutId !== undefined) {
        window.clearTimeout(timeoutId);
      }

      ACTIVITY_EVENTS.forEach((event) => {
        window.removeEventListener(event, resetInactivityTimer);
      });

      document.removeEventListener("visibilitychange", handleVisibilityChange);
    };
  }, [enabled]);
}
