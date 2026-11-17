
import { useEffect, useRef, useState } from "react";
import type { Dispatch, SetStateAction, FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { errorMessage } from "../utils/errors";

import { emptyCredential } from "../types/credential";
import type {
  Credential,
  CredentialList,
  CredentialSummary,
} from "../types/credential";

export function useCredentials(
  isVaultOpen: boolean,
  setError: Dispatch<SetStateAction<string>>,
) {
  // Invalidates outstanding requests when credentials are reset.
  const requestGeneration = useRef(0);

  const [credentials, setCredentials] = useState<CredentialSummary[]>([]);
  const [unreadableCount, setUnreadableCount] = useState(0);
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

  function isCurrentRequest(generation: number) {
    return generation === requestGeneration.current;
  }

  async function refreshCredentials(generation: number) {
    const result = await invoke<CredentialList>("list_credentials");

    if (!isCurrentRequest(generation)) return;

    setCredentials(result.credentials);
    setUnreadableCount(result.unreadableCount);
  }

  useEffect(() => {
    if (!isVaultOpen) return;

    const generation = requestGeneration.current;
    let cancelled = false;

    async function loadCredentials() {
      try {
        const result = await invoke<CredentialList>("list_credentials");

        if (cancelled || !isCurrentRequest(generation)) return;

        setCredentials(result.credentials);
        setUnreadableCount(result.unreadableCount);
      } catch {
        if (cancelled || !isCurrentRequest(generation)) return;

        setError("Unable to load your credentials.");
      }
    }

    loadCredentials();

    return () => {
      cancelled = true;
    };
  }, [isVaultOpen, setError]);

  async function handleOpenCredential(id: string) {
    const generation = requestGeneration.current;

    setError("");
    setShowPassword(false);
    setIsEditingCredential(false);
    setOpeningCredentialId(id);

    try {
      const result = await invoke<Credential>("get_credential", {
        credentialId: id,
      });

      if (!isCurrentRequest(generation)) return;

      setSelectedCredential(result);
      setSelectedCredentialId(id);
    } catch (err) {
      if (!isCurrentRequest(generation)) return;

      setError(errorMessage(err, "Unable to open this credential."));
    } finally {
      if (isCurrentRequest(generation)) {
        setOpeningCredentialId(null);
      }
    }
  }

  function handleBackToList() {
    setSelectedCredential(null);
    setSelectedCredentialId(null);
    setIsEditingCredential(false);
    setEditedCredential({ ...emptyCredential });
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

    const generation = requestGeneration.current;

    setSavingCredential(true);

    try {
      await invoke("update_credential", {
        credentialId: selectedCredentialId,
        credential: updatedCredential,
      });

      if (!isCurrentRequest(generation)) return;

      await refreshCredentials(generation);

      if (!isCurrentRequest(generation)) return;

      setSelectedCredential(updatedCredential);
      setIsEditingCredential(false);
      setEditedCredential({ ...emptyCredential });
      setShowPassword(false);
    } catch (err) {
      if (!isCurrentRequest(generation)) return;

      setError(errorMessage(err, "Unable to update the credential."));
    } finally {
      if (isCurrentRequest(generation)) {
        setSavingCredential(false);
      }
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

    const generation = requestGeneration.current;

    setDeletingCredential(true);
    setError("");

    try {
      await invoke("delete_credential", {
        credentialId: selectedCredentialId,
      });

      if (!isCurrentRequest(generation)) return;

      await refreshCredentials(generation);

      if (!isCurrentRequest(generation)) return;

      setSelectedCredential(null);
      setSelectedCredentialId(null);
      setEditedCredential({ ...emptyCredential });
      setShowPassword(false);
      setIsEditingCredential(false);
      setShowDeleteConfirmation(false);
    } catch (err) {
      if (!isCurrentRequest(generation)) return;

      setError(errorMessage(err, "Unable to delete the credential."));
    } finally {
      if (isCurrentRequest(generation)) {
        setDeletingCredential(false);
      }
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

    const generation = requestGeneration.current;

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

      if (!isCurrentRequest(generation)) return;

      await refreshCredentials(generation);

      if (!isCurrentRequest(generation)) return;

      setNewCredential({ ...emptyCredential });
      setShowAddForm(false);
    } catch (err) {
      if (!isCurrentRequest(generation)) return;

      setError(errorMessage(err, "Unable to save the credential."));
    } finally {
      if (isCurrentRequest(generation)) {
        setSavingCredential(false);
      }
    }
  }

  function resetCredentials() {
    // Invalidate every outstanding credential request.
    requestGeneration.current += 1;

    setCredentials([]);
    setUnreadableCount(0);
    setSelectedCredential(null);
    setSelectedCredentialId(null);

    setIsEditingCredential(false);
    setEditedCredential({ ...emptyCredential });

    setDeletingCredential(false);
    setShowDeleteConfirmation(false);
    setShowPassword(false);
    setOpeningCredentialId(null);

    setSearch("");

    setShowAddForm(false);
    setNewCredential({ ...emptyCredential });
    setSavingCredential(false);
  }

  return {
    credentials,
    unreadableCount,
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
