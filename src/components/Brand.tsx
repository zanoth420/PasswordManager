export default function Brand() {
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
