import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import Message from "./Message";
import { errorMessage } from "../utils/errors";

import "./PasswordGenerator.css";

type PasswordGeneratorProps = {
  onCopyPassword: (password: string) => void;
  onUsePassword: (password: string) => void;
};

type CheckboxProps = {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
};

function Checkbox({ label, checked, onChange }: CheckboxProps) {
  return (
    <label className="generator-checkbox">
      <input
        type="checkbox"
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
      />
      {label}
    </label>
  );
}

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
    includeLowercase || includeUppercase || includeNumbers || includeSymbols;

  // Any option change invalidates the previously generated password.
  function updateOption<T>(setter: (value: T) => void) {
    return (value: T) => {
      setter(value);
      setGeneratedPassword("");
      setError("");
    };
  }

  const characterTypes = [
    {
      label: "Lowercase (a–z)",
      checked: includeLowercase,
      onChange: updateOption(setIncludeLowercase),
    },
    {
      label: "Uppercase (A–Z)",
      checked: includeUppercase,
      onChange: updateOption(setIncludeUppercase),
    },
    {
      label: "Numbers (0–9)",
      checked: includeNumbers,
      onChange: updateOption(setIncludeNumbers),
    },
    {
      label: "Symbols (!@#$...)",
      checked: includeSymbols,
      onChange: updateOption(setIncludeSymbols),
    },
  ];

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
        errorMessage(err, "Unable to generate a password. Please try again."),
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
            <label htmlFor="generator-length" className="field-label">
              Password length
            </label>
            <span>{length} characters</span>
          </div>

          <input
            id="generator-length"
            type="range"
            min={8}
            max={64}
            value={length}
            onChange={(event) =>
              updateOption(setLength)(Number(event.target.value))
            }
          />
        </div>

        <div className="generator-character-options">
          <span className="field-label">Character types</span>

          <div className="generator-checkboxes">
            {characterTypes.map((option) => (
              <Checkbox key={option.label} {...option} />
            ))}
          </div>
        </div>

        <Checkbox
          label="Exclude ambiguous characters (O, 0, l, 1)"
          checked={excludeAmbiguous}
          onChange={updateOption(setExcludeAmbiguous)}
        />
      </div>

      <Message variant="error" text={error} />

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
            Use in new credential
          </button>
        </div>
      </div>
    </section>
  );
}
