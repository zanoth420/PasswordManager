import { useCallback, useRef, useState } from "react";
import type { ReactNode } from "react";
import Message from "./Message";
import PasswordGenerator from "./PasswordGenerator";
import TopBar, { LockIcon } from "./TopBar";

type AppShellProps = {
  children: ReactNode;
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
  error,
  detailId,
  navigatingDisabled,
  onBack,
  onLock,
  onCopyGeneratedPassword,
  onUseGeneratedPassword,
}: AppShellProps) {
  const [showGenerator, setShowGenerator] = useState(false);
  const workspaceKey = showGenerator ? "generator" : detailId ? `details-${detailId}` : "list";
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

  function navigate(generator: boolean) {
    if (detailId) onBack();
    setShowGenerator(generator);
  }

  return (
    <div className="vault-shell">
      <TopBar onLock={onLock} />
      <nav className="vault-nav" aria-label="Vault">
        <button
          type="button"
          aria-current={!showGenerator ? "page" : undefined}
          disabled={navigatingDisabled}
          onClick={() => navigate(false)}
        >
          <LockIcon />
          All passwords
        </button>
        <button
          type="button"
          aria-current={showGenerator ? "page" : undefined}
          disabled={navigatingDisabled}
          onClick={() => navigate(true)}
        >
          <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
            <path d="M10 11a6 6 0 1 1 4 4l-3 3H8v3H3v-4Z" />
            <circle cx="17" cy="7" r="1" />
          </svg>
          Generator
        </button>
        <button type="button" className="nav-lock" onClick={onLock}>
          <LockIcon />
          Lock vault
        </button>
      </nav>
      <main key={workspaceKey} ref={workspaceKey === "list" ? listRef : undefined}>
        {showGenerator ? (
          <div className="page">
            <Message variant="error" text={error} />
            <PasswordGenerator
              onCopyPassword={onCopyGeneratedPassword}
              onUsePassword={(password) => {
                // Let the new credential form scroll its focused field into view.
                listScrollTop.current = null;
                onUseGeneratedPassword(password);
                setShowGenerator(false);
              }}
            />
          </div>
        ) : children}
      </main>
    </div>
  );
}
