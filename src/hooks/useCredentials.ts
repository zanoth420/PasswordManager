
import { useEffect, useState } from "react";
import type { Dispatch, SetStateAction, FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";

import type {
  Credential,
  CredentialSummary,
} from "../types/credential";

const emptyCredential: Credential = {
  title: "",
  website: "",
  username: "",
  password: "",
  notes: "",
};

export function useCredentials(
  isVaultOpen: boolean,
  setError: Dispatch<SetStateAction<string>>,
) {
  const [credentials, setCredentials] = useState<CredentialSummary[]>([]);
  const [selectedCredential, setSelectedCredential] =
    useState<Credential | null>(null);
  const [selectedCredentialId, setSelectedCredentialId] =
    useState<string | null>(null);

  const [isEditingCredential, setIsEditingCredential] = useState(false);
  const [editedCredential, setEditedCredential] =
    useState<Credential>({ ...emptyCredential });

  const [deletingCredential, setDeletingCredential] = useState(false);
  const [showDeleteConfirmation, setShowDeleteConfirmation] = useState(false);
  const [showPassword, setShowPassword] = useState(false);
  const [openingCredentialId, setOpeningCredentialId] =
    useState<string | null>(null);

  const [search, setSearch] = useState("");

  const [showAddForm, setShowAddForm] = useState(false);
  const [newCredential, setNewCredential] =
    useState<Credential>({ ...emptyCredential });
  const [savingCredential, setSavingCredential] = useState(false);

  async function refreshCredentials() {
    const result = await invoke<CredentialSummary[]>("list_credentials");
    setCredentials(result);
  }

  useEffect(() => {
    if (!isVaultOpen) return;

    async function loadCredentials() {
      try {
        const result = await invoke<CredentialSummary[]>("list_credentials");
        setCredentials(result);
      } catch {
        setError("Unable to load your credentials.");
      }
    }

    loadCredentials();
  }, [isVaultOpen,setError]);

  async function handleOpenCredential(id: string) {
    setError("");
    setShowPassword(false);
    setIsEditingCredential(false);
    setOpeningCredentialId(id);

    try {
      const result = await invoke<Credential>("get_credential", {
        credentialId: id,
      });

      setSelectedCredential(result);
      setSelectedCredentialId(id);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to open this credential.",
      );
    } finally {
      setOpeningCredentialId(null);
    }
  }

  function handleBackToList() {
    setSelectedCredential(null);
    setSelectedCredentialId(null);
    setIsEditingCredential(false);
    setShowPassword(false);
    setError("");
  }

  function handleEditCredential() {
    if (!selectedCredential) return;

    setEditedCredential({ ...selectedCredential });
    setIsEditingCredential(true);
    setShowPassword(false);
    setError("");
  }

  function handleCancelEdit() {
    setIsEditingCredential(false);
    setEditedCredential({ ...emptyCredential });
    setError("");
  }

  async function handleUpdateCredential(
    event: FormEvent<HTMLFormElement>,
  ) {
    event.preventDefault();
    setError("");

    if (!selectedCredentialId) return;

    const title = editedCredential.title.trim();

    if (!title) {
      setError("Please enter a title.");
      return;
    }

    if (!editedCredential.password) {
      setError("Please enter a password.");
      return;
    }

    const updatedCredential: Credential = {
      ...editedCredential,
      title,
      website: editedCredential.website?.trim() || null,
      username: editedCredential.username?.trim() || null,
      notes: editedCredential.notes?.trim() || null,
    };

    setSavingCredential(true);

    try {
      await invoke("update_credential", {
        credentialId: selectedCredentialId,
        credential: updatedCredential,
      });

      await refreshCredentials();

      setSelectedCredential(updatedCredential);
      setIsEditingCredential(false);
      setShowPassword(false);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to update the credential.",
      );
    } finally {
      setSavingCredential(false);
    }
  }

  function handleRequestDelete() {
    setShowDeleteConfirmation(true);
    setError("");
  }

  function handleCancelDelete() {
    setShowDeleteConfirmation(false);
    setError("");
  }

  async function handleDeleteCredential() {
    if (!selectedCredentialId || deletingCredential) return;

    setDeletingCredential(true);
    setError("");

    try {
      await invoke("delete_credential", {
        credentialId: selectedCredentialId,
      });

      await refreshCredentials();

      setSelectedCredential(null);
      setSelectedCredentialId(null);
      setShowPassword(false);
      setIsEditingCredential(false);
      setShowDeleteConfirmation(false);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to delete the credential.",
      );
    } finally {
      setDeletingCredential(false);
    }
  }

  async function handleCreateCredential(
    event: FormEvent<HTMLFormElement>,
  ) {
    event.preventDefault();
    setError("");

    const title = newCredential.title.trim();

    if (!title) {
      setError("Please enter a title.");
      return;
    }

    if (!newCredential.password) {
      setError("Please enter a password.");
      return;
    }

    setSavingCredential(true);

    try {
      await invoke<string>("create_credential", {
        credential: {
          ...newCredential,
          title,
          website: newCredential.website?.trim() || null,
          username: newCredential.username?.trim() || null,
          notes: newCredential.notes?.trim() || null,
        },
      });

      await refreshCredentials();

      setNewCredential({ ...emptyCredential });
      setShowAddForm(false);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to save the credential.",
      );
    } finally {
      setSavingCredential(false);
    }
  }

  function resetCredentials() {
    setCredentials([]);
    setSelectedCredential(null);
    setSelectedCredentialId(null);
    setIsEditingCredential(false);
    setShowPassword(false);
    setSearch("");
    setNewCredential({ ...emptyCredential });
    setShowAddForm(false);
  }

  return {
    credentials,
    selectedCredential,
    selectedCredentialId,
    isEditingCredential,
    editedCredential,
    setEditedCredential,
    deletingCredential,
    showDeleteConfirmation,
    showPassword,
    setShowPassword,
    openingCredentialId,
    search,
    setSearch,
    showAddForm,
    setShowAddForm,
    newCredential,
    setNewCredential,
    savingCredential,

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
  };
}
