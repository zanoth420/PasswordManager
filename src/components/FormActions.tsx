type FormActionsProps = {
  busy: boolean;
  submitLabel: string;
  busyLabel: string;
  onCancel: () => void;
};

// Cancel + submit buttons shown at the bottom of every form.
export default function FormActions({
  busy,
  submitLabel,
  busyLabel,
  onCancel,
}: FormActionsProps) {
  return (
    <div className="form-actions">
      <button
        type="button"
        className="btn btn-secondary"
        disabled={busy}
        onClick={onCancel}
      >
        Cancel
      </button>

      <button type="submit" className="btn btn-primary" disabled={busy}>
        {busy ? busyLabel : submitLabel}
      </button>
    </div>
  );
}
