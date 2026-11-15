import { useCredentials } from "./hooks/useCredentials";
import { useBackups } from "./hooks/useBackups";

import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

import AuthScreen from "./screens/AuthScreen";
import LoadingScreen from "./screens/LoadingScreen";
import VaultScreen from "./screens/VaultScreen";
import CredentialDetailsScreen from "./screens/CredentialDetailsScreen";


type Screen = "loading" | "create" | "unlock" | "vault";

function App() {
  const [screen, setScreen] = useState<Screen>("loading");
  const [vaultId, setVaultId] = useState<string | null>(null);

  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");



  // Add-credential form state.

  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  const credentialManager = useCredentials(
    screen === "vault",
    setError,
  );

  // destructure block
  const {
    credentials,
    selectedCredential,
    editedCredential,
    showPassword,
    isEditingCredential,
    savingCredential,
    deletingCredential,
    showDeleteConfirmation,
    openingCredentialId,
    search,
    setSearch,
    showAddForm,
    setShowAddForm,
    newCredential,
    setNewCredential,
    setShowPassword,
    setEditedCredential,
    handleOpenCredential,
    handleBackToList,
    handleEditCredential,
    handleCancelEdit,
    handleUpdateCredential,
    handleRequestDelete,
    handleCancelDelete,
    handleDeleteCredential,
    handleCreateCredential,
    resetCredentials,
  } = credentialManager;

  const backupManager = useBackups(
    setError,
    resetCredentials,
    (restoredVaultId) => {
      setVaultId(restoredVaultId);
      setScreen(restoredVaultId ? "unlock" : "create");
    },
  );

  const {
    showBackupForm,
    setShowBackupForm,
    backupPassword,
    setBackupPassword,
    creatingBackup,
    backupMessage,
    setBackupMessage,
    showRestoreForm,
    setShowRestoreForm,
    restorePassword,
    setRestorePassword,
    restoringBackup,
    handleCreateBackup,
    handleRestoreBackup,
    resetBackups,
  } = backupManager;
// deleting cred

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


  async function handleSubmit(event: React.FormEvent) {
    event.preventDefault();
    setError("");

    if (!password) {
      setError("Please enter your master password.");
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
      setBackupMessage("");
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

      resetCredentials();
      resetBackups();
      setPassword("");
      setConfirmPassword("");

      setScreen("unlock");
    } catch {
      setError("Unable to lock the vault.");
    }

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
        backupMessage={backupMessage}
        onPasswordChange={setPassword}
        onConfirmPasswordChange={setConfirmPassword}
        onSubmit={handleSubmit}
      />
    );
  }

if (selectedCredential) {
  return (
    <CredentialDetailsScreen
      credential={selectedCredential}
      editedCredential={editedCredential}
      showPassword={showPassword}
      isEditing={isEditingCredential}
      saving={savingCredential}
      deleting={deletingCredential}
      error={error}
      onTogglePassword={() =>
        setShowPassword((current) => !current)
      }
      onBack={handleBackToList}
      onLock={handleLock}
      onEdit={handleEditCredential}
      onDelete={handleRequestDelete}
      onConfirmDelete={handleDeleteCredential}
      onCancelDelete={handleCancelDelete}
      showDeleteConfirmation={showDeleteConfirmation}
      onEditedCredentialChange={setEditedCredential}
      onSaveEdit={handleUpdateCredential}
      onCancelEdit={handleCancelEdit}
    />
  );
}
  return (
    <VaultScreen
      credentials={credentials}
      search={search}
      error={error}
      showAddForm={showAddForm}
      newCredential={newCredential}
      savingCredential={savingCredential}
      openingCredentialId={openingCredentialId}
      onSearchChange={setSearch}
      onLock={handleLock}
      onAddClick={() => {
        setError("");
        setBackupMessage("");
        setShowBackupForm(false);
        setShowAddForm(true);
        setShowRestoreForm(false);
      }}
      onCredentialChange={setNewCredential}
      onCreateCredential={handleCreateCredential}
      onCancelAdd={() => {
        setNewCredential({
          title: "",
          website: "",
          username: "",
          password: "",
          notes: "",
        });

        setShowAddForm(false);
        setError("");
      }}
      onOpenCredential={handleOpenCredential}
      showBackupForm={showBackupForm}
      backupPassword={backupPassword}
      creatingBackup={creatingBackup}
      backupMessage={backupMessage}
      onBackupPasswordChange={setBackupPassword}
      onBackupClick={() => {
        setError("");
        setBackupMessage("");
        setShowAddForm(false);
        setShowBackupForm((current) => !current);
        setShowRestoreForm(false);
      }}
      onCreateBackup={handleCreateBackup}
      onCancelBackup={() => {
        setBackupPassword("");
        setShowBackupForm(false);
        setError("");
      }}
      showRestoreForm={showRestoreForm}
      restorePassword={restorePassword}
      restoringBackup={restoringBackup}
      onRestorePasswordChange={setRestorePassword}
      onRestoreClick={() => {
        setError("");
        setBackupMessage("");
        setShowAddForm(false);
        setShowBackupForm(false);
        setShowRestoreForm((current) => !current);
      }}
      onRestoreBackup={handleRestoreBackup}
      onCancelRestore={() => {
        setRestorePassword("");
        setShowRestoreForm(false);
        setError("");
      }}
    />
  );
}

export default App;
