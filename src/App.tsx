
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

import AuthScreen from "./screens/AuthScreen";
import LoadingScreen from "./screens/LoadingScreen";
import VaultScreen from "./screens/VaultScreen";
import CredentialDetailsScreen from "./screens/CredentialDetailsScreen";

import type {
  Credential,
  CredentialSummary,
} from "./types/credential";

type Screen = "loading" | "create" | "unlock" | "vault";

function App() {
  const [screen, setScreen] = useState<Screen>("loading");
  const [vaultId, setVaultId] = useState<string | null>(null);

  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");

  const [credentials, setCredentials] = useState<CredentialSummary[]>([]);

  const [selectedCredential, setSelectedCredential] =
    useState<Credential | null>(null);

  const [showPassword, setShowPassword] = useState(false);

  const [openingCredentialId, setOpeningCredentialId] =
    useState<string | null>(null);

  const [search, setSearch] = useState("");

  // Backup form state.
  const [showBackupForm, setShowBackupForm] = useState(false);
  const [backupPassword, setBackupPassword] = useState("");
  const [creatingBackup, setCreatingBackup] = useState(false);
  const [backupMessage, setBackupMessage] = useState("");

  // Add-credential form state.
  const [showAddForm, setShowAddForm] = useState(false);

  const [newCredential, setNewCredential] = useState<Credential>({
    title: "",
    website: "",
    username: "",
    password: "",
    notes: "",
  });

  const [savingCredential, setSavingCredential] = useState(false);

  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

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

  // Load credential summaries after the vault is unlocked.
  useEffect(() => {
    if (screen !== "vault") return;

    async function loadCredentials() {
      try {
        const result = await invoke<CredentialSummary[]>(
          "list_credentials"
        );

        setCredentials(result);
      } catch {
        setError("Unable to load your credentials.");
      }
    }

    loadCredentials();
  }, [screen]);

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

      setCredentials([]);
      setSelectedCredential(null);
      setShowPassword(false);

      setPassword("");
      setConfirmPassword("");

      setBackupPassword("");
      setShowBackupForm(false);
      setCreatingBackup(false);
      setBackupMessage("");

      setSearch("");
      setError("");

      setNewCredential({
        title: "",
        website: "",
        username: "",
        password: "",
        notes: "",
      });

      setShowAddForm(false);
      setScreen("unlock");
    } catch {
      setError("Unable to lock the vault.");
    }
  }

  async function handleOpenCredential(id: string) {
    setError("");
    setShowPassword(false);
    setOpeningCredentialId(id);

    try {
      const result = await invoke<Credential>("get_credential", {
        credentialId: id,
      });

      setSelectedCredential(result);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to open this credential."
      );
    } finally {
      setOpeningCredentialId(null);
    }
  }

  function handleBackToList() {
    setSelectedCredential(null);
    setShowPassword(false);
    setError("");
  }

  async function handleCreateCredential(
    event: React.FormEvent<HTMLFormElement>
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

      const result = await invoke<CredentialSummary[]>(
        "list_credentials"
      );

      setCredentials(result);

      setNewCredential({
        title: "",
        website: "",
        username: "",
        password: "",
        notes: "",
      });

      setShowAddForm(false);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to save the credential."
      );
    } finally {
      setSavingCredential(false);
    }
  }

  async function handleCreateBackup(
    event: React.FormEvent<HTMLFormElement>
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
          : "Backup cancelled."
      );

      setShowBackupForm(false);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to create backup."
      );
    } finally {
      setBackupPassword("");
      setCreatingBackup(false);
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
        showPassword={showPassword}
        onTogglePassword={() =>
          setShowPassword((current) => !current)
        }
        onBack={handleBackToList}
        onLock={handleLock}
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
      }}
      onCreateBackup={handleCreateBackup}
      onCancelBackup={() => {
        setBackupPassword("");
        setShowBackupForm(false);
        setError("");
      }}
    />
  );
}

export default App;
