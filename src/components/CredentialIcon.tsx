type CredentialIconProps = {
  title: string;
};

// Square badge showing the first letter of a credential's title.
export default function CredentialIcon({ title }: CredentialIconProps) {
  return (
    <div className="credential-icon" aria-hidden="true">
      {title.trim().charAt(0).toUpperCase() || "◆"}
    </div>
  );
}
