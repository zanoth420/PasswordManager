import { version } from "../../src-tauri/tauri.conf.json";
import BackupForm from "../components/BackupForm";
import ChangeMasterPasswordForm from "../components/ChangeMasterPasswordForm";
import Message from "../components/Message";
import RestoreForm from "../components/RestoreForm";
import Brand from "../components/Brand";
import type { useBackups } from "../hooks/useBackups";
import type { useMasterPasswordChange } from "../hooks/useMasterPasswordChange";

type SettingsScreenProps = {
  backups: ReturnType<typeof useBackups>;
  masterPassword: ReturnType<typeof useMasterPasswordChange>;
  error: string;
  onReset: () => void;
};

export default function SettingsScreen({
  backups,
  masterPassword,
  error,
  onReset,
}: SettingsScreenProps) {
  const backupOpen = backups.showBackupForm || backups.showRestoreForm;
  const busy =
    backups.creatingBackup ||
    backups.restoringBackup ||
    masterPassword.changingMasterPassword;

  function openForm(show: (open: boolean) => void) {
    onReset();
    show(true);
  }

  return (
    <section className="page settings-page">
      <div className="page-heading">
        <h1>Settings</h1>
      </div>

      {!backupOpen && !masterPassword.showPasswordChangeForm && (
        <Message variant="error" text={error} />
      )}

      <section className="panel detail-section">
        <h2>Security</h2>
        {masterPassword.showPasswordChangeForm ? (
          <ChangeMasterPasswordForm
            errors={masterPassword.fieldErrors}
            currentPassword={masterPassword.currentMasterPassword}
            newPassword={masterPassword.newMasterPassword}
            confirmPassword={masterPassword.confirmNewMasterPassword}
            busy={masterPassword.changingMasterPassword}
            onCurrentPasswordChange={masterPassword.setCurrentMasterPassword}
            onNewPasswordChange={masterPassword.setNewMasterPassword}
            onConfirmPasswordChange={masterPassword.setConfirmNewMasterPassword}
            onSubmit={masterPassword.handleChangeMasterPassword}
            onCancel={onReset}
          />
        ) : (
          <div className="settings-row">
            Master password
            <button
              type="button"
              className="btn btn-secondary btn-sm"
              aria-label="Change master password"
              disabled={busy}
              onClick={() => openForm(masterPassword.setShowPasswordChangeForm)}
            >
              Change
            </button>
          </div>
        )}
        <div aria-live="polite">
          {masterPassword.showPasswordChangeForm && <Message variant="error" text={error} />}
          <Message variant="success" text={masterPassword.passwordChangeMessage} />
        </div>
      </section>

      <section className="panel detail-section">
        <h2>Backups</h2>
        {backups.showBackupForm ? (
          <BackupForm
            password={backups.backupPassword}
            busy={backups.creatingBackup}
            onPasswordChange={backups.setBackupPassword}
            onSubmit={backups.handleCreateBackup}
            onCancel={onReset}
          />
        ) : backups.showRestoreForm ? (
          <RestoreForm
            password={backups.restorePassword}
            busy={backups.restoringBackup}
            onPasswordChange={backups.setRestorePassword}
            onSubmit={backups.handleRestoreBackup}
            onCancel={onReset}
          />
        ) : (
          <>
            <div className="settings-row">
              Save an encrypted copy of this vault.
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                disabled={busy}
                onClick={() => openForm(backups.setShowBackupForm)}
              >
                Create encrypted backup
              </button>
            </div>
            <div className="settings-row">
              Replace this vault with a saved copy.
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                disabled={busy}
                onClick={() => openForm(backups.setShowRestoreForm)}
              >
                Restore backup
              </button>
            </div>
          </>
        )}
        <div aria-live="polite">
          {backupOpen && <Message variant="error" text={error} />}
          <Message variant="success" text={backups.backupMessage} />
        </div>
      </section>

      <section className="panel detail-section">
        <h2>About</h2>
        <div className="settings-row">
          <Brand />
          <span className="muted">Version {version}</span>
        </div>
      </section>
    </section>
  );
}
