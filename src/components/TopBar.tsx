import Brand from "./Brand";

type TopBarProps = {
  onLock: () => void;
};

export default function TopBar({ onLock }: TopBarProps) {
  return (
    <header className="topbar">
      <Brand />

      <button className="btn btn-secondary" type="button" onClick={onLock}>
        Lock vault
      </button>
    </header>
  );
}
