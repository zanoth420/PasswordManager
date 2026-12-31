import { isMasterPasswordLongEnough, MIN_MASTER_PASSWORD_LENGTH } from "./passwordPolicy";

// Only classify known password failures. Never render the rejection itself.
export function isPasswordRejection(error: unknown) {
  return typeof error === "string" &&
    /^(?:(?:incorrect|invalid|wrong) (?:current )?(?:master )?password|(?:current )?(?:master )?password is incorrect)\.?$/i.test(error);
}

export function lengthFeedback(value: string) {
  if (!value) return null;
  const valid = isMasterPasswordLongEnough(value);
  return {
    valid,
    text: valid
      ? "Minimum length met."
      : `Use at least ${MIN_MASTER_PASSWORD_LENGTH} characters.`,
  };
}

export function matchFeedback(password: string, confirmation: string) {
  if (!confirmation) return null;
  const valid = password === confirmation;
  return {
    valid,
    text: valid ? "Passwords match." : "Passwords do not match.",
  };
}
