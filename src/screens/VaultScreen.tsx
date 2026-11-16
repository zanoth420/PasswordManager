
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

        {/* Lock vault button */}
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

            {/* Add new credential button */}
            <button className="add-button" type="button" onClick={onAddClick}>
              + Add new
            </button>

            {/* Create backup button */}
            <button
              className="backup-button"
              type="button"
              onClick={onBackupClick}
            >
              Create Backup
            </button>

            {/* Restore backup button */}
            <button
              className="backup-button"
              type="button"
              onClick={onRestoreClick}
            >
              Restore Backup
            </button>

            {/* Change master password button */}
            <button
              className="backup-button"
              type="button"
              onClick={onPasswordChangeClick}
            >
              Change Master Password
            </button>
          </div>
        </div>
          <PasswordGenerator
            onCopyPassword={onCopyGeneratedPassword}
            onUsePassword={onUseGeneratedPassword}
          />
        

        {/* Create backup form */}
        {showBackupForm && (
          <form className="credential-form" onSubmit={onCreateBackup}>
            <h2>Create encrypted backup</h2>

            <p className="backup-description">
              Enter the master password that was active when this backup
              was created. Changing your current vault password does not
              change the password protecting older backups.
            </p>

            <p className="backup-description">
              Your current vault will be replaced by the selected backup.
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
              {/* Cancel backup button */}
              <button
                type="button"
                className="cancel-button"
                disabled={creatingBackup}
                onClick={onCancelBackup}
              >
                Cancel
              </button>

              {/* Save backup button */}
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

        {/* Restore backup form */}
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
              {/* Cancel restore button */}
              <button
                type="button"
                className="cancel-button"
                disabled={restoringBackup}
                onClick={onCancelRestore}
              >
                Cancel
              </button>

              {/* Choose backup button */}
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

        {/* Change master password form */}
        {showPasswordChangeForm && (
          <form
            className="credential-form"
            onSubmit={onChangeMasterPassword}
          >
            <h2>Change master password</h2>

            <p className="backup-description">
              Enter your current password and choose a new master password.
            </p>

            <label htmlFor="current-master-password">
              Current master password
            </label>

            <input
              id="current-master-password"
              type="password"
              autoComplete="current-password"
              placeholder="Enter current master password"
              value={currentMasterPassword}
              onChange={(e) =>
                onCurrentMasterPasswordChange(e.target.value)
              }
              disabled={changingMasterPassword}
              autoFocus
            />

            <label htmlFor="new-master-password">
              New master password
            </label>

            <input
              id="new-master-password"
              type="password"
              autoComplete="new-password"
              placeholder="Enter new master password"
              value={newMasterPassword}
              onChange={(e) =>
                onNewMasterPasswordChange(e.target.value)
              }
              disabled={changingMasterPassword}
            />

            <label htmlFor="confirm-new-master-password">
              Confirm new master password
            </label>

            <input
              id="confirm-new-master-password"
              type="password"
              autoComplete="new-password"
              placeholder="Confirm new master password"
              value={confirmNewMasterPassword}
              onChange={(e) =>
                onConfirmNewMasterPasswordChange(e.target.value)
              }
              disabled={changingMasterPassword}
            />

            <div className="form-actions">
              {/* Cancel password change button */}
              <button
                type="button"
                className="cancel-button"
                disabled={changingMasterPassword}
                onClick={onCancelPasswordChange}
              >
                Cancel
              </button>

              {/* Confirm password change button */}
              <button
                type="submit"
                className="primary-button"
                disabled={changingMasterPassword}
              >
                {changingMasterPassword
                  ? "Changing password..."
                  : "Change Password"}
              </button>
            </div>
          </form>
        )}

        {/* Password change success message */}
        {passwordChangeMessage && (
          <p className="success-message">{passwordChangeMessage}</p>
        )}

        {/* Backup success message */}
        {backupMessage && (
          <p className="success-message">{backupMessage}</p>
        )}

        {/* Add new credential form */}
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
              {/* Cancel add credential button */}
              <button
                type="button"
                className="cancel-button"
                disabled={savingCredential}
                onClick={onCancelAdd}
              >
                Cancel
              </button>

              {/* Save credential button */}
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

        {/* Search credentials */}
        <input
          className="search-input"
          type="search"
          placeholder="Search credentials..."
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
        />

        {/* Error message */}
        {error && <p className="error-message">{error}</p>}

        {/* Credential list / empty state */}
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
