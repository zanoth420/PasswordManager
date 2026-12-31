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
import { isPasswordRejection } from "./utils/passwordFeedback";
import {
  isMasterPasswordLongEnough,
  masterPasswordTooShortMessage,
} from "./utils/passwordPolicy";

import AppShell from "./components/AppShell";
import AuthScreen from "./screens/AuthScreen";
import CredentialDetailsScreen from "./screens/CredentialDetailsScreen";
import LoadingScreen from "./screens/LoadingScreen";
import SettingsScreen from "./screens/SettingsScreen";
import VaultScreen from "./screens/VaultScreen";

type Screen = "loading" | "create" | "unlock" | "vault";

function App() {
  const [screen, setScreen] = useState<Screen>("loading");
  const [vaultId, setVaultId] = useState<string | null>(null);

  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");

  const [error, setError] = useState("");
  const [authErrors, setAuthErrors] = useState<{
    password?: string;
    confirmation?: string;
  }>({});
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
    setAuthErrors({});

    if (!password) {
      setAuthErrors({ password: "Enter your master password." });
      return;
    }

    if (screen === "create" && !isMasterPasswordLongEnough(password)) {
      setAuthErrors({ password: masterPasswordTooShortMessage });
      return;
    }

    if (screen === "create" && password !== confirmPassword) {
      setAuthErrors({
        confirmation: confirmPassword
          ? "Passwords do not match."
          : "Confirm your master password.",
      });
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
      if (screen === "unlock" && isPasswordRejection(err)) {
        setAuthErrors({ password: "Incorrect master password. Try again." });
      } else {
        setError(screen === "create"
          ? "Unable to create the vault. Please try again."
          : "Unable to unlock the vault. Check your master password and try again.");
      }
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

  function resetSettings() {
    backups.resetBackups();
    masterPassword.handleCancelPasswordChange();
    masterPassword.setPasswordChangeMessage("");
  }

  if (screen === "loading") {
    return <LoadingScreen />;
  }

  if (screen === "create" || screen === "unlock") {
    return (
      <AuthScreen
        key={screen}
        isCreating={screen === "create"}
        password={password}
        confirmPassword={confirmPassword}
        error={error}
        fieldErrors={authErrors}
        busy={busy}
        backupMessage={backups.backupMessage}
        onPasswordChange={(value) => {
          setPassword(value);
          if (authErrors.password || authErrors.confirmation) setAuthErrors({});
        }}
        onConfirmPasswordChange={(value) => {
          setConfirmPassword(value);
          if (authErrors.confirmation) setAuthErrors({});
        }}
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
        credentials.setShowAddForm(true);
      }}
      onCredentialChange={credentials.setNewCredential}
      onCreateCredential={credentials.handleCreateCredential}
      onCancelAdd={() => {
        credentials.setNewCredential({ ...emptyCredential });
        credentials.setShowAddForm(false);
        setError("");
      }}
      onOpenCredential={credentials.handleOpenCredential}
    />
  );

  return (
    <AppShell
      onLock={handleLock}
      error={error}
      detailId={credentials.selectedCredentialId}
      onResetSettings={resetSettings}
      settings={
        <SettingsScreen
          backups={backups}
          masterPassword={masterPassword}
          error={error}
          onReset={resetSettings}
        />
      }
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
        credentials.setNewCredential((current) => ({
          ...current,
          password: generatedPassword,
        }));
        credentials.setShowAddForm(true);
      }}
    >
      {workspace}
    </AppShell>
  );
}

export default App;
