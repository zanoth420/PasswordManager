import type { FormEvent } from "react";
import Brand from "../components/Brand";
import Message from "../components/Message";
import TextField from "../components/TextField";
import { MIN_MASTER_PASSWORD_LENGTH } from "../utils/passwordPolicy";

type AuthScreenProps = {
  isCreating: boolean;
  password: string;
  confirmPassword: string;
  error: string;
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
  busy,
  backupMessage,
  onPasswordChange,
  onConfirmPasswordChange,
  onSubmit,
}: AuthScreenProps) {
  let submitLabel = isCreating ? "Create vault" : "Unlock vault";
  if (busy) submitLabel = "Please wait...";

  return (
    <main className="app-shell centered">
      <section className="auth-panel">
        <Brand />

        <div className="auth-heading">
          <h1>{isCreating ? "Create your vault" : "Welcome back"}</h1>
          <p>
            {isCreating
              ? `Choose a master password of at least ${MIN_MASTER_PASSWORD_LENGTH} characters to protect your credentials.`
              : "Enter your master password to unlock your vault."}
          </p>
        </div>

        <form onSubmit={onSubmit} className="form auth-form">
          <TextField
            id="master-password"
            label="Master password"
            type="password"
            value={password}
            onChange={onPasswordChange}
            placeholder="Enter your master password"
            autoComplete={isCreating ? "new-password" : "current-password"}
            autoFocus
            disabled={busy}
          />

          {isCreating && (
            <TextField
              id="confirm-password"
              label="Confirm master password"
              type="password"
              value={confirmPassword}
              onChange={onConfirmPasswordChange}
              placeholder="Re-enter your master password"
              autoComplete="new-password"
              disabled={busy}
            />
          )}

          <Message variant="error" text={error} />

          <button className="btn btn-primary btn-block" disabled={busy}>
            {submitLabel}
          </button>
        </form>

        <Message variant="success" text={backupMessage} />

        <p className="security-note">
          <span>●</span> Your data stays on this device.
        </p>
      </section>
    </main>
  );
}
