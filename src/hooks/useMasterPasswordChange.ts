import { useState } from "react";
import type { Dispatch, FormEvent, SetStateAction } from "react";
import { invoke } from "@tauri-apps/api/core";
import { errorMessage } from "../utils/errors";
import {
  isMasterPasswordLongEnough,
  masterPasswordTooShortMessage,
} from "../utils/passwordPolicy";

export function useMasterPasswordChange(
  setError: Dispatch<SetStateAction<string>>,
) {
  const [showPasswordChangeForm, setShowPasswordChangeForm] = useState(false);
  const [currentMasterPassword, setCurrentMasterPassword] = useState("");
  const [newMasterPassword, setNewMasterPassword] = useState("");
  const [confirmNewMasterPassword, setConfirmNewMasterPassword] = useState("");
  const [changingMasterPassword, setChangingMasterPassword] = useState(false);
  const [passwordChangeMessage, setPasswordChangeMessage] = useState("");

  function clearPasswordFields() {
    setCurrentMasterPassword("");
    setNewMasterPassword("");
    setConfirmNewMasterPassword("");
  }

  async function handleChangeMasterPassword(
    event: FormEvent<HTMLFormElement>,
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

    if (!isMasterPasswordLongEnough(newMasterPassword)) {
      setError(masterPasswordTooShortMessage);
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

      clearPasswordFields();
      setPasswordChangeMessage("Master password changed successfully.");
    } catch (err) {
      setError(
        errorMessage(err, "Unable to change master password. Please try again."),
      );
    } finally {
      setChangingMasterPassword(false);
    }
  }

  function handleCancelPasswordChange() {
    clearPasswordFields();
    setShowPasswordChangeForm(false);
    setError("");
  }

  function resetMasterPasswordChange() {
    clearPasswordFields();
    setPasswordChangeMessage("");
    setShowPasswordChangeForm(false);
  }

  return {
    showPasswordChangeForm,
    setShowPasswordChangeForm,
    currentMasterPassword,
    setCurrentMasterPassword,
    newMasterPassword,
    setNewMasterPassword,
    confirmNewMasterPassword,
    setConfirmNewMasterPassword,
    changingMasterPassword,
    passwordChangeMessage,
    setPasswordChangeMessage,

    handleChangeMasterPassword,
    handleCancelPasswordChange,
    resetMasterPasswordChange,
  };
}
