import { useLayoutEffect, useRef, useState } from "react";
import type { KeyboardEvent } from "react";

type PasswordFieldProps = {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  autoComplete: "new-password" | "current-password" | "off";
  autoFocus?: boolean;
  disabled?: boolean;
  error?: string;
  feedback?: { valid: boolean; text: string } | null;
};

export default function PasswordField({
  id,
  label,
  value,
  onChange,
  disabled,
  error,
  feedback,
  ...inputProps
}: PasswordFieldProps) {
  const input = useRef<HTMLInputElement>(null);
  const selection = useRef<Parameters<HTMLInputElement["setSelectionRange"]> | null>(null);
  const [visible, setVisible] = useState(false);
  const [capsLock, setCapsLock] = useState(false);
  const invalid = Boolean(error) || feedback?.valid === false;
  const empty = value.length === 0;
  const fieldName = label.toLowerCase().replace(" *", "").replace(/^confirm (.+)$/, "$1 confirmation");

  useLayoutEffect(() => {
    if (empty || disabled) setVisible(false);
    if (disabled) setCapsLock(false);
  }, [empty, disabled]);

  function toggleVisibility() {
    const field = input.current;
    if (!field) return;
    selection.current = [
      field.selectionStart,
      field.selectionEnd,
      field.selectionDirection ?? "none",
    ];
    setVisible((current) => !current);
  }

  // WebView2 can move the caret when the input type changes.
  useLayoutEffect(() => {
    if (!input.current || !selection.current) return;
    input.current.focus({ preventScroll: true });
    input.current.setSelectionRange(...selection.current);
    selection.current = null;
  }, [visible]);

  function checkCapsLock(event: KeyboardEvent<HTMLInputElement>) {
    setCapsLock(event.nativeEvent.getModifierState?.("CapsLock") ?? false);
  }

  return (
    <div className="form-field password-field">
      <div className="password-label">
        <label htmlFor={id} className="field-label">{label}</label>
        <span id={`${id}-caps`} className="caps-warning" role="status">
          {capsLock && "Caps Lock on"}
        </span>
      </div>
      <div className="password-input">
        <input
          {...inputProps}
          ref={input}
          id={id}
          className="field"
          type={visible ? "text" : "password"}
          value={value}
          disabled={disabled}
          spellCheck={false}
          autoCapitalize="none"
          autoCorrect="off"
          aria-invalid={invalid || undefined}
          aria-describedby={`${id}-caps ${id}-feedback`}
          onChange={(event) => onChange(event.target.value)}
          onKeyDown={checkCapsLock}
          onKeyUp={checkCapsLock}
          onBlur={() => setCapsLock(false)}
        />
        <button
          type="button"
          className="password-toggle"
          aria-label={`${visible ? "Hide" : "Show"} ${fieldName}`}
          aria-controls={id}
          disabled={disabled}
          onMouseDown={(event) => event.preventDefault()}
          onClick={toggleVisibility}
        >
          <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24"
            fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
            {visible ? (
              <path d="M3 3l18 18M9.5 5.3A10 10 0 0 1 12 5c6.5 0 10 7 10 7s-1.1 2.2-3.2 4.1M6 6.8C3.4 8.8 2 12 2 12s3.5 7 10 7c2 0 3.7-.6 5.2-1.5M10 10a3 3 0 0 0 4 4" />
            ) : (
              <>
                <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z" />
                <circle cx="12" cy="12" r="3" />
              </>
            )}
          </svg>
        </button>
      </div>
      <span
        id={`${id}-feedback`}
        role="status"
        data-live={feedback !== undefined || undefined}
        className={`password-feedback ${invalid ? "invalid" : ""}`}
      >
        {error || feedback?.text}
      </span>
    </div>
  );
}
