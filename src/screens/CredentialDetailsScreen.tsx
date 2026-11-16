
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
          <div className="brand-mark">P</div>
          <span>Password Manager</span>
        </div>

        <button className="secondary-button" onClick={onLock}>
          Lock vault
        </button>
      </header>

      <section className="vault-content">
        <button className="back-button" onClick={onBack}>
          ← Back to passwords
        </button>

        <div className="details-heading">
          <h1>{credential.title}</h1>
          <p>Credential details</p>
        </div>

        {error && <p className="error-message">{error}</p>}

        {isEditing ? (
          <form className="credential-form" onSubmit={onSaveEdit}>
            <h2>Edit credential</h2>

            <label htmlFor="edit-title">Title *</label>
            <input
              id="edit-title"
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

            <label htmlFor="edit-website">Website</label>
            <input
              id="edit-website"
              value={editedCredential.website ?? ""}
              onChange={(e) =>
                onEditedCredentialChange({
                  ...editedCredential,
                  website: e.target.value,
                })
              }
              disabled={saving}
            />

            <label htmlFor="edit-username">Username / Email</label>
            <input
              id="edit-username"
              value={editedCredential.username ?? ""}
              onChange={(e) =>
                onEditedCredentialChange({
                  ...editedCredential,
                  username: e.target.value,
                })
              }
              disabled={saving}
            />

            <label htmlFor="edit-password">Password *</label>
            <input
              id="edit-password"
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

            <label htmlFor="edit-notes">Notes</label>
            <textarea
              id="edit-notes"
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

            <div className="form-actions">
              <button
                type="button"
                className="cancel-button"
                onClick={onCancelEdit}
                disabled={saving}
              >
                Cancel
              </button>

              <button
                type="submit"
                className="primary-button"
                disabled={saving}
              >
                {saving ? "Saving..." : "Save changes"}
              </button>
            </div>
          </form>
        ) : (
          <>
            <div className="details-panel">
              <div className="detail-row">
                <span>Website</span>
                <p>{credential.website || "—"}</p>
              </div>

              <div className="detail-row">
                <span>Username / Email</span>
                <p>{credential.username || "—"}</p>
              </div>

              <div className="detail-row">
                <span>Password</span>
                <div className="password-display">
                  <p>
                    {showPassword ? credential.password : "••••••••••••"}
                  </p>

                  <div>
                    <button
                      type="button"
                      className="reveal-button"
                      onClick={onTogglePassword}
                    >
                      {showPassword ? "Hide" : "Reveal"}
                    </button>

                    <button
                      type="button"
                      className="reveal-button"
                      onClick={onCopyPassword}
                    >
                      Copy
                    </button>
                  </div>
                </div>
              </div>

              <div className="detail-row">
                <span>Notes</span>
                <p className="notes-content">{credential.notes || "—"}</p>
              </div>
            </div>

            <div className="form-actions">
              <button
                type="button"
                className="primary-button"
                onClick={onEdit}
              >
                Edit credential
              </button>

              <button
                type="button"
                className="cancel-button"
                onClick={onDelete}
                disabled={deleting}
              >
                Delete credential
              </button>
            </div>

            {showDeleteConfirmation && (
              <div className="details-panel">
                <p>
                  Are you sure you want to permanently delete this credential?
                </p>

                <div className="form-actions">
                  <button
                    type="button"
                    className="cancel-button"
                    onClick={onCancelDelete}
                    disabled={deleting}
                  >
                    Cancel
                  </button>

                  <button
                    type="button"
                    className="cancel-button"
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
