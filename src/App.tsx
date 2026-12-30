import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";

import "./App.css";

import { useAutoLock } from "./hooks/useAutoLock";
import { useBackups } from "./hooks/useBackups";
import { useClipboard } from "./hooks/useClipboard";
import { useCredentials } from "./hooks/useCredentials";
import { useMasterPasswordChange } from "./hooks/useMasterPasswordChange";
import { emptyCredential } from "./types/credential";
import { errorMessage } from "./utils/errors";
import {
  isMasterPasswordLongEnough,
  masterPasswordTooShortMessage,
} from "./utils/passwordPolicy";

import AppShell from "./components/AppShell";
import AuthScreen from "./screens/AuthScreen";
import CredentialDetailsScreen from "./screens/CredentialDetailsScreen";
import LoadingScreen from "./screens/LoadingScreen";
import VaultScreen from "./screens/VaultScreen";

type Screen = "loading" | "create" | "unlock" | "vault";
type VaultPanel = "add" | "backup" | "restore" | "password";

function App() {
  const [screen, setScreen] = useState<Screen>("loading");
  const [vaultId, setVaultId] = useState<string | null>(null);

  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");

  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  const credentials = useCredentials(screen === "vault", setError);
  const backups = useBackups(setError, credentials.resetCredentials, (id) => {
    setVaultId(id);
    setScreen(id ? "unlock" : "create");
  });
  const masterPassword = useMasterPasswordChange(setError);
  const clipboard = useClipboard(setError);

  // Check whether a vault already exists when the application starts.
  useEffect(() => {
    async function checkVault() {
      try {
        // A reloaded webview starts with no UI state, but the Rust session
        // may still be unlocked. Lock it so the UI never shows the unlock
        // screen while the vault key is still held in memory.
        await invoke("lock_vault");

        const existingId = await invoke<string | null>("get_existing_vault");

        setVaultId(existingId);
        setScreen(existingId ? "unlock" : "create");
      } catch {
        setError("Unable to access the local database.");
      }
    }

    checkVault();
  }, []);

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setError("");

    if (!password) {
      setError("Please enter your master password.");
      return;
    }

    if (screen === "create" && !isMasterPasswordLongEnough(password)) {
      setError(masterPasswordTooShortMessage);
      return;
    }

    if (screen === "create" && password !== confirmPassword) {
      setError("The passwords do not match.");
      return;
    }

    setBusy(true);

    try {
      if (screen === "create") {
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
      backups.setBackupMessage("");
      setScreen("vault");
    } catch (err) {
      setError(errorMessage(err, "The operation failed. Please try again."));
    } finally {
      setBusy(false);
    }
  }

  async function handleLock() {
    await clipboard.clearClipboardOnExit();

    try {
      await invoke("lock_vault");

      credentials.resetCredentials();
      backups.resetBackups();
      masterPassword.resetMasterPasswordChange();
      setPassword("");
      setConfirmPassword("");
      setScreen("unlock");
    } catch {
      setError("Unable to lock the vault.");
    }
  }

  // Automatically lock the vault after five minutes without activity.
  useAutoLock(screen === "vault", handleLock);

  // Opens one vault panel (toggling it closed if requested) and hides the rest.
  function showPanel(panel: VaultPanel, toggle: boolean) {
    const isOpen = {
      add: credentials.showAddForm,
      backup: backups.showBackupForm,
      restore: backups.showRestoreForm,
      password: masterPassword.showPasswordChangeForm,
    }[panel];

    const open = toggle ? !isOpen : true;

    credentials.setShowAddForm(open && panel === "add");
    backups.setShowBackupForm(open && panel === "backup");
    backups.setShowRestoreForm(open && panel === "restore");
    masterPassword.setShowPasswordChangeForm(open && panel === "password");
  }

  if (screen === "loading") {
    return <LoadingScreen />;
  }

  if (screen === "create" || screen === "unlock") {
    return (
      <AuthScreen
        isCreating={screen === "create"}
        password={password}
        confirmPassword={confirmPassword}
        error={error}
        busy={busy}
        backupMessage={backups.backupMessage}
        onPasswordChange={setPassword}
        onConfirmPasswordChange={setConfirmPassword}
        onSubmit={handleSubmit}
      />
    );
  }

  const { selectedCredential } = credentials;

  const workspace = selectedCredential ? (
    <CredentialDetailsScreen
      credential={selectedCredential}
      editedCredential={credentials.editedCredential}
      showPassword={credentials.showPassword}
      isEditing={credentials.isEditingCredential}
      saving={credentials.savingCredential}
      deleting={credentials.deletingCredential}
      error={error}
      showDeleteConfirmation={credentials.showDeleteConfirmation}
      onTogglePassword={() =>
        credentials.setShowPassword((current) => !current)
      }
      onCopyPassword={() => {
        void clipboard.copyPassword(selectedCredential.password);
      }}
      onBack={credentials.handleBackToList}
      onEdit={credentials.handleEditCredential}
      onDelete={credentials.handleRequestDelete}
      onConfirmDelete={credentials.handleDeleteCredential}
      onCancelDelete={credentials.handleCancelDelete}
      onEditedCredentialChange={credentials.setEditedCredential}
      onSaveEdit={credentials.handleUpdateCredential}
      onCancelEdit={credentials.handleCancelEdit}
    />
  ) : (
    <VaultScreen
      credentials={credentials.credentials}
      unreadableCount={credentials.unreadableCount}
      search={credentials.search}
      error={error}
      showAddForm={credentials.showAddForm}
      newCredential={credentials.newCredential}
      savingCredential={credentials.savingCredential}
      openingCredentialId={credentials.openingCredentialId}
      onSearchChange={credentials.setSearch}
      onAddClick={() => {
        setError("");
        backups.setBackupMessage("");
        showPanel("add", false);
      }}
      onCredentialChange={credentials.setNewCredential}
      onCreateCredential={credentials.handleCreateCredential}
      onCancelAdd={() => {
        credentials.setNewCredential({ ...emptyCredential });
        credentials.setShowAddForm(false);
        setError("");
      }}
      onOpenCredential={credentials.handleOpenCredential}
      showBackupForm={backups.showBackupForm}
      backupPassword={backups.backupPassword}
      creatingBackup={backups.creatingBackup}
      backupMessage={backups.backupMessage}
      onBackupPasswordChange={backups.setBackupPassword}
      onBackupClick={() => {
        setError("");
        backups.setBackupMessage("");
        showPanel("backup", true);
      }}
      onCreateBackup={backups.handleCreateBackup}
      onCancelBackup={() => {
        backups.setBackupPassword("");
        backups.setShowBackupForm(false);
        setError("");
      }}
      showRestoreForm={backups.showRestoreForm}
      restorePassword={backups.restorePassword}
      restoringBackup={backups.restoringBackup}
      onRestorePasswordChange={backups.setRestorePassword}
      onRestoreClick={() => {
        setError("");
        backups.setBackupMessage("");
        showPanel("restore", true);
      }}
      onRestoreBackup={backups.handleRestoreBackup}
      onCancelRestore={() => {
        backups.setRestorePassword("");
        backups.setShowRestoreForm(false);
        setError("");
      }}
      showPasswordChangeForm={masterPassword.showPasswordChangeForm}
      currentMasterPassword={masterPassword.currentMasterPassword}
      newMasterPassword={masterPassword.newMasterPassword}
      confirmNewMasterPassword={masterPassword.confirmNewMasterPassword}
      changingMasterPassword={masterPassword.changingMasterPassword}
      passwordChangeMessage={masterPassword.passwordChangeMessage}
      onCurrentMasterPasswordChange={masterPassword.setCurrentMasterPassword}
      onNewMasterPasswordChange={masterPassword.setNewMasterPassword}
      onConfirmNewMasterPasswordChange={
        masterPassword.setConfirmNewMasterPassword
      }
      onPasswordChangeClick={() => {
        setError("");
        masterPassword.setPasswordChangeMessage("");
        showPanel("password", true);
      }}
      onChangeMasterPassword={masterPassword.handleChangeMasterPassword}
      onCancelPasswordChange={masterPassword.handleCancelPasswordChange}
    />
  );

  return (
    <AppShell
      onLock={handleLock}
      error={error}
      detailId={credentials.selectedCredentialId}
      onBack={credentials.handleBackToList}
      navigatingDisabled={
        credentials.openingCredentialId !== null ||
        credentials.savingCredential ||
        credentials.deletingCredential ||
        backups.restoringBackup ||
        backups.creatingBackup ||
        masterPassword.changingMasterPassword
      }
      onCopyGeneratedPassword={(generatedPassword) => {
        void clipboard.copyPassword(generatedPassword);
      }}
      onUseGeneratedPassword={(generatedPassword) => {
        setError("");
        backups.setBackupMessage("");
        masterPassword.setPasswordChangeMessage("");
        credentials.setNewCredential((current) => ({
          ...current,
          password: generatedPassword,
        }));
        showPanel("add", false);
      }}
    >
      {workspace}
    </AppShell>
  );
}

export default App;
