
import { useCredentials } from "./hooks/useCredentials";
import { useBackups } from "./hooks/useBackups";

import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  clear,
  readText,
  writeSecret,
} from "@tauri-apps/plugin-clipboard-manager";

import "./App.css";

import AuthScreen from "./screens/AuthScreen";
import LoadingScreen from "./screens/LoadingScreen";
import VaultScreen from "./screens/VaultScreen";
import CredentialDetailsScreen from "./screens/CredentialDetailsScreen";

type Screen = "loading" | "create" | "unlock" | "vault";

const INACTIVITY_TIMEOUT_MS = 5 * 60 * 1000;
const CLIPBOARD_TIMEOUT_MS = 30 * 1000;

function App() {
  const [screen, setScreen] = useState<Screen>("loading");
  const [vaultId, setVaultId] = useState<string | null>(null);

  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");

  const [showPasswordChangeForm, setShowPasswordChangeForm] = useState(false);
  const [currentMasterPassword, setCurrentMasterPassword] = useState("");
  const [newMasterPassword, setNewMasterPassword] = useState("");
  const [confirmNewMasterPassword, setConfirmNewMasterPassword] = useState("");
  const [changingMasterPassword, setChangingMasterPassword] = useState(false);
  const [passwordChangeMessage, setPasswordChangeMessage] = useState("");

  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  // Clipboard state is kept outside React rendering.
  const clipboardTimerRef = useRef<number | null>(null);
  const copiedPasswordRef = useRef<string | null>(null);
  const clipboardOperationRef = useRef(0);
  const clipboardWritePromiseRef = useRef<Promise<void>>(Promise.resolve());

  const credentialManager = useCredentials(
    screen === "vault",
    setError,
  );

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

  // Clears the clipboard only if it still contains our copied password.
  async function clearCopiedPassword() {
    const copiedPassword = copiedPasswordRef.current;

    if (clipboardTimerRef.current !== null) {
      window.clearTimeout(clipboardTimerRef.current);
      clipboardTimerRef.current = null;
    }

    copiedPasswordRef.current = null;

    if (copiedPassword === null) {
      return;
    }

    try {
      const currentClipboard = await readText();

      if (currentClipboard === copiedPassword) {
        await clear();
      }
    } catch {
      // If clipboard access fails, do not risk clearing unknown contents.
    }
  }

  // Invalidates pending copies, waits for any active write, then cleans up.
  async function clearClipboardOnExit() {
    clipboardOperationRef.current += 1;

    try {
      await clipboardWritePromiseRef.current;
    } catch {
      // Continue with cleanup even if the previous write failed.
    }

    await clearCopiedPassword();
  }

  // Copies the selected credential password as sensitive clipboard content.
  async function handleCopyPassword(passwordToCopy: string) {
    
    const operationId = ++clipboardOperationRef.current;
    const previousPassword = copiedPasswordRef.current;

    if (clipboardTimerRef.current !== null) {
      window.clearTimeout(clipboardTimerRef.current);
      clipboardTimerRef.current = null;
    }

    copiedPasswordRef.current = passwordToCopy;

    const writePromise = writeSecret(passwordToCopy);
    clipboardWritePromiseRef.current = writePromise;

    try {
      await writePromise;

      if (operationId !== clipboardOperationRef.current) {
        return;
      }

      copiedPasswordRef.current = passwordToCopy;

      clipboardTimerRef.current = window.setTimeout(() => {
        void clearCopiedPassword();
      }, CLIPBOARD_TIMEOUT_MS);

      setError("");
    } catch {
      if (operationId === clipboardOperationRef.current) {
        copiedPasswordRef.current = previousPassword;
        setError("Unable to copy password to clipboard.");
      }
    }
  }

  // Check whether a vault already exists when the application starts.
  useEffect(() => {
    async function checkVault() {
      try {
        const existingId = await invoke<string | null>(
          "get_existing_vault",
        );

        setVaultId(existingId);
        setScreen(existingId ? "unlock" : "create");
      } catch {
        setError("Unable to access the local database.");
      }
    }

    checkVault();
  }, []);

  // Best-effort clipboard cleanup when the application unmounts.
  useEffect(() => {
    return () => {
      void clearClipboardOnExit();
    };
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
          : "The operation failed. Please try again.",
      );
    } finally {
      setBusy(false);
    }
  }

  async function handleChangeMasterPassword(
    event: React.FormEvent<HTMLFormElement>,
  ) {
    event.preventDefault();
    setError("");
    setPasswordChangeMessage("");

    if (
      !currentMasterPassword ||
      !newMasterPassword ||
      !confirmNewMasterPassword
    ) {
      setError("Please fill in all password fields.");
      return;
    }

    if (newMasterPassword !== confirmNewMasterPassword) {
      setError("The new passwords do not match.");
      return;
    }

    if (currentMasterPassword === newMasterPassword) {
      setError(
        "Your new password must be different from your current password.",
      );
      return;
    }

    setChangingMasterPassword(true);

    try {
      await invoke("change_master_password", {
        currentPassword: currentMasterPassword,
        newPassword: newMasterPassword,
      });

      setCurrentMasterPassword("");
      setNewMasterPassword("");
      setConfirmNewMasterPassword("");

      setPasswordChangeMessage("Master password changed successfully.");
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to change master password. Please try again.",
      );
    } finally {
      setChangingMasterPassword(false);
    }
  }

  async function handleLock() {
    await clearClipboardOnExit();

    try {
      await invoke("lock_vault");

      resetCredentials();
      resetBackups();
      setPassword("");
      setConfirmPassword("");
      setCurrentMasterPassword("");
      setNewMasterPassword("");
      setConfirmNewMasterPassword("");
      setPasswordChangeMessage("");
      setScreen("unlock");
      setShowPasswordChangeForm(false);
    } catch {
      setError("Unable to lock the vault.");
    }
  }

  const handleLockRef = useRef(handleLock);

  // Keep the latest lock handler available to the inactivity timer.
  useEffect(() => {
    handleLockRef.current = handleLock;
  });

  // Automatically lock the vault after five minutes without activity.
  useEffect(() => {
    if (screen !== "vault") return;

    let timeoutId: number | undefined;
    let lastActivity = Date.now();
    let lockRequested = false;

    function checkInactivity() {
      if (lockRequested) return;

      if (timeoutId !== undefined) {
        window.clearTimeout(timeoutId);
      }

      const elapsed = Date.now() - lastActivity;
      const remaining = INACTIVITY_TIMEOUT_MS - elapsed;

      if (remaining <= 0) {
        lockRequested = true;
        void handleLockRef.current();
        return;
      }

      timeoutId = window.setTimeout(checkInactivity, remaining);
    }

    function resetInactivityTimer() {
      if (lockRequested) return;

      lastActivity = Date.now();

      if (timeoutId !== undefined) {
        window.clearTimeout(timeoutId);
      }

      timeoutId = window.setTimeout(
        checkInactivity,
        INACTIVITY_TIMEOUT_MS,
      );
    }

    function handleVisibilityChange() {
      if (document.visibilityState === "visible") {
        checkInactivity();
      }
    }

    const activityEvents = [
      "mousedown",
      "mousemove",
      "keydown",
      "scroll",
      "touchstart",
      "wheel",
    ] as const;

    activityEvents.forEach((event) => {
      window.addEventListener(event, resetInactivityTimer);
    });

    document.addEventListener(
      "visibilitychange",
      handleVisibilityChange,
    );

    resetInactivityTimer();

    return () => {
      if (timeoutId !== undefined) {
        window.clearTimeout(timeoutId);
      }

      activityEvents.forEach((event) => {
        window.removeEventListener(event, resetInactivityTimer);
      });

      document.removeEventListener(
        "visibilitychange",
        handleVisibilityChange,
      );
    };
  }, [screen]);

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
        onCopyPassword={() => {
          if (selectedCredential) {
            void handleCopyPassword(selectedCredential.password);
          }
        }}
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
      onCopyGeneratedPassword={(generatedPassword) => {
        void handleCopyPassword(generatedPassword);
      }}
      onUseGeneratedPassword={(generatedPassword) => {
        setError("");
        setBackupMessage("");
        setPasswordChangeMessage("");

        setShowBackupForm(false);
        setShowRestoreForm(false);
        setShowPasswordChangeForm(false);

        setNewCredential((current) => ({
          ...current,
          password: generatedPassword,
        }));

        setShowAddForm(true);
      }}
      onAddClick={() => {
        setError("");
        setBackupMessage("");
        setShowBackupForm(false);
        setShowAddForm(true);
        setShowRestoreForm(false);
        setShowPasswordChangeForm(false);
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
        setShowPasswordChangeForm(false);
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
        setShowPasswordChangeForm(false);
      }}
      onRestoreBackup={handleRestoreBackup}
      onCancelRestore={() => {
        setRestorePassword("");
        setShowRestoreForm(false);
        setError("");
      }}
      showPasswordChangeForm={showPasswordChangeForm}
      currentMasterPassword={currentMasterPassword}
      newMasterPassword={newMasterPassword}
      confirmNewMasterPassword={confirmNewMasterPassword}
      changingMasterPassword={changingMasterPassword}
      passwordChangeMessage={passwordChangeMessage}
      onCurrentMasterPasswordChange={setCurrentMasterPassword}
      onNewMasterPasswordChange={setNewMasterPassword}
      onConfirmNewMasterPasswordChange={setConfirmNewMasterPassword}
      onPasswordChangeClick={() => {
        setError("");
        setPasswordChangeMessage("");
        setShowAddForm(false);
        setShowBackupForm(false);
        setShowRestoreForm(false);
        setShowPasswordChangeForm((current) => !current);
      }}
      onChangeMasterPassword={handleChangeMasterPassword}
      onCancelPasswordChange={() => {
        setCurrentMasterPassword("");
        setNewMasterPassword("");
        setConfirmNewMasterPassword("");
        setShowPasswordChangeForm(false);
        setError("");
      }}

      
    />
  );
}

export default App;
