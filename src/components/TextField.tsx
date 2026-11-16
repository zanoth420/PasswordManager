type TextFieldProps = {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  type?: "text" | "password";
  placeholder?: string;
  autoComplete?: string;
  autoFocus?: boolean;
  disabled?: boolean;
  multiline?: boolean;
  rows?: number;
};

// A labelled text input (or textarea) using the shared field styles.
export default function TextField({
  id,
  label,
  onChange,
  type = "text",
  multiline = false,
  rows = 3,
  ...inputProps
}: TextFieldProps) {
  return (
    <div className="form-field">
      <label htmlFor={id} className="field-label">
        {label}
      </label>

      {multiline ? (
        <textarea
          id={id}
          className="field"
          rows={rows}
          onChange={(e) => onChange(e.target.value)}
          {...inputProps}
        />
      ) : (
        <input
          id={id}
          className="field"
          type={type}
          onChange={(e) => onChange(e.target.value)}
          {...inputProps}
        />
      )}
    </div>
  );
}
