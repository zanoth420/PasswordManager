
type AuthScreenProps = {
  isCreating: boolean;
  password: string;
  confirmPassword: string;
  error: string;
  busy: boolean;
  backupMessage: string;
  onPasswordChange: (value: string) => void;
  onConfirmPasswordChange: (value: string) => void;
  onSubmit: (event: React.FormEvent<HTMLFormElement>) => void;
};

export default function AuthScreen({
  isCreating,
  password,
  confirmPassword,
  error,
  busy,
  backupMessage,
  onPasswordChange,
  onConfirmPasswordChange,
  onSubmit,
}: AuthScreenProps) {
  return (
    <main className="app-shell centered">
      <section className="auth-panel">
        <div className="brand">
          <span className="brand-icon">◆</span>
          <span>Vault</span>
        </div>

        <div className="auth-heading">
          <h1>{isCreating ? "Create your vault" : "Welcome back"}</h1>
          <p>
            {isCreating
              ? "Choose a master password to protect your credentials."
              : "Enter your master password to unlock your vault."}
          </p>
        </div>

        <form onSubmit={onSubmit} className="auth-form">
          <label htmlFor="master-password">
            Master password
          </label>

          <input
            id="master-password"
            type="password"
            value={password}
            onChange={(e) => onPasswordChange(e.target.value)}
            placeholder="Enter your master password"
            autoComplete={isCreating ? "new-password" : "current-password"}
            autoFocus
            disabled={busy}
          />

          {isCreating && (
            <>
              <label htmlFor="confirm-password">
                Confirm master password
              </label>

              <input
                id="confirm-password"
                type="password"
                value={confirmPassword}
                onChange={(e) => onConfirmPasswordChange(e.target.value)}
                placeholder="Re-enter your master password"
                autoComplete="new-password"
                disabled={busy}
              />
            </>
          )}

          {error && <p className="error-message">{error}</p>}

          <button className="primary-button" disabled={busy}>
            {busy
              ? "Please wait..."
              : isCreating
                ? "Create vault"
                : "Unlock vault"}
          </button>
        </form>

        {backupMessage && (
          <p className="success-message">{backupMessage}</p>
        )}

        <p className="security-note">
          <span>●</span> Your data stays on this device.
        </p>
      </section>
    </main>
  );
}
