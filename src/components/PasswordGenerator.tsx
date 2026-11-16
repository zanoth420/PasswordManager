import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

import "./PasswordGenerator.css";

type PasswordGeneratorProps = {
  onCopyPassword: (password: string) => void;
  onUsePassword: (password: string) => void;
};

export default function PasswordGenerator({
  onCopyPassword,
  onUsePassword,
}: PasswordGeneratorProps) {
  const [length, setLength] = useState(20);

  const [includeLowercase, setIncludeLowercase] = useState(true);
  const [includeUppercase, setIncludeUppercase] = useState(true);
  const [includeNumbers, setIncludeNumbers] = useState(true);
  const [includeSymbols, setIncludeSymbols] = useState(true);
  const [excludeAmbiguous, setExcludeAmbiguous] = useState(false);

  const [generatedPassword, setGeneratedPassword] = useState("");
  const [generating, setGenerating] = useState(false);
  const [error, setError] = useState("");

  const hasCharacterType =
    includeLowercase ||
    includeUppercase ||
    includeNumbers ||
    includeSymbols;

  function clearGeneratedPassword() {
    setGeneratedPassword("");
    setError("");
  }

  async function handleGenerate() {
    setGenerating(true);
    setError("");
    setGeneratedPassword("");

    try {
      const result = await invoke<string>("generate_password", {
        length,
        includeLowercase,
        includeUppercase,
        includeNumbers,
        includeSymbols,
        excludeAmbiguous,
      });

      setGeneratedPassword(result);
    } catch (err) {
      setError(
        typeof err === "string"
          ? err
          : "Unable to generate a password. Please try again.",
      );
    } finally {
      setGenerating(false);
    }
  }

  return (
    <section className="panel generator-panel">
      <div className="panel-header">
        <div>
          <h2>Password generator</h2>
          <p>Generate a strong password for a new account.</p>
        </div>

        <button
          type="button"
          className="btn btn-primary"
          onClick={handleGenerate}
          disabled={generating || !hasCharacterType}
        >
          {generating ? "Generating..." : "Generate password"}
        </button>
      </div>

      <div className="generator-options">
        <div className="generator-length">
          <div className="generator-option-heading">
            <label htmlFor="generator-length" className="field-label">Password length</label>
            <span>{length} characters</span>
          </div>

          <input
            id="generator-length"
            type="range"
            min={8}
            max={64}
            value={length}
            onChange={(event) => {
              setLength(Number(event.target.value));
              clearGeneratedPassword();
            }}
          />
        </div>

        <div className="generator-character-options">
          <span className="field-label">Character types</span>

          <div className="generator-checkboxes">
            <label className="generator-checkbox">
              <input
                type="checkbox"
                checked={includeLowercase}
                onChange={(event) => {
                  setIncludeLowercase(event.target.checked);
                  clearGeneratedPassword();
                }}
              />
              Lowercase (a–z)
            </label>

            <label className="generator-checkbox">
              <input
                type="checkbox"
                checked={includeUppercase}
                onChange={(event) => {
                  setIncludeUppercase(event.target.checked);
                  clearGeneratedPassword();
                }}
              />
              Uppercase (A–Z)
            </label>

            <label className="generator-checkbox">
              <input
                type="checkbox"
                checked={includeNumbers}
                onChange={(event) => {
                  setIncludeNumbers(event.target.checked);
                  clearGeneratedPassword();
                }}
              />
              Numbers (0–9)
            </label>

            <label className="generator-checkbox">
              <input
                type="checkbox"
                checked={includeSymbols}
                onChange={(event) => {
                  setIncludeSymbols(event.target.checked);
                  clearGeneratedPassword();
                }}
              />
              Symbols (!@#$...)
            </label>
          </div>
        </div>

        <label className="generator-checkbox">
          <input
            type="checkbox"
            checked={excludeAmbiguous}
            onChange={(event) => {
              setExcludeAmbiguous(event.target.checked);
              clearGeneratedPassword();
            }}
          />
          Exclude ambiguous characters (O, 0, l, 1)
        </label>
      </div>

      {error && <p className="message message-error">{error}</p>}

      <div className="generator-result">
        <input
          className="field"
          type="text"
          value={generatedPassword}
          placeholder="Your generated password will appear here"
          readOnly
          spellCheck={false}
          autoComplete="off"
          aria-label="Generated password"
        />

        <div className="form-actions">
          <button
            type="button"
            className="btn btn-secondary"
            disabled={!generatedPassword}
            onClick={() => onCopyPassword(generatedPassword)}
          >
            Copy
          </button>

          <button
            type="button"
            className="btn btn-secondary"
            disabled={!generatedPassword}
            onClick={() => onUsePassword(generatedPassword)}
          >
            Use in New Credential
          </button>
        </div>
      </div>
    </section>
  );
}