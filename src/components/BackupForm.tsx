import type { FormEvent } from "react";
import FormActions from "./FormActions";
import FormPanel from "./FormPanel";
import TextField from "./TextField";

type BackupFormProps = {
  password: string;
  busy: boolean;
  onPasswordChange: (value: string) => void;
  onSubmit: (event: FormEvent<HTMLFormElement>) => void;
  onCancel: () => void;
};

export default function BackupForm({
  password,
  busy,
  onPasswordChange,
  onSubmit,
  onCancel,
}: BackupFormProps) {
  return (
    <FormPanel
      title="Create encrypted backup"
      description="Confirm your master password, then choose where to save the backup file. The backup stays protected by this password."
      onSubmit={onSubmit}
    >
      <TextField
        id="backup-password"
        label="Master password"
        type="password"
        autoComplete="current-password"
        placeholder="Enter your master password"
        value={password}
        onChange={onPasswordChange}
        disabled={busy}
        autoFocus
      />

      <FormActions
        busy={busy}
        submitLabel="Save backup"
        busyLabel="Creating backup..."
        onCancel={onCancel}
      />
    </FormPanel>
  );
}
