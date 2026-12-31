import type { FormEvent } from "react";
import type { Credential, CredentialSummary } from "../types/credential";
import CredentialCard from "../components/CredentialCard";
import CredentialForm from "../components/CredentialForm";
import EmptyState from "../components/EmptyState";
import Message from "../components/Message";

type VaultScreenProps = {
  credentials: CredentialSummary[];
  unreadableCount: number;
  search: string;
  error: string;
  showAddForm: boolean;
  newCredential: Credential;
  savingCredential: boolean;
  openingCredentialId: string | null;
  onSearchChange: (value: string) => void;
  onAddClick: () => void;
  onCredentialChange: (credential: Credential) => void;
  onCreateCredential: (event: FormEvent<HTMLFormElement>) => void;
  onCancelAdd: () => void;
  onOpenCredential: (id: string) => void;
};

export default function VaultScreen({
  credentials,
  unreadableCount,
  search,
  error,
  showAddForm,
  newCredential,
  savingCredential,
  openingCredentialId,
  onSearchChange,
  onAddClick,
  onCredentialChange,
  onCreateCredential,
  onCancelAdd,
  onOpenCredential,
}: VaultScreenProps) {
  const query = search.toLowerCase();
  const filteredCredentials = credentials.filter(
    (item) =>
      item.title.toLowerCase().includes(query) ||
      (item.website ?? "").toLowerCase().includes(query) ||
      (item.username ?? "").toLowerCase().includes(query),
  );

  return (
    <section className="page vault-list-page">
      <div className="page-heading">
        <div>
          <h1>All passwords</h1>
          <p>{credentials.length} saved {credentials.length === 1 ? "credential" : "credentials"}</p>
        </div>

        <button className="btn btn-primary" type="button" onClick={onAddClick}>
          + Add new
        </button>
      </div>

      <div className="vault-search">
        <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
          <circle cx="10" cy="10" r="7" />
          <path d="m15 15 6 6" />
        </svg>
        <input
          className="field"
          type="search"
          placeholder="Search credentials..."
          aria-label="Search credentials"
          autoComplete="off"
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
        />
      </div>

      <Message variant="error" text={error} />
      <Message
        variant="error"
        text={
          unreadableCount > 0
            ? `${unreadableCount} saved ${
                unreadableCount === 1 ? "record" : "records"
              } could not be read. The vault data may be damaged or modified.`
            : ""
        }
      />

      {showAddForm && (
        <CredentialForm
          idPrefix="new-credential"
          title="New credential"
          submitLabel="Save credential"
          credential={newCredential}
          saving={savingCredential}
          onChange={onCredentialChange}
          onSubmit={onCreateCredential}
          onCancel={onCancelAdd}
        />
      )}

      {filteredCredentials.length === 0 ? (
        <EmptyState
          title={search ? "No matching credentials" : "Your vault is empty"}
          description={
            search
              ? "Try a different search term."
              : "Your saved credentials will appear here."
          }
        />
      ) : (
        <div className="credential-list">
          {filteredCredentials.map((item) => (
            <CredentialCard
              key={item.id}
              credential={item}
              opening={openingCredentialId === item.id}
              disabled={openingCredentialId !== null}
              onOpen={onOpenCredential}
            />
          ))}
        </div>
      )}
    </section>
  );
}
