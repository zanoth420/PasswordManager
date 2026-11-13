
import type { Credential } from "../types/credential";

type CredentialDetailsScreenProps = {
  credential: Credential;
  showPassword: boolean;
  onTogglePassword: () => void;
  onBack: () => void;
  onLock: () => void;
};

function CredentialDetailsScreen({
  credential,
  showPassword,
  onTogglePassword,
  onBack,
  onLock,
}: CredentialDetailsScreenProps) {
  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand">
          <div className="brand-mark">P</div>
          <span>Password Manager</span>
        </div>

        <button className="secondary-button" onClick={onLock}>
          Lock vault
        </button>
      </header>

      <section className="vault-content">
        <button className="back-button" onClick={onBack}>
          ← Back to passwords
        </button>

        <div className="details-heading">
          <h1>{credential.title}</h1>
          <p>Credential details</p>
        </div>

        <div className="details-panel">
          <div className="detail-row">
            <span>Website</span>
            <p>{credential.website || "—"}</p>
          </div>

          <div className="detail-row">
            <span>Username / Email</span>
            <p>{credential.username || "—"}</p>
          </div>

          <div className="detail-row">
            <span>Password</span>
            <div className="password-display">
              <p>{showPassword ? credential.password : "••••••••••••"}</p>

              <button
                className="reveal-button"
                onClick={onTogglePassword}
              >
                {showPassword ? "Hide" : "Reveal"}
              </button>
            </div>
          </div>

          <div className="detail-row">
            <span>Notes</span>
            <p className="notes-content">{credential.notes || "—"}</p>
          </div>
        </div>
      </section>
    </main>
  );
}

export default CredentialDetailsScreen;
