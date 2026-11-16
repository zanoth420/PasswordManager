import type { FormEvent } from "react";
import FormActions from "./FormActions";
import FormPanel from "./FormPanel";
import TextField from "./TextField";

type RestoreFormProps = {
  password: string;
  busy: boolean;
  onPasswordChange: (value: string) => void;
  onSubmit: (event: FormEvent<HTMLFormElement>) => void;
  onCancel: () => void;
};

export default function RestoreForm({
  password,
  busy,
  onPasswordChange,
  onSubmit,
  onCancel,
}: RestoreFormProps) {
  return (
    <FormPanel
      title="Restore encrypted backup"
      description="Enter the master password that was active when the backup was created. Your current vault will be replaced by the selected backup."
      onSubmit={onSubmit}
    >
      <TextField
        id="restore-password"
        label="Backup master password"
        type="password"
        placeholder="Enter the backup's master password"
        value={password}
        onChange={onPasswordChange}
        disabled={busy}
        autoFocus
      />

      <FormActions
        busy={busy}
        submitLabel="Choose backup"
        busyLabel="Restoring..."
        onCancel={onCancel}
      />
    </FormPanel>
  );
}
