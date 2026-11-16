import type { FormEvent, ReactNode } from "react";

type FormPanelProps = {
  title: string;
  description?: string;
  onSubmit: (event: FormEvent<HTMLFormElement>) => void;
  children: ReactNode;
};

// A form rendered as a panel card with a heading.
export default function FormPanel({
  title,
  description,
  onSubmit,
  children,
}: FormPanelProps) {
  return (
    <form className="panel form" onSubmit={onSubmit}>
      <div className="panel-header">
        <div>
          <h2>{title}</h2>
          {description && <p>{description}</p>}
        </div>
      </div>

      {children}
    </form>
  );
}
