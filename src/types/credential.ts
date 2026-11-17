
export type CredentialSummary = {
  id: string;
  title: string;
  website: string | null;
  username: string | null;
};

// Returned by list_credentials: readable summaries, plus how many records
// could not be authenticated or decoded.
export type CredentialList = {
  credentials: CredentialSummary[];
  unreadableCount: number;
};

export type Credential = {
  title: string;
  website: string | null;
  username: string | null;
  password: string;
  notes: string | null;
};

export const emptyCredential: Credential = {
  title: "",
  website: "",
  username: "",
  password: "",
  notes: "",
};
