import { useState } from "react";
import type { FormEvent } from "react";
import type { Credential, CredentialSummary } from "../types/credential";
import BackupForm from "../components/BackupForm";
import ChangeMasterPasswordForm from "../components/ChangeMasterPasswordForm";
import CredentialCard from "../components/CredentialCard";
import CredentialForm from "../components/CredentialForm";
import EmptyState from "../components/EmptyState";
import Message from "../components/Message";
import PasswordGenerator from "../components/PasswordGenerator";
import RestoreForm from "../components/RestoreForm";
import TopBar from "../components/TopBar";

type VaultScreenProps = {
  credentials: CredentialSummary[];
  unreadableCount: number;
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

  // Generated password props
  onCopyGeneratedPassword: (password: string) => void;
  onUseGeneratedPassword: (password: string) => void;
};

export default function VaultScreen({
  credentials,
  unreadableCount,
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

  onCopyGeneratedPassword,
  onUseGeneratedPassword,
}: VaultScreenProps) {
  const [showGenerator, setShowGenerator] = useState(false);

  const query = search.toLowerCase();
  const filteredCredentials = credentials.filter(
    (item) =>
      item.title.toLowerCase().includes(query) ||
      (item.website ?? "").toLowerCase().includes(query) ||
      (item.username ?? "").toLowerCase().includes(query),
  );

  const tools = [
    {
      label: "Password generator",
      active: showGenerator,
      onClick: () => setShowGenerator((current) => !current),
    },
    { label: "Create backup", active: showBackupForm, onClick: onBackupClick },
    {
      label: "Restore backup",
      active: showRestoreForm,
      onClick: onRestoreClick,
    },
    {
      label: "Change master password",
      active: showPasswordChangeForm,
      onClick: onPasswordChangeClick,
    },
  ];

  return (
    <main className="app-shell">
      <TopBar onLock={onLock} />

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
          {tools.map((tool) => (
            <button
              key={tool.label}
              className="btn btn-secondary btn-sm"
              type="button"
              aria-pressed={tool.active}
              onClick={tool.onClick}
            >
              {tool.label}
            </button>
          ))}
        </div>

        <Message variant="error" text={error} />
        <Message
          variant="error"
          text={
            unreadableCount > 0
              ? `${unreadableCount} saved ${
                  unreadableCount === 1 ? "record" : "records"
                } could not be read. The vault data may be damaged or modified.`
              : ""
          }
        />
        <Message variant="success" text={passwordChangeMessage} />
        <Message variant="success" text={backupMessage} />

        {showGenerator && (
          <PasswordGenerator
            onCopyPassword={onCopyGeneratedPassword}
            onUsePassword={(password) => {
              setShowGenerator(false);
              onUseGeneratedPassword(password);
            }}
          />
        )}

        {showBackupForm && (
          <BackupForm
            password={backupPassword}
            busy={creatingBackup}
            onPasswordChange={onBackupPasswordChange}
            onSubmit={onCreateBackup}
            onCancel={onCancelBackup}
          />
        )}

        {showRestoreForm && (
          <RestoreForm
            password={restorePassword}
            busy={restoringBackup}
            onPasswordChange={onRestorePasswordChange}
            onSubmit={onRestoreBackup}
            onCancel={onCancelRestore}
          />
        )}

        {showPasswordChangeForm && (
          <ChangeMasterPasswordForm
            currentPassword={currentMasterPassword}
            newPassword={newMasterPassword}
            confirmPassword={confirmNewMasterPassword}
            busy={changingMasterPassword}
            onCurrentPasswordChange={onCurrentMasterPasswordChange}
            onNewPasswordChange={onNewMasterPasswordChange}
            onConfirmPasswordChange={onConfirmNewMasterPasswordChange}
            onSubmit={onChangeMasterPassword}
            onCancel={onCancelPasswordChange}
          />
        )}

        {showAddForm && (
          <CredentialForm
            idPrefix="new-credential"
            title="New credential"
            submitLabel="Save credential"
            credential={newCredential}
            saving={savingCredential}
            onChange={onCredentialChange}
            onSubmit={onCreateCredential}
            onCancel={onCancelAdd}
          />
        )}

        <input
          className="field"
          type="search"
          placeholder="Search credentials..."
          aria-label="Search credentials"
          autoComplete="off"
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
        />

        {filteredCredentials.length === 0 ? (
          <EmptyState
            title={search ? "No matching credentials" : "Your vault is empty"}
            description={
              search
                ? "Try a different search term."
                : "Your saved credentials will appear here."
            }
          />
        ) : (
          <div className="credential-list">
            {filteredCredentials.map((item) => (
              <CredentialCard
                key={item.id}
                credential={item}
                opening={openingCredentialId === item.id}
                disabled={openingCredentialId !== null}
                onOpen={onOpenCredential}
              />
            ))}
          </div>
        )}
      </section>
    </main>
  );
}
