import type { FormEvent } from "react";
import type { Credential } from "../types/credential";
import CredentialForm from "../components/CredentialForm";
import CredentialIcon from "../components/CredentialIcon";
import Message from "../components/Message";
import TopBar from "../components/TopBar";

type CredentialDetailsScreenProps = {
  credential: Credential;
  editedCredential: Credential;
  showPassword: boolean;
  isEditing: boolean;
  saving: boolean;
  deleting: boolean;
  error: string;
  showDeleteConfirmation: boolean;
  onTogglePassword: () => void;
  onCopyPassword: () => void;
  onBack: () => void;
  onLock: () => void;
  onEdit: () => void;
  onDelete: () => void;
  onConfirmDelete: () => void;
  onCancelDelete: () => void;
  onEditedCredentialChange: (credential: Credential) => void;
  onSaveEdit: (event: FormEvent<HTMLFormElement>) => void;
  onCancelEdit: () => void;
};

type DetailRowProps = {
  label: string;
  value: string | null;
  className?: string;
};

function DetailRow({ label, value, className = "" }: DetailRowProps) {
  return (
    <div className="detail-row">
      <span className="detail-label">{label}</span>
      <p className={`detail-value ${className}`}>{value || "—"}</p>
    </div>
  );
}

export default function CredentialDetailsScreen({
  credential,
  editedCredential,
  showPassword,
  isEditing,
  saving,
  deleting,
  error,
  showDeleteConfirmation,
  onTogglePassword,
  onCopyPassword,
  onBack,
  onLock,
  onEdit,
  onDelete,
  onConfirmDelete,
  onCancelDelete,
  onEditedCredentialChange,
  onSaveEdit,
  onCancelEdit,
}: CredentialDetailsScreenProps) {
  return (
    <main className="app-shell">
      <TopBar onLock={onLock} />

      <section className="page">
        <button
          className="btn btn-ghost back-button"
          type="button"
          onClick={onBack}
        >
          ← Back to passwords
        </button>

        <div className="details-heading">
          <CredentialIcon title={credential.title} />

          <div>
            <h1>{credential.title}</h1>
            <p>Credential details</p>
          </div>
        </div>

        <Message variant="error" text={error} />

        {isEditing ? (
          <CredentialForm
            idPrefix="edit-credential"
            title="Edit credential"
            submitLabel="Save changes"
            credential={editedCredential}
            saving={saving}
            onChange={onEditedCredentialChange}
            onSubmit={onSaveEdit}
            onCancel={onCancelEdit}
          />
        ) : (
          <>
            <div className="panel detail-list">
              <DetailRow label="Website" value={credential.website} />
              <DetailRow label="Username / Email" value={credential.username} />

              <div className="detail-row">
                <span className="detail-label">Password</span>
                <div className="password-display">
                  <p className="detail-value">
                    {showPassword ? credential.password : "••••••••••••"}
                  </p>

                  <div className="password-actions">
                    <button
                      type="button"
                      className="btn btn-secondary btn-sm"
                      onClick={onTogglePassword}
                    >
                      {showPassword ? "Hide" : "Reveal"}
                    </button>

                    <button
                      type="button"
                      className="btn btn-secondary btn-sm"
                      onClick={onCopyPassword}
                    >
                      Copy
                    </button>
                  </div>
                </div>
              </div>

              <DetailRow
                label="Notes"
                value={credential.notes}
                className="notes-content"
              />
            </div>

            <div className="form-actions details-actions">
              <button
                type="button"
                className="btn btn-danger"
                onClick={onDelete}
                disabled={deleting}
              >
                Delete credential
              </button>

              <button
                type="button"
                className="btn btn-primary"
                onClick={onEdit}
              >
                Edit credential
              </button>
            </div>

            {showDeleteConfirmation && (
              <div className="panel panel-danger confirm-panel">
                <p>
                  Are you sure you want to permanently delete this credential?
                </p>

                <div className="form-actions">
                  <button
                    type="button"
                    className="btn btn-secondary"
                    onClick={onCancelDelete}
                    disabled={deleting}
                  >
                    Cancel
                  </button>

                  <button
                    type="button"
                    className="btn btn-danger"
                    onClick={onConfirmDelete}
                    disabled={deleting}
                  >
                    {deleting ? "Deleting..." : "Confirm delete"}
                  </button>
                </div>
              </div>
            )}
          </>
        )}
      </section>
    </main>
  );
}
