import { useCallback, useRef, useState } from "react";
import type { ReactNode } from "react";
import Message from "./Message";
import PasswordGenerator from "./PasswordGenerator";
import TopBar, { LockIcon } from "./TopBar";

type Destination = "list" | "generator" | "settings";

type AppShellProps = {
  children: ReactNode;
  settings: ReactNode;
  onResetSettings: () => void;
  error: string;
  detailId: string | null;
  navigatingDisabled: boolean;
  onBack: () => void;
  onLock: () => void;
  onCopyGeneratedPassword: (password: string) => void;
  onUseGeneratedPassword: (password: string) => void;
};

export default function AppShell({
  children,
  settings,
  onResetSettings,
  error,
  detailId,
  navigatingDisabled,
  onBack,
  onLock,
  onCopyGeneratedPassword,
  onUseGeneratedPassword,
}: AppShellProps) {
  const [destination, setDestination] = useState<Destination>("list");
  const workspaceKey = detailId ? `details-${detailId}` : destination;
  const listScrollTop = useRef<number | null>(null);

  // Save the list offset before its keyed workspace leaves the DOM.
  // The ref belongs to this unlocked session and disappears on lock.
  const listRef = useCallback((node: HTMLElement | null) => {
    if (!node) return;
    if (listScrollTop.current !== null) node.scrollTop = listScrollTop.current;
    return () => {
      listScrollTop.current = node.scrollTop;
    };
  }, []);

  function navigate(next: Destination) {
    if (detailId) onBack();
    if (destination !== next && (destination === "settings" || next === "settings")) {
      onResetSettings();
    }
    setDestination(next);
  }

  return (
    <div className="vault-shell">
      <TopBar onLock={onLock} />
      <nav className="vault-nav" aria-label="Vault">
        <button
          type="button"
          aria-current={destination === "list" ? "page" : undefined}
          disabled={navigatingDisabled}
          onClick={() => navigate("list")}
        >
          <LockIcon />
          All passwords
        </button>
        <button
          type="button"
          aria-current={destination === "generator" ? "page" : undefined}
          disabled={navigatingDisabled}
          onClick={() => navigate("generator")}
        >
          <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
            <path d="M10 11a6 6 0 1 1 4 4l-3 3H8v3H3v-4Z" />
            <circle cx="17" cy="7" r="1" />
          </svg>
          Generator
        </button>
        <button
          type="button"
          aria-current={destination === "settings" ? "page" : undefined}
          disabled={navigatingDisabled}
          onClick={() => navigate("settings")}
        >
          <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
            <path d="M10 2h4l.7 2.6 2.3 1.3 2.6-.7 2 3.5-1.9 1.9v2.8l1.9 1.9-2 3.5-2.6-.7-2.3 1.3L14 22h-4l-.7-2.6L7 18.1l-2.6.7-2-3.5 1.9-1.9v-2.8L2.4 8.7l2-3.5 2.6.7 2.3-1.3Z" />
            <circle cx="12" cy="12" r="3.5" />
          </svg>
          Settings
        </button>
        <button type="button" className="nav-lock" onClick={onLock}>
          <LockIcon />
          Lock vault
        </button>
      </nav>
      <main key={workspaceKey} ref={workspaceKey === "list" ? listRef : undefined}>
        {destination === "generator" ? (
          <div className="page">
            <Message variant="error" text={error} />
            <PasswordGenerator
              onCopyPassword={onCopyGeneratedPassword}
              onUsePassword={(password) => {
                // Let the new credential form scroll its focused field into view.
                listScrollTop.current = null;
                onUseGeneratedPassword(password);
                setDestination("list");
              }}
            />
          </div>
        ) : destination === "settings" ? settings : children}
      </main>
    </div>
  );
}
