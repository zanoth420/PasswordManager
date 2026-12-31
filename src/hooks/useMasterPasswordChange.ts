import { useState } from "react";
import type { Dispatch, FormEvent, SetStateAction } from "react";
import { invoke } from "@tauri-apps/api/core";
import { isPasswordRejection } from "../utils/passwordFeedback";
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
  const [fieldErrors, setFieldErrors] = useState<{
    current?: string;
    next?: string;
    confirmation?: string;
  }>({});

  function clearPasswordFields() {
    setFieldErrors({});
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
    setFieldErrors({});

    if (
      !currentMasterPassword ||
      !newMasterPassword ||
      !confirmNewMasterPassword
    ) {
      setFieldErrors({
        current: !currentMasterPassword ? "Enter your current master password." : undefined,
        next: !newMasterPassword ? "Enter a new master password." : undefined,
        confirmation: !confirmNewMasterPassword ? "Confirm the new master password." : undefined,
      });
      return;
    }

    if (!isMasterPasswordLongEnough(newMasterPassword)) {
      setFieldErrors({ next: masterPasswordTooShortMessage });
      return;
    }

    if (newMasterPassword !== confirmNewMasterPassword) {
      setFieldErrors({ confirmation: "The new passwords do not match." });
      return;
    }

    if (currentMasterPassword === newMasterPassword) {
      setFieldErrors({ next: "Choose a password different from your current password." });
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
      if (isPasswordRejection(err)) {
        setFieldErrors({ current: "Incorrect current master password. Try again." });
      } else {
        setError("Unable to change the master password. Check your current password and try again.");
      }
    } finally {
      setChangingMasterPassword(false);
    }
  }

  function handleCancelPasswordChange() {
    clearPasswordFields();
    setShowPasswordChangeForm(false);
    setError("");
  }

  function updateField(setValue: (value: string) => void, value: string) {
    setValue(value);
    if (fieldErrors.current || fieldErrors.next || fieldErrors.confirmation) setFieldErrors({});
    if (passwordChangeMessage) setPasswordChangeMessage("");
  }

  function resetMasterPasswordChange() {
    clearPasswordFields();
    setPasswordChangeMessage("");
    setShowPasswordChangeForm(false);
  }

  return {
    showPasswordChangeForm,
    setShowPasswordChangeForm,
    fieldErrors,
    currentMasterPassword,
    setCurrentMasterPassword: (value: string) => updateField(setCurrentMasterPassword, value),
    newMasterPassword,
    setNewMasterPassword: (value: string) => updateField(setNewMasterPassword, value),
    confirmNewMasterPassword,
    setConfirmNewMasterPassword: (value: string) => updateField(setConfirmNewMasterPassword, value),
    changingMasterPassword,
    passwordChangeMessage,
    setPasswordChangeMessage,

    handleChangeMasterPassword,
    handleCancelPasswordChange,
    resetMasterPasswordChange,
  };
}
