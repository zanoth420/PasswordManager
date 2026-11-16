import { useState } from "react";
import type { FormEvent } from "react";
import type { Credential, CredentialSummary } from "../types/credential";
import PasswordGenerator from "../components/PasswordGenerator";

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

  // Backup props
  showBackupForm: boolean;
  backupPassword: string;
  creatingBackup: boolean;
  backupMessage: string;
  onBackupPasswordChange: (value: string) => void;
  onBackupClick: () => void;
  onCreateBackup: (event: FormEvent<HTMLFormElement>) => void;
  onCancelBackup: () => void;

  // Restore backup props
  showRestoreForm: boolean;
  restorePassword: string;
  restoringBackup: boolean;
  onRestorePasswordChange: (value: string) => void;
  onRestoreClick: () => void;
  onRestoreBackup: (event: FormEvent<HTMLFormElement>) => void;
  onCancelRestore: () => void;

  // Change master password props
  showPasswordChangeForm: boolean;
  currentMasterPassword: string;
  newMasterPassword: string;
  confirmNewMasterPassword: string;
  changingMasterPassword: boolean;
  passwordChangeMessage: string;
  onCurrentMasterPasswordChange: (value: string) => void;
  onNewMasterPasswordChange: (value: string) => void;
  onConfirmNewMasterPasswordChange: (value: string) => void;
  onPasswordChangeClick: () => void;
  onChangeMasterPassword: (event: FormEvent<HTMLFormElement>) => void;
  onCancelPasswordChange: () => void;

  // Generated Password
  onCopyGeneratedPassword: (password: string) => void;
  onUseGeneratedPassword: (password: string) => void;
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

  // Backup props
  showBackupForm,
  backupPassword,
  creatingBackup,
  backupMessage,
  onBackupPasswordChange,
  onBackupClick,
  onCreateBackup,
  onCancelBackup,

  // Restore backup props
  showRestoreForm,
  restorePassword,
  restoringBackup,
  onRestorePasswordChange,
  onRestoreClick,
  onRestoreBackup,
  onCancelRestore,

  // Change master password props
  showPasswordChangeForm,
  currentMasterPassword,
  newMasterPassword,
  confirmNewMasterPassword,
  changingMasterPassword,
  passwordChangeMessage,
  onCurrentMasterPasswordChange,
  onNewMasterPasswordChange,
  onConfirmNewMasterPasswordChange,
  onPasswordChangeClick,
  onChangeMasterPassword,
  onCancelPasswordChange,

  // Generate Password
  onCopyGeneratedPassword,
  onUseGeneratedPassword,
}: VaultScreenProps) {
  const [showGenerator, setShowGenerator] = useState(false);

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

        <button className="btn btn-secondary" type="button" onClick={onLock}>
          Lock vault
        </button>
      </header>

      <section className="page">
        <div className="page-heading">
          <div>
            <h1>My passwords</h1>
            <p>Your saved credentials</p>
          </div>

          <div className="heading-actions">
            <span className="credential-count">
              {credentials.length} saved
            </span>

            <button
              className="btn btn-primary"
              type="button"
              onClick={onAddClick}
            >
              + Add new
            </button>
          </div>
        </div>

        <div className="toolbar">
          <button
            className="btn btn-secondary btn-sm"
            type="button"
            aria-pressed={showGenerator}
            onClick={() => setShowGenerator((current) => !current)}
          >
            Password generator
          </button>

          <button
            className="btn btn-secondary btn-sm"
            type="button"
            aria-pressed={showBackupForm}
            onClick={onBackupClick}
          >
            Create backup
          </button>

          <button
            className="btn btn-secondary btn-sm"
            type="button"
            aria-pressed={showRestoreForm}
            onClick={onRestoreClick}
          >
            Restore backup
          </button>

          <button
            className="btn btn-secondary btn-sm"
            type="button"
            aria-pressed={showPasswordChangeForm}
            onClick={onPasswordChangeClick}
          >
            Change master password
          </button>
        </div>

        {error && <p className="message message-error">{error}</p>}

        {passwordChangeMessage && (
          <p className="message message-success">{passwordChangeMessage}</p>
        )}

        {backupMessage && (
          <p className="message message-success">{backupMessage}</p>
        )}

        {showGenerator && (
          <PasswordGenerator
            onCopyPassword={onCopyGeneratedPassword}
            onUsePassword={(password) => {
              setShowGenerator(false);
              onUseGeneratedPassword(password);
            }}
          />
        )}

        {/* Create backup form */}
        {showBackupForm && (
          <form className="panel form" onSubmit={onCreateBackup}>
            <div className="panel-header">
              <div>
                <h2>Create encrypted backup</h2>
                <p>
                  Confirm your master password, then choose where to save
                  the backup file. The backup stays protected by this
                  password.
                </p>
              </div>
            </div>

            <div className="form-field">
              <label htmlFor="backup-password" className="field-label">
                Master password
              </label>

              <input
                id="backup-password"
                className="field"
                type="password"
                placeholder="Enter your master password"
                value={backupPassword}
                onChange={(e) => onBackupPasswordChange(e.target.value)}
                disabled={creatingBackup}
                autoFocus
              />
            </div>

            <div className="form-actions">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={creatingBackup}
                onClick={onCancelBackup}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="btn btn-primary"
                disabled={creatingBackup}
              >
                {creatingBackup ? "Creating backup..." : "Save backup"}
              </button>
            </div>
          </form>
        )}

        {/* Restore backup form */}
        {showRestoreForm && (
          <form className="panel form" onSubmit={onRestoreBackup}>
            <div className="panel-header">
              <div>
                <h2>Restore encrypted backup</h2>
                <p>
                  Enter the master password that was active when the backup
                  was created. Your current vault will be replaced by the
                  selected backup.
                </p>
              </div>
            </div>

            <div className="form-field">
              <label htmlFor="restore-password" className="field-label">
                Backup master password
              </label>

              <input
                id="restore-password"
                className="field"
                type="password"
                placeholder="Enter the backup's master password"
                value={restorePassword}
                onChange={(e) => onRestorePasswordChange(e.target.value)}
                disabled={restoringBackup}
                autoFocus
              />
            </div>

            <div className="form-actions">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={restoringBackup}
                onClick={onCancelRestore}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="btn btn-primary"
                disabled={restoringBackup}
              >
                {restoringBackup ? "Restoring..." : "Choose backup"}
              </button>
            </div>
          </form>
        )}

        {/* Change master password form */}
        {showPasswordChangeForm && (
          <form className="panel form" onSubmit={onChangeMasterPassword}>
            <div className="panel-header">
              <div>
                <h2>Change master password</h2>
                <p>
                  Enter your current password and choose a new master
                  password.
                </p>
              </div>
            </div>

            <div className="form-field">
              <label htmlFor="current-master-password" className="field-label">
                Current master password
              </label>

              <input
                id="current-master-password"
                className="field"
                type="password"
                autoComplete="current-password"
                placeholder="Enter current master password"
                value={currentMasterPassword}
                onChange={(e) => onCurrentMasterPasswordChange(e.target.value)}
                disabled={changingMasterPassword}
                autoFocus
              />
            </div>

            <div className="form-field">
              <label htmlFor="new-master-password" className="field-label">
                New master password
              </label>

              <input
                id="new-master-password"
                className="field"
                type="password"
                autoComplete="new-password"
                placeholder="Enter new master password"
                value={newMasterPassword}
                onChange={(e) => onNewMasterPasswordChange(e.target.value)}
                disabled={changingMasterPassword}
              />
            </div>

            <div className="form-field">
              <label
                htmlFor="confirm-new-master-password"
                className="field-label"
              >
                Confirm new master password
              </label>

              <input
                id="confirm-new-master-password"
                className="field"
                type="password"
                autoComplete="new-password"
                placeholder="Confirm new master password"
                value={confirmNewMasterPassword}
                onChange={(e) =>
                  onConfirmNewMasterPasswordChange(e.target.value)
                }
                disabled={changingMasterPassword}
              />
            </div>

            <div className="form-actions">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={changingMasterPassword}
                onClick={onCancelPasswordChange}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="btn btn-primary"
                disabled={changingMasterPassword}
              >
                {changingMasterPassword
                  ? "Changing password..."
                  : "Change password"}
              </button>
            </div>
          </form>
        )}

        {/* Add new credential form */}
        {showAddForm && (
          <form className="panel form" onSubmit={onCreateCredential}>
            <div className="panel-header">
              <h2>New credential</h2>
            </div>

            <div className="form-field">
              <label htmlFor="credential-title" className="field-label">
                Title *
              </label>
              <input
                id="credential-title"
                className="field"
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
            </div>

            <div className="form-field">
              <label htmlFor="credential-website" className="field-label">
                Website
              </label>
              <input
                id="credential-website"
                className="field"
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
            </div>

            <div className="form-field">
              <label htmlFor="credential-username" className="field-label">
                Username / Email
              </label>
              <input
                id="credential-username"
                className="field"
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
            </div>

            <div className="form-field">
              <label htmlFor="credential-password" className="field-label">
                Password *
              </label>
              <input
                id="credential-password"
                className="field"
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
            </div>

            <div className="form-field">
              <label htmlFor="credential-notes" className="field-label">
                Notes
              </label>
              <textarea
                id="credential-notes"
                className="field"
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
            </div>

            <div className="form-actions">
              <button
                type="button"
                className="btn btn-secondary"
                disabled={savingCredential}
                onClick={onCancelAdd}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="btn btn-primary"
                disabled={savingCredential}
              >
                {savingCredential ? "Saving..." : "Save credential"}
              </button>
            </div>
          </form>
        )}

        <input
          className="field"
          type="search"
          placeholder="Search credentials..."
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
        />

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
                <div className="credential-icon">
                  {item.title.charAt(0).toUpperCase()}
                </div>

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
