import { useEffect, useRef, useState } from "react";
import type { FormEvent } from "react";
import type { Credential, CredentialSummary } from "../types/credential";
import BackupForm from "../components/BackupForm";
import ChangeMasterPasswordForm from "../components/ChangeMasterPasswordForm";
import CredentialCard from "../components/CredentialCard";
import CredentialForm from "../components/CredentialForm";
import EmptyState from "../components/EmptyState";
import Message from "../components/Message";
import RestoreForm from "../components/RestoreForm";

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
}: VaultScreenProps) {
  const query = search.toLowerCase();
  const filteredCredentials = credentials.filter(
    (item) =>
      item.title.toLowerCase().includes(query) ||
      (item.website ?? "").toLowerCase().includes(query) ||
      (item.username ?? "").toLowerCase().includes(query),
  );

  const [actionsOpen, setActionsOpen] = useState(false);
  const actions = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!actionsOpen) return;
    function dismiss(event: PointerEvent) {
      if (!actions.current?.contains(event.target as Node)) setActionsOpen(false);
    }
    document.addEventListener("pointerdown", dismiss);
    return () => document.removeEventListener("pointerdown", dismiss);
  }, [actionsOpen]);

  function closeActions() {
    setActionsOpen(false);
    trigger.current?.focus();
  }

  const tools = [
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
    <section className="page vault-list-page">
      <div className="page-heading">
        <div>
          <h1>All passwords</h1>
          <p>{credentials.length} saved {credentials.length === 1 ? "credential" : "credentials"}</p>
        </div>

        <div className="heading-actions">
          <button
            className="btn btn-primary"
            type="button"
            onClick={onAddClick}
          >
            + Add new
          </button>
          <div
            className="vault-actions"
            ref={actions}
            onBlur={(event) => {
              if (!event.currentTarget.contains(event.relatedTarget)) setActionsOpen(false);
            }}
            onKeyDown={(event) => {
              if (event.key === "Escape" && actionsOpen) {
                event.preventDefault();
                closeActions();
                return;
              }
              if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
              event.preventDefault();
              const items = event.currentTarget.querySelectorAll<HTMLButtonElement>(".action-item");
              const index = Array.from(items).indexOf(document.activeElement as HTMLButtonElement);
              const next = event.key === "ArrowDown" ? index + 1 : index <= 0 ? items.length - 1 : index - 1;
              setActionsOpen(true);
              requestAnimationFrame(() => items[next % items.length].focus());
            }}
          >
            <button
              type="button"
              className="btn btn-secondary actions-trigger"
              aria-label="Vault actions"
              aria-expanded={actionsOpen}
              aria-controls="vault-actions"
              ref={trigger}
              onClick={() => setActionsOpen(!actionsOpen)}
            >
              <svg aria-hidden="true" width="24" height="24" viewBox="0 0 24 24" fill="currentColor">
                <circle cx="4.5" cy="12" r="2.25" />
                <circle cx="12" cy="12" r="2.25" />
                <circle cx="19.5" cy="12" r="2.25" />
              </svg>
            </button>
            <div id="vault-actions" className="actions-dropdown" hidden={!actionsOpen}>
              {tools.map((tool) => (
                <button
                  key={tool.label}
                  type="button"
                  className="action-item"
                  aria-pressed={tool.active}
                  onClick={() => {
                    closeActions();
                    tool.onClick();
                  }}
                >
                  {tool.label}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>

      <div className="vault-search">
        <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
          <circle cx="10" cy="10" r="7" />
          <path d="m15 15 6 6" />
        </svg>
        <input
          className="field"
          type="search"
          placeholder="Search credentials..."
          aria-label="Search credentials"
          autoComplete="off"
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
        />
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
  );
}
