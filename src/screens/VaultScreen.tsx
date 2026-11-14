
import type { FormEvent } from "react";
import type { Credential, CredentialSummary } from "../types/credential";

type VaultScreenProps = {
  credentials: CredentialSummary[];
  search: string;
  error: string;
  showAddForm: boolean;
  newCredential: Credential;
  savingCredential: boolean;
  openingCredentialId: string | null;
  onSearchChange: (value: string) => void;
  onLock: () => void;
  onAddClick: () => void;
  onCredentialChange: (credential: Credential) => void;
  onCreateCredential: (event: FormEvent<HTMLFormElement>) => void;
  onCancelAdd: () => void;
  onOpenCredential: (id: string) => void;
  showBackupForm: boolean;
  backupPassword: string;
  creatingBackup: boolean;
  backupMessage: string;
  onBackupPasswordChange: (value: string) => void;
  onBackupClick: () => void;
  onCreateBackup: (event: FormEvent<HTMLFormElement>) => void;
  onCancelBackup: () => void;
  showRestoreForm: boolean;
  restorePassword: string;
  restoringBackup: boolean;
  onRestorePasswordChange: (value: string) => void;
  onRestoreClick: () => void;
  onRestoreBackup: (event: FormEvent<HTMLFormElement>) => void;
  onCancelRestore: () => void;
};

export default function VaultScreen({
  credentials,
  search,
  error,
  showAddForm,
  newCredential,
  savingCredential,
  openingCredentialId,
  onSearchChange,
  onLock,
  onAddClick,
  onCredentialChange,
  onCreateCredential,
  onCancelAdd,
  onOpenCredential,
  showBackupForm,
  backupPassword,
  creatingBackup,
  backupMessage,
  onBackupPasswordChange,
  onBackupClick,
  onCreateBackup,
  onCancelBackup,
  showRestoreForm,
  restorePassword,
  restoringBackup,
  onRestorePasswordChange,
  onRestoreClick,
  onRestoreBackup,
  onCancelRestore,
}: VaultScreenProps) {
  const filteredCredentials = credentials.filter((item) => {
    const query = search.toLowerCase();

    return (
      item.title.toLowerCase().includes(query) ||
      (item.website ?? "").toLowerCase().includes(query) ||
      (item.username ?? "").toLowerCase().includes(query)
    );
  });

  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand">
          <span className="brand-icon">◆</span>
          <span>Vault</span>
        </div>

        <button className="lock-button" onClick={onLock}>
          Lock vault
        </button>
      </header>

      <section className="vault-content">
        <div className="page-heading">
          <div>
            <h1>My passwords</h1>
            <p>Your saved credentials</p>
          </div>

          <div className="heading-actions">
            <span className="credential-count">
              {credentials.length} saved
            </span>

            <button className="add-button" type="button" onClick={onAddClick}>
              + Add new
            </button>

            <button
              className="backup-button"
              type="button"
              onClick={onBackupClick}
            >
              Create Backup
            </button>

            <button
              className="backup-button"
              type="button"
              onClick={onRestoreClick}
            >
              Restore Backup
            </button>
          </div>
        </div>

        {showBackupForm && (
          <form className="credential-form" onSubmit={onCreateBackup}>
            <h2>Create encrypted backup</h2>

            <p className="backup-description">
              Enter your master password to verify your identity
              and create an encrypted backup of your vault.
            </p>

            <label htmlFor="backup-password">Master password</label>

            <input
              id="backup-password"
              type="password"
              placeholder="Enter your master password"
              value={backupPassword}
              onChange={(e) => onBackupPasswordChange(e.target.value)}
              disabled={creatingBackup}
              autoFocus
            />

            <div className="form-actions">
              <button
                type="button"
                className="cancel-button"
                disabled={creatingBackup}
                onClick={onCancelBackup}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="primary-button"
                disabled={creatingBackup}
              >
                {creatingBackup ? "Creating backup..." : "Save Backup"}
              </button>
            </div>
          </form>
        )}

        {showRestoreForm && (
          <form className="credential-form" onSubmit={onRestoreBackup}>
            <h2>Restore encrypted backup</h2>

            <p className="backup-description">
              Enter the master password used when the backup was created.
              Your current vault will be replaced by the selected backup.
            </p>

            <label htmlFor="restore-password">Master password</label>

            <input
              id="restore-password"
              type="password"
              placeholder="Enter your master password"
              value={restorePassword}
              onChange={(e) => onRestorePasswordChange(e.target.value)}
              disabled={restoringBackup}
              autoFocus
            />

            <div className="form-actions">
              <button
                type="button"
                className="cancel-button"
                disabled={restoringBackup}
                onClick={onCancelRestore}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="primary-button"
                disabled={restoringBackup}
              >
                {restoringBackup ? "Restoring..." : "Choose Backup"}
              </button>
            </div>
          </form>
        )}

        {backupMessage && (
          <p className="success-message">{backupMessage}</p>
        )}

        {showAddForm && (
          <form className="credential-form" onSubmit={onCreateCredential}>
            <h2>New credential</h2>

            <label htmlFor="credential-title">Title *</label>
            <input
              id="credential-title"
              type="text"
              placeholder="e.g. Google"
              value={newCredential.title}
              onChange={(e) =>
                onCredentialChange({
                  ...newCredential,
                  title: e.target.value,
                })
              }
              disabled={savingCredential}
              autoFocus
            />

            <label htmlFor="credential-website">Website</label>
            <input
              id="credential-website"
              type="text"
              placeholder="https://example.com"
              value={newCredential.website ?? ""}
              onChange={(e) =>
                onCredentialChange({
                  ...newCredential,
                  website: e.target.value,
                })
              }
              disabled={savingCredential}
            />

            <label htmlFor="credential-username">Username / Email</label>
            <input
              id="credential-username"
              type="text"
              placeholder="Enter username or email"
              value={newCredential.username ?? ""}
              onChange={(e) =>
                onCredentialChange({
                  ...newCredential,
                  username: e.target.value,
                })
              }
              disabled={savingCredential}
            />

            <label htmlFor="credential-password">Password *</label>
            <input
              id="credential-password"
              type="password"
              placeholder="Enter password"
              value={newCredential.password}
              onChange={(e) =>
                onCredentialChange({
                  ...newCredential,
                  password: e.target.value,
                })
              }
              disabled={savingCredential}
            />

            <label htmlFor="credential-notes">Notes</label>
            <textarea
              id="credential-notes"
              placeholder="Additional information..."
              value={newCredential.notes ?? ""}
              onChange={(e) =>
                onCredentialChange({
                  ...newCredential,
                  notes: e.target.value,
                })
              }
              disabled={savingCredential}
              rows={3}
            />

            <div className="form-actions">
              <button
                type="button"
                className="cancel-button"
                disabled={savingCredential}
                onClick={onCancelAdd}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="primary-button"
                disabled={savingCredential}
              >
                {savingCredential ? "Saving..." : "Save credential"}
              </button>
            </div>
          </form>
        )}

        <input
          className="search-input"
          type="search"
          placeholder="Search credentials..."
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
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
              <button
                className="credential-card"
                key={item.id}
                type="button"
                onClick={() => onOpenCredential(item.id)}
                disabled={openingCredentialId !== null}
              >
                <div className="credential-icon">◆</div>

                <div className="credential-info">
                  <h2>{item.title}</h2>
                  <p>{item.website || item.username || "No details"}</p>
                </div>

                <span className="card-arrow">
                  {openingCredentialId === item.id ? "..." : "›"}
                </span>
              </button>
            ))}
          </div>
        )}
      </section>
    </main>
  );
}
