
export type CredentialSummary = {
  id: string;
  title: string;
  website: string | null;
  username: string | null;
};

export type Credential = {
  title: string;
  website: string | null;
  username: string | null;
  password: string;
  notes: string | null;
};
