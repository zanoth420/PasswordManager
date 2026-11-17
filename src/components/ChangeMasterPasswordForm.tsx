import type { FormEvent } from "react";
import FormActions from "./FormActions";
import FormPanel from "./FormPanel";
import TextField from "./TextField";
import { MIN_MASTER_PASSWORD_LENGTH } from "../utils/passwordPolicy";

type ChangeMasterPasswordFormProps = {
  currentPassword: string;
  newPassword: string;
  confirmPassword: string;
  busy: boolean;
  onCurrentPasswordChange: (value: string) => void;
  onNewPasswordChange: (value: string) => void;
  onConfirmPasswordChange: (value: string) => void;
  onSubmit: (event: FormEvent<HTMLFormElement>) => void;
  onCancel: () => void;
};

export default function ChangeMasterPasswordForm({
  currentPassword,
  newPassword,
  confirmPassword,
  busy,
  onCurrentPasswordChange,
  onNewPasswordChange,
  onConfirmPasswordChange,
  onSubmit,
  onCancel,
}: ChangeMasterPasswordFormProps) {
  return (
    <FormPanel
      title="Change master password"
      description={`Enter your current password and choose a new master password of at least ${MIN_MASTER_PASSWORD_LENGTH} characters.`}
      onSubmit={onSubmit}
    >
      <TextField
        id="current-master-password"
        label="Current master password"
        type="password"
        autoComplete="current-password"
        placeholder="Enter current master password"
        value={currentPassword}
        onChange={onCurrentPasswordChange}
        disabled={busy}
        autoFocus
      />

      <TextField
        id="new-master-password"
        label="New master password"
        type="password"
        autoComplete="new-password"
        placeholder="Enter new master password"
        value={newPassword}
        onChange={onNewPasswordChange}
        disabled={busy}
      />

      <TextField
        id="confirm-new-master-password"
        label="Confirm new master password"
        type="password"
        autoComplete="new-password"
        placeholder="Confirm new master password"
        value={confirmPassword}
        onChange={onConfirmPasswordChange}
        disabled={busy}
      />

      <FormActions
        busy={busy}
        submitLabel="Change password"
        busyLabel="Changing password..."
        onCancel={onCancel}
      />
    </FormPanel>
  );
}
