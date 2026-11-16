import Brand from "../components/Brand";

export default function LoadingScreen() {
  return (
    <main className="app-shell centered">
      <Brand />
      <p className="muted">Loading your vault...</p>
    </main>
  );
}
