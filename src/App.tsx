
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

  // Stores the credential currently opened by the user.
  const [selectedCredential, setSelectedCredential] =
    useState<Credential | null>(null);

  // Controls whether the selected password is visible.
  const [showPassword, setShowPassword] = useState(false);

  // Tracks which credential is currently being fetched.
  const [openingCredentialId, setOpeningCredentialId] =
    useState<string | null>(null);

  const [search, setSearch] = useState("");

  // Controls whether the add-credential form is visible.
  const [showAddForm, setShowAddForm] = useState(false);

  // Holds the credential currently being entered.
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

  // Load safe credential summaries after the vault is unlocked.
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

    if (screen === "create") {
      if (password !== confirmPassword) {
        setError("The passwords do not match.");
        return;
      }
    }

    setBusy(true);

    try {
      if (screen === "create") {
        // Create the vault and unlock it immediately.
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
      // Clear decrypted credential details when locking.
      setSelectedCredential(null);
      setShowPassword(false);
      setPassword("");
      setConfirmPassword("");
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
    // Fetch and decrypt only the credential the user selected.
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
  // Clear decrypted data when leaving the details screen.
  setSelectedCredential(null);
  setShowPassword(false);
  setError("");
}

  async function handleCreateCredential(event: React.FormEvent) {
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
    // Send the credential to Rust for encryption and database storage.
    await invoke<string>("create_credential", {
      credential: {
        ...newCredential,
        title,
        website: newCredential.website?.trim() || null,
        username: newCredential.username?.trim() || null,
        notes: newCredential.notes?.trim() || null,
      },
    });

    // Refresh the credential list after saving.
    const result = await invoke<CredentialSummary[]>("list_credentials");
    setCredentials(result);

    // Clear sensitive form data after a successful save.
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
  // Show the details screen when a credential is selected.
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
  />

);
}

export default App;
