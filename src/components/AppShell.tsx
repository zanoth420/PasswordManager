import { useState } from "react";
import type { ReactNode } from "react";
import Message from "./Message";
import PasswordGenerator from "./PasswordGenerator";
import TopBar, { LockIcon } from "./TopBar";

type AppShellProps = {
  children: ReactNode;
  error: string;
  inDetails: boolean;
  navigatingDisabled: boolean;
  onBack: () => void;
  onLock: () => void;
  onCopyGeneratedPassword: (password: string) => void;
  onUseGeneratedPassword: (password: string) => void;
};

export default function AppShell({
  children,
  error,
  inDetails,
  navigatingDisabled,
  onBack,
  onLock,
  onCopyGeneratedPassword,
  onUseGeneratedPassword,
}: AppShellProps) {
  const [showGenerator, setShowGenerator] = useState(false);

  function navigate(generator: boolean) {
    if (inDetails) onBack();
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
      <main key={showGenerator ? "generator" : inDetails ? "details" : "list"}>
        {showGenerator ? (
          <div className="page">
            <Message variant="error" text={error} />
            <PasswordGenerator
              onCopyPassword={onCopyGeneratedPassword}
              onUsePassword={(password) => {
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
