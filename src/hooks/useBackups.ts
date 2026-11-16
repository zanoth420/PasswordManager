
import { useState } from "react";
import type { Dispatch, SetStateAction, FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";

export function useBackups(
  setError: Dispatch<SetStateAction<string>>,
  resetCredentials: () => void,
  onRestoreComplete: (vaultId: string | null) => void,
) {
  const [showBackupForm, setShowBackupForm] = useState(false);
  const [backupPassword, setBackupPassword] = useState("");
  const [creatingBackup, setCreatingBackup] = useState(false);
  const [backupMessage, setBackupMessage] = useState("");

  const [showRestoreForm, setShowRestoreForm] = useState(false);
  const [restorePassword, setRestorePassword] = useState("");
  const [restoringBackup, setRestoringBackup] = useState(false);

  async function handleCreateBackup(
    event: FormEvent<HTMLFormElement>,
  ) {
    event.preventDefault();
    setError("");
    setBackupMessage("");

    if (!backupPassword) {
      setError("Please enter your master password.");
      return;
    }

    setCreatingBackup(true);

    try {
      const saved = await invoke<boolean>("create_backup", {
        masterPassword: backupPassword,
      });

      setBackupMessage(
        saved
          ? "Encrypted backup saved successfully."
          : "Backup cancelled.",
      );

      setShowBackupForm(false);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to create backup.",
      );
    } finally {
      setBackupPassword("");
      setCreatingBackup(false);
    }
  }

  async function handleRestoreBackup(
    event: FormEvent<HTMLFormElement>,
  ) {
    event.preventDefault();
    setError("");
    setBackupMessage("");

    if (!restorePassword) {
      setError("Enter the master password that was active when this backup was created.");
      return;
    }

    setRestoringBackup(true);

    try {
      await invoke("lock_vault");
      resetCredentials();

      const restored = await invoke<boolean>("restore_backup", {
        masterPassword: restorePassword,
      });

      const existingId = await invoke<string | null>(
        "get_existing_vault",
      );

      onRestoreComplete(existingId);

      setBackupMessage(
        restored
          ? "Backup restored successfully. Unlock your vault to continue."
          : "Restore cancelled. Your vault remains locked.",
      );

      setShowRestoreForm(false);
    } catch (err) {
      try {
        const existingId = await invoke<string | null>(
          "get_existing_vault",
        );

        onRestoreComplete(existingId);
      } catch {
        onRestoreComplete(null);
      }

      setError(
        typeof err === "string"
          ? err
          : "Unable to restore the backup.",
      );
    } finally {
      setRestorePassword("");
      setRestoringBackup(false);
    }
  }

  function resetBackups() {
    setBackupPassword("");
    setShowBackupForm(false);
    setCreatingBackup(false);
    setBackupMessage("");

    setRestorePassword("");
    setShowRestoreForm(false);
    setRestoringBackup(false);
  }

  return {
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
  };
}
