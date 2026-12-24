import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Checkers",
};

// The game itself is a vanilla JS app (public/checkers/) — its scripts
// capture DOM refs and declare globals at load time, so it runs inside
// an iframe rather than being re-mounted by React. This also keeps its
// stylesheet isolated from the site's Tailwind preflight.
export default function CheckersPage() {
  return (
    <iframe
      src="/checkers/index.html"
      title="Checkers"
      className="block h-dvh w-full border-0"
    />
  );
}
