
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type CredentialSummary = {
  id: string;
  title: string;
  website: string | null;
  username: string | null;
};

type Screen = "loading" | "create" | "unlock" | "vault";

function App() {
  const [screen, setScreen] = useState<Screen>("loading");
  const [vaultId, setVaultId] = useState<string | null>(null);

  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");

  const [credentials, setCredentials] = useState<CredentialSummary[]>([]);
  const [search, setSearch] = useState("");

  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  // Check whether a vault already exists when the application starts.
  useEffect(() => {
    async function checkVault() {
      try {
        const existingId = await invoke<string | null>(
          "get_existing_vault"
        );

        setVaultId(existingId);
        setScreen(existingId ? "unlock" : "create");
      } catch {
        setError("Unable to access the local database.");
      }
    }

    checkVault();
  }, []);

  // Load safe credential summaries after the vault is unlocked.
  useEffect(() => {
    if (screen !== "vault") return;

    async function loadCredentials() {
      try {
        const result = await invoke<CredentialSummary[]>(
          "list_credentials"
        );

        setCredentials(result);
      } catch {
        setError("Unable to load your credentials.");
      }
    }

    loadCredentials();
  }, [screen]);

  async function handleSubmit(event: React.FormEvent) {
    event.preventDefault();
    setError("");

    if (!password) {
      setError("Please enter your master password.");
      return;
    }

    if (screen === "create") {
      if (password !== confirmPassword) {
        setError("The passwords do not match.");
        return;
      }
    }

    setBusy(true);

    try {
      if (screen === "create") {
        // Create the vault and unlock it immediately.
        const newVaultId = await invoke<string>("create_vault", {
          masterPassword: password,
        });

        setVaultId(newVaultId);
      } else {
        if (!vaultId) {
          throw new Error("Vault ID is unavailable.");
        }

        await invoke("unlock_vault", {
          vaultId,
          masterPassword: password,
        });
      }

      setPassword("");
      setConfirmPassword("");
      setScreen("vault");
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "The operation failed. Please try again."
      );
    } finally {
      setBusy(false);
    }
  }

  async function handleLock() {
    try {
      await invoke("lock_vault");

      setCredentials([]);
      setPassword("");
      setConfirmPassword("");
      setSearch("");
      setError("");
      setScreen("unlock");
    } catch {
      setError("Unable to lock the vault.");
    }
  }

  const filteredCredentials = credentials.filter((item) => {
    const query = search.toLowerCase();

    return (
      item.title.toLowerCase().includes(query) ||
      (item.website ?? "").toLowerCase().includes(query) ||
      (item.username ?? "").toLowerCase().includes(query)
    );
  });

  if (screen === "loading") {
    return (
      <main className="app-shell centered">
        <div className="brand">
          <span className="brand-icon">◆</span>
          <span>Vault</span>
        </div>
        <p className="muted">Loading your vault...</p>
      </main>
    );
  }

  if (screen === "create" || screen === "unlock") {
    const isCreating = screen === "create";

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

          <form onSubmit={handleSubmit} className="auth-form">
            <label htmlFor="master-password">
              Master password
            </label>

            <input
              id="master-password"
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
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
                  onChange={(e) => setConfirmPassword(e.target.value)}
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

          <p className="security-note">
            <span>●</span> Your data stays on this device.
          </p>
        </section>
      </main>
    );
  }

  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand">
          <span className="brand-icon">◆</span>
          <span>Vault</span>
        </div>

        <button className="lock-button" onClick={handleLock}>
          Lock vault
        </button>
      </header>

      <section className="vault-content">
        <div className="page-heading">
          <div>
            <h1>My passwords</h1>
            <p>Your saved credentials</p>
          </div>

          <span className="credential-count">
            {credentials.length} saved
          </span>
        </div>

        <input
          className="search-input"
          type="search"
          placeholder="Search credentials..."
          value={search}
          onChange={(e) => setSearch(e.target.value)}
        />

        {error && <p className="error-message">{error}</p>}

        {filteredCredentials.length === 0 ? (
          <div className="empty-state">
            <div className="empty-icon">◆</div>
            <h2>
              {search ? "No matching credentials" : "Your vault is empty"}
            </h2>
            <p>
              {search
                ? "Try a different search term."
                : "Your saved credentials will appear here."}
            </p>
          </div>
        ) : (
          <div className="credential-list">
            {filteredCredentials.map((item) => (
              <article className="credential-card" key={item.id}>
                <div className="credential-icon">◆</div>

                <div className="credential-info">
                  <h2>{item.title}</h2>
                  <p>{item.website || item.username || "No details"}</p>
                </div>

                <span className="card-arrow">›</span>
              </article>
            ))}
          </div>
        )}
      </section>
    </main>
  );
}

export default App;
