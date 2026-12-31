import type { FormEvent } from "react";
import FormActions from "./FormActions";
import FormPanel from "./FormPanel";
import PasswordField from "./PasswordField";
import { lengthFeedback, matchFeedback } from "../utils/passwordFeedback";
import { MIN_MASTER_PASSWORD_LENGTH } from "../utils/passwordPolicy";

type ChangeMasterPasswordFormProps = {
  currentPassword: string;
  newPassword: string;
  confirmPassword: string;
  errors: { current?: string; next?: string; confirmation?: string };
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
  errors,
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
      <PasswordField
        id="current-master-password"
        label="Current master password"
        error={errors.current}
        autoComplete="current-password"
        placeholder="Enter current master password"
        value={currentPassword}
        onChange={onCurrentPasswordChange}
        disabled={busy}
        autoFocus
      />

      <PasswordField
        id="new-master-password"
        label="New master password"
        error={errors.next}
        feedback={lengthFeedback(newPassword)}
        autoComplete="new-password"
        placeholder="Enter new master password"
        value={newPassword}
        onChange={onNewPasswordChange}
        disabled={busy}
      />

      <PasswordField
        id="confirm-new-master-password"
        label="Confirm new master password"
        error={errors.confirmation}
        feedback={matchFeedback(newPassword, confirmPassword)}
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
