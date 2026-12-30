import type { CredentialSummary } from "../types/credential";
import CredentialIcon from "./CredentialIcon";

type CredentialCardProps = {
  credential: CredentialSummary;
  opening: boolean;
  disabled: boolean;
  onOpen: (id: string) => void;
};

export default function CredentialCard({
  credential,
  opening,
  disabled,
  onOpen,
}: CredentialCardProps) {
  return (
    <button
      className="credential-card"
      type="button"
      onClick={() => onOpen(credential.id)}
      disabled={disabled}
    >
      <CredentialIcon title={credential.title} />

      <div className="credential-info">
        <h2>{credential.title}</h2>
        <p>{credential.username || credential.website || "No details"}</p>
      </div>

      <span className="card-arrow">{opening ? "..." : "›"}</span>
    </button>
  );
}
