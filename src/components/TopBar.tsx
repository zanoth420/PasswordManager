type TopBarProps = {
  onLock: () => void;
};

export default function TopBar({ onLock }: TopBarProps) {
  return (
    <header className="topbar">
      <VaultBrand />
      <span className="unlock-status">Unlocked</span>
      <button className="btn btn-ghost" type="button" onClick={onLock} aria-label="Lock vault" title="Lock vault">
        <LockIcon />
      </button>
    </header>
  );
}

export function VaultBrand() {
  return (
    <div className="brand">
      <svg aria-hidden="true" width="32" height="32" viewBox="0 0 32 32">
        <rect width="32" height="32" rx="9" fill="var(--accent)" />
        <g fill="none" stroke="white" strokeWidth="2" strokeLinejoin="round">
          <path d="M16 6 8 9v6c0 5 3 9 8 11 5-2 8-6 8-11V9Z" />
          <path d="m12 16 3 3 5-6" />
        </g>
      </svg>
      Vault
    </div>
  );
}

export function LockIcon() {
  return (
    <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
      <rect x="4" y="10" width="16" height="12" rx="3" />
      <path d="M7 10V7a5 5 0 0 1 10 0v3m-5 5v3" />
    </svg>
  );
}
