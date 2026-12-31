import type { FormEvent } from "react";
import type { Credential } from "../types/credential";
import FormActions from "./FormActions";
import FormPanel from "./FormPanel";
import PasswordField from "./PasswordField";
import TextField from "./TextField";

type CredentialFormProps = {
  // Prefix for input ids so the add and edit forms never clash.
  idPrefix: string;
  title: string;
  submitLabel: string;
  credential: Credential;
  saving: boolean;
  onChange: (credential: Credential) => void;
  onSubmit: (event: FormEvent<HTMLFormElement>) => void;
  onCancel: () => void;
};

// Shared form for creating and editing a credential.
export default function CredentialForm({
  idPrefix,
  title,
  submitLabel,
  credential,
  saving,
  onChange,
  onSubmit,
  onCancel,
}: CredentialFormProps) {
  function update(field: keyof Credential, value: string) {
    onChange({ ...credential, [field]: value });
  }

  // Vault fields must never be saved by WebView2 form autofill, which
  // would store them unencrypted. Autofill is also disabled for the whole
  // window in tauri.conf.json; this is a second layer.
  return (
    <FormPanel title={title} onSubmit={onSubmit}>
      <TextField
        id={`${idPrefix}-title`}
        label="Title *"
        placeholder="e.g. Google"
        value={credential.title}
        onChange={(value) => update("title", value)}
        disabled={saving}
        autoComplete="off"
        autoFocus
      />

      <TextField
        id={`${idPrefix}-website`}
        label="Website"
        placeholder="https://example.com"
        value={credential.website ?? ""}
        onChange={(value) => update("website", value)}
        disabled={saving}
        autoComplete="off"
      />

      <TextField
        id={`${idPrefix}-username`}
        label="Username / Email"
        placeholder="Enter username or email"
        value={credential.username ?? ""}
        onChange={(value) => update("username", value)}
        disabled={saving}
        autoComplete="off"
      />

      <PasswordField
        id={`${idPrefix}-password`}
        label="Password *"
        placeholder="Enter password"
        value={credential.password}
        onChange={(value) => update("password", value)}
        disabled={saving}
        autoComplete="off"
      />

      <TextField
        id={`${idPrefix}-notes`}
        label="Notes"
        placeholder="Additional information..."
        value={credential.notes ?? ""}
        onChange={(value) => update("notes", value)}
        disabled={saving}
        autoComplete="off"
        multiline
      />

      <FormActions
        busy={saving}
        submitLabel={submitLabel}
        busyLabel="Saving..."
        onCancel={onCancel}
      />
    </FormPanel>
  );
}
