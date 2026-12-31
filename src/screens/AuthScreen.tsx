import type { FormEvent } from "react";
import Brand from "../components/Brand";
import Message from "../components/Message";
import PasswordField from "../components/PasswordField";
import { lengthFeedback, matchFeedback } from "../utils/passwordFeedback";
import { MIN_MASTER_PASSWORD_LENGTH } from "../utils/passwordPolicy";

type AuthScreenProps = {
  isCreating: boolean;
  password: string;
  confirmPassword: string;
  error: string;
  fieldErrors: { password?: string; confirmation?: string };
  busy: boolean;
  backupMessage: string;
  onPasswordChange: (value: string) => void;
  onConfirmPasswordChange: (value: string) => void;
  onSubmit: (event: FormEvent<HTMLFormElement>) => void;
};

export default function AuthScreen({
  isCreating,
  password,
  confirmPassword,
  error,
  fieldErrors,
  busy,
  backupMessage,
  onPasswordChange,
  onConfirmPasswordChange,
  onSubmit,
}: AuthScreenProps) {
  let submitLabel = isCreating ? "Create vault" : "Unlock vault";
  if (busy) submitLabel = "Please wait...";

  return (
    <main className="auth-page">
      <div className="auth-brand">
        <svg className="auth-curves" aria-hidden="true" viewBox="0 0 360 220" fill="none" stroke="currentColor">
          <path d="M-5 5 Q175 68 270 225" />
          <path d="M-5 68 Q148 90 245 225" />
          <path d="M-5 115 Q125 126 224 225" />
        </svg>
        <Brand />
        <p className="security-note">
          <span aria-hidden="true" /> Your data stays on this device.
        </p>
      </div>

      <section className="auth-panel" aria-labelledby="auth-title">
        <form
          onSubmit={onSubmit}
          className={isCreating ? "form auth-form" : "form auth-form auth-unlock"}
        >
          <div className="auth-heading">
            <h1 id="auth-title">{isCreating ? "Create your vault" : "Welcome back"}</h1>
            <p>
              {isCreating
                ? "Choose a master password to secure your vault."
                : "Enter your master password to unlock your vault."}
            </p>
          </div>

          <PasswordField
            id="master-password"
            label="Master password"
            error={fieldErrors.password}
            feedback={isCreating ? lengthFeedback(password) : undefined}
            value={password}
            onChange={onPasswordChange}
            placeholder={isCreating
              ? `At least ${MIN_MASTER_PASSWORD_LENGTH} characters`
              : "Enter your master password"}
            autoComplete={isCreating ? "new-password" : "current-password"}
            autoFocus
            disabled={busy}
          />

          {isCreating && (
            <PasswordField
              id="confirm-password"
              label="Confirm master password"
              error={fieldErrors.confirmation}
              feedback={matchFeedback(password, confirmPassword)}
              value={confirmPassword}
              onChange={onConfirmPasswordChange}
              placeholder="Re-enter your master password"
              autoComplete="new-password"
              disabled={busy}
            />
          )}

          {isCreating && (
            <p className="recovery-note">
              <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24"
                fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
                <path d="M10.3 4a2 2 0 0 1 3.4 0l8 14a2 2 0 0 1-1.7 3H4a2 2 0 0 1-1.7-3Z" />
                <path d="M12 9v4m0 4h.01" />
              </svg>
              Your master password cannot be recovered. Keep it somewhere safe.
            </p>
          )}

          {error && <div role="alert"><Message variant="error" text={error} /></div>}

          <button type="submit" className="btn btn-primary btn-block" disabled={busy}>
            {submitLabel}
          </button>
          <Message variant="success" text={backupMessage} />
        </form>
      </section>
    </main>
  );
}
