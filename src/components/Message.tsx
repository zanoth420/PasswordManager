type MessageProps = {
  variant: "error" | "success";
  text: string;
};

// Inline status message; renders nothing when there is no text.
export default function Message({ variant, text }: MessageProps) {
  if (!text) return null;

  return <p className={`message message-${variant}`}>{text}</p>;
}
