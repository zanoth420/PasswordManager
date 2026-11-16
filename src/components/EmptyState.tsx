type EmptyStateProps = {
  title: string;
  description: string;
};

export default function EmptyState({ title, description }: EmptyStateProps) {
  return (
    <div className="empty-state">
      <div className="empty-icon">◆</div>
      <h2>{title}</h2>
      <p>{description}</p>
    </div>
  );
}
