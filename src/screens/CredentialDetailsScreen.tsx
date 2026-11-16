import type { FormEvent } from "react";
import type { Credential } from "../types/credential";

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

function CredentialDetailsScreen({
  credential,
  editedCredential,
  showPassword,
  isEditing,
  saving,
  deleting,
  error,
  onTogglePassword,
  onCopyPassword,
  onBack,
  onLock,
  onEdit,
  onDelete,
  onEditedCredentialChange,
  onSaveEdit,
  onCancelEdit,
  onConfirmDelete,
  onCancelDelete,
  showDeleteConfirmation,
}: CredentialDetailsScreenProps) {
  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand">
          <span className="brand-icon">◆</span>
          <span>Vault</span>
        </div>

        <button className="btn btn-secondary" type="button" onClick={onLock}>
          Lock vault
        </button>
      </header>

      <section className="page">
        <button
          className="btn btn-ghost back-button"
          type="button"
          onClick={onBack}
        >
          ← Back to passwords
        </button>

        <div className="details-heading">
          <div className="credential-icon">
            {credential.title.charAt(0).toUpperCase()}
          </div>

          <div>
            <h1>{credential.title}</h1>
            <p>Credential details</p>
          </div>
        </div>

        {error && <p className="message message-error">{error}</p>}

        {isEditing ? (
          <form className="panel form" onSubmit={onSaveEdit}>
            <div className="panel-header">
              <h2>Edit credential</h2>
            </div>

            <div className="form-field">
              <label htmlFor="edit-title" className="field-label">
                Title *
              </label>
              <input
                id="edit-title"
                className="field"
                value={editedCredential.title}
                onChange={(e) =>
                  onEditedCredentialChange({
                    ...editedCredential,
                    title: e.target.value,
                  })
                }
                disabled={saving}
                autoFocus
              />
            </div>

            <div className="form-field">
              <label htmlFor="edit-website" className="field-label">
                Website
              </label>
              <input
                id="edit-website"
                className="field"
                value={editedCredential.website ?? ""}
                onChange={(e) =>
                  onEditedCredentialChange({
                    ...editedCredential,
                    website: e.target.value,
                  })
                }
                disabled={saving}
              />
            </div>

            <div className="form-field">
              <label htmlFor="edit-username" className="field-label">
                Username / Email
              </label>
              <input
                id="edit-username"
                className="field"
                value={editedCredential.username ?? ""}
                onChange={(e) =>
                  onEditedCredentialChange({
                    ...editedCredential,
                    username: e.target.value,
                  })
                }
                disabled={saving}
              />
            </div>

            <div className="form-field">
              <label htmlFor="edit-password" className="field-label">
                Password *
              </label>
              <input
                id="edit-password"
                className="field"
                type="password"
                value={editedCredential.password}
                onChange={(e) =>
                  onEditedCredentialChange({
                    ...editedCredential,
                    password: e.target.value,
                  })
                }
                disabled={saving}
              />
            </div>

            <div className="form-field">
              <label htmlFor="edit-notes" className="field-label">
                Notes
              </label>
              <textarea
                id="edit-notes"
                className="field"
                value={editedCredential.notes ?? ""}
                onChange={(e) =>
                  onEditedCredentialChange({
                    ...editedCredential,
                    notes: e.target.value,
                  })
                }
                disabled={saving}
                rows={3}
              />
            </div>

            <div className="form-actions">
              <button
                type="button"
                className="btn btn-secondary"
                onClick={onCancelEdit}
                disabled={saving}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="btn btn-primary"
                disabled={saving}
              >
                {saving ? "Saving..." : "Save changes"}
              </button>
            </div>
          </form>
        ) : (
          <>
            <div className="panel detail-list">
              <div className="detail-row">
                <span className="detail-label">Website</span>
                <p className="detail-value">{credential.website || "—"}</p>
              </div>

              <div className="detail-row">
                <span className="detail-label">Username / Email</span>
                <p className="detail-value">{credential.username || "—"}</p>
              </div>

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

              <div className="detail-row">
                <span className="detail-label">Notes</span>
                <p className="detail-value notes-content">
                  {credential.notes || "—"}
                </p>
              </div>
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

export default CredentialDetailsScreen;
