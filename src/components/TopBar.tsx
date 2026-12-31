import Brand from "./Brand";

type TopBarProps = {
  onLock: () => void;
};

export default function TopBar({ onLock }: TopBarProps) {
  return (
    <header className="topbar">
      <Brand />
      <span className="unlock-status">Unlocked</span>
      <button className="btn btn-ghost" type="button" onClick={onLock} aria-label="Lock vault" title="Lock vault">
        <LockIcon />
      </button>
    </header>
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
