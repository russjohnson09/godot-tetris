"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import {
  EmailAuthProvider,
  linkWithCredential,
  onIdTokenChanged,
  signInAnonymously,
  signInWithEmailAndPassword,
  signOut,
  createUserWithEmailAndPassword,
  type User,
} from "firebase/auth";
import {
  createNote,
  getNote,
  listNotes,
  updateNote,
  type Note,
} from "@/lib/notes";
import { getFirebaseAuth, getFirebaseFirestore } from "@/lib/firebase";

const MAX_LOG_LINES = 6;
/// Rotate the ID token once it has less than this long to live —
/// same 15-minute margin as the Rust GUI.
const REFRESH_MARGIN_MS = 15 * 60 * 1000;

function formatDateTime(ms: number | null | undefined): string {
  if (!ms) return "—";
  return new Date(ms).toLocaleString();
}

export default function Home() {
  const [user, setUser] = useState<User | null>(null);
  const [authReady, setAuthReady] = useState(false);
  const [tokenExpiresAt, setTokenExpiresAt] = useState<number | null>(null);
  // `now` starts at 0 and is filled in by the ticker below — reading
  // Date.now() during render breaks prerendering under cacheComponents.
  const [now, setNow] = useState(0);

  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");

  const [notes, setNotes] = useState<Note[]>([]);
  const [selectedNote, setSelectedNote] = useState<Note | null>(null);
  const [editContent, setEditContent] = useState("");
  const [newNoteId, setNewNoteId] = useState("");
  const [newNoteContent, setNewNoteContent] = useState("");

  const [log, setLog] = useState<string[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const refreshRequested = useRef(false);

  const addLog = useCallback((message: string) => {
    setLog((lines) => [...lines, message].slice(-MAX_LOG_LINES));
  }, []);

  const refreshTokenInfo = useCallback(async (u: User) => {
    try {
      const result = await u.getIdTokenResult();
      setTokenExpiresAt(Date.parse(result.expirationTime));
    } catch {
      setTokenExpiresAt(null);
    }
  }, []);

  // Auth state + ID-token expiry tracking. onIdTokenChanged fires on
  // sign-in/out and whenever the SDK rotates the token.
  useEffect(() => {
    const auth = getFirebaseAuth();
    const unsub = onIdTokenChanged(auth, (u) => {
      setUser(u);
      setAuthReady(true);
      if (u) {
        void refreshTokenInfo(u);
      } else {
        setTokenExpiresAt(null);
        setNotes([]);
        setSelectedNote(null);
      }
    });
    return unsub;
  }, [refreshTokenInfo]);

  // 1s tick for the countdown display.
  useEffect(() => {
    const tick = () => setNow(Date.now());
    const first = setTimeout(tick, 0);
    const id = setInterval(tick, 1000);
    return () => {
      clearTimeout(first);
      clearInterval(id);
    };
  }, []);

  // Auto-rotate the ID token 15 minutes before expiry (the Firebase
  // SDK also refreshes on its own; this mirrors the Rust GUI's timer).
  useEffect(() => {
    if (!user || tokenExpiresAt === null || refreshRequested.current) return;
    const remaining = tokenExpiresAt - now;
    if (remaining > 0 && remaining <= REFRESH_MARGIN_MS) {
      refreshRequested.current = true;
      void user
        .getIdToken(true)
        .then(() => refreshTokenInfo(user))
        .catch(() => setTokenExpiresAt(null))
        .finally(() => {
          refreshRequested.current = false;
        });
    }
  }, [user, tokenExpiresAt, now, refreshTokenInfo]);

  const loadNotes = useCallback(async () => {
    if (!user) return;
    try {
      const db = getFirebaseFirestore();
      const loaded = await listNotes(db, user.uid);
      setNotes(loaded);
      addLog(`${loaded.length} note${loaded.length === 1 ? "" : "s"} loaded`);
    } catch (error) {
      addLog(`could not load notes: ${errorMessage(error)}`);
    }
  }, [user, addLog]);

  // Load notes whenever the signed-in user changes. Deferred a tick so
  // the state updates land after the render that subscribed us here.
  useEffect(() => {
    if (!user) return;
    const id = setTimeout(() => void loadNotes(), 0);
    return () => clearTimeout(id);
  }, [user, loadNotes]);

  async function runAuth(label: string, action: () => Promise<unknown>) {
    setBusy("auth");
    addLog(label);
    try {
      await action();
      addLog("signed in");
    } catch (error) {
      addLog(`sign-in failed: ${errorMessage(error)}`);
    } finally {
      setBusy(null);
    }
  }

  const trimmedEmail = email.trim();
  const trimmedPassword = password;
  const credentialsReady = trimmedEmail.length > 0 && trimmedPassword.length > 0;
  const isAnonymous = user !== null && user.isAnonymous;

  async function handleSelectNote(id: string) {
    try {
      const note = await getNote(getFirebaseFirestore(), id);
      setSelectedNote(note);
      setEditContent(note?.content ?? "");
    } catch (error) {
      addLog(`could not load note: ${errorMessage(error)}`);
    }
  }

  async function handleCreateNote() {
    if (!user) return;
    setBusy("create");
    addLog(`creating note #${newNoteId.trim()}…`);
    try {
      const note = await createNote(
        getFirebaseFirestore(),
        user.uid,
        newNoteId,
        newNoteContent,
      );
      setNotes((prev) => [note, ...prev]);
      setSelectedNote(note);
      setEditContent(note.content);
      setNewNoteId("");
      setNewNoteContent("");
      addLog(`created note #${note.id}`);
    } catch (error) {
      addLog(`could not create note: ${errorMessage(error)}`);
    } finally {
      setBusy(null);
    }
  }

  async function handleSaveNote() {
    if (!selectedNote) return;
    setBusy("save");
    try {
      const updated = await updateNote(
        getFirebaseFirestore(),
        selectedNote.id,
        editContent,
      );
      setSelectedNote(updated);
      setNotes((prev) =>
        prev.map((n) => (n.id === updated.id ? updated : n)),
      );
      addLog(`updated note #${updated.id}`);
    } catch (error) {
      addLog(`could not update note: ${errorMessage(error)}`);
    } finally {
      setBusy(null);
    }
  }

  async function handleLinkAccount() {
    if (!user || !credentialsReady) return;
    setBusy("auth");
    addLog(`linking account to ${trimmedEmail}…`);
    try {
      const credential = EmailAuthProvider.credential(
        trimmedEmail,
        trimmedPassword,
      );
      await linkWithCredential(user, credential);
      addLog("account linked — uid unchanged, notes preserved");
    } catch (error) {
      addLog(`could not link account: ${errorMessage(error)}`);
    } finally {
      setBusy(null);
    }
  }

  async function handleRefreshToken() {
    if (!user) return;
    setBusy("auth");
    addLog("refreshing token…");
    try {
      await user.getIdToken(true);
      await refreshTokenInfo(user);
      addLog("token refreshed");
    } catch (error) {
      addLog(`could not refresh token: ${errorMessage(error)}`);
    } finally {
      setBusy(null);
    }
  }

  async function handleSignOut() {
    await signOut(getFirebaseAuth());
    addLog("signed out — token discarded");
  }

  const remainingMs = tokenExpiresAt === null ? null : tokenExpiresAt - now;
  const tokenLine =
    tokenExpiresAt === null
      ? "No active token — sign in to get one."
      : remainingMs !== null && remainingMs < 0
        ? `Token expired — expired ${formatDuration(-remainingMs)} ago`
        : `Token expires at ${new Date(tokenExpiresAt).toLocaleTimeString()} — ${formatDuration(remainingMs ?? 0)} remaining`;
  const tokenColor =
    tokenExpiresAt === null
      ? "text-neutral-500"
      : (remainingMs ?? 0) < 0
        ? "text-red-500"
        : (remainingMs ?? 0) <= REFRESH_MARGIN_MS
          ? "text-orange-500"
          : "text-neutral-500";

  return (
    <main className="mx-auto flex min-h-screen w-full max-w-5xl flex-col gap-6 p-6">
      <header className="space-y-4">
        <div>
          <h1 className="text-2xl font-bold">Note Taker</h1>
          <p className="text-sm text-neutral-500">
            Cloud Firestore notes (same schema as the note_taker Rust app)
            with Firebase Auth. ID tokens live ~1 hour; this page shows when
            yours expires and rotates it automatically.
          </p>
          <p className="mt-1 text-sm font-semibold">
            {user
              ? `Signed in as ${user.email ?? "anonymous user"} — viewing note #${selectedNote?.id ?? ""}`
              : "Not signed in — sign in below to take notes."}
          </p>
        </div>

        {user ? (
          <div className="space-y-3 rounded border border-neutral-300 p-3">
            <div className="flex flex-wrap items-center gap-3 text-sm">
              <span>
                Signed in as {user.email ?? "anonymous user"} (uid {user.uid})
              </span>
              <button
                className="rounded bg-neutral-200 px-3 py-1 hover:bg-neutral-300"
                onClick={() => void handleSignOut()}
              >
                Sign out
              </button>
              <button
                className="rounded bg-neutral-200 px-3 py-1 hover:bg-neutral-300 disabled:opacity-40"
                disabled={busy !== null}
                onClick={() => void handleRefreshToken()}
              >
                ⟳ Refresh token
              </button>
            </div>
            <p className={`text-sm ${tokenColor}`}>{tokenLine}</p>

            {isAnonymous && (
              <div className="space-y-2 border-t border-neutral-300 pt-3">
                <p className="text-sm text-neutral-600">
                  Upgrade this anonymous account — link it to an
                  email/password account. Your notes stay with the same uid.
                </p>
                <div className="flex flex-wrap items-center gap-2 text-sm">
                  <label>
                    Email:{" "}
                    <input
                      className="rounded border border-neutral-300 px-2 py-1"
                      type="email"
                      placeholder="you@example.com"
                      value={email}
                      onChange={(e) => setEmail(e.target.value)}
                    />
                  </label>
                  <label>
                    Password:{" "}
                    <input
                      className="rounded border border-neutral-300 px-2 py-1"
                      type="password"
                      placeholder="password"
                      value={password}
                      onChange={(e) => setPassword(e.target.value)}
                    />
                  </label>
                  <button
                    className="rounded bg-blue-600 px-3 py-1 text-white hover:bg-blue-700 disabled:opacity-40"
                    disabled={busy !== null || !credentialsReady}
                    onClick={() => void handleLinkAccount()}
                  >
                    🔗 Link account
                  </button>
                </div>
              </div>
            )}
          </div>
        ) : (
          <div className="space-y-2 rounded border border-neutral-300 p-3">
            <div className="flex flex-wrap items-center gap-2 text-sm">
              <label>
                Email:{" "}
                <input
                  className="rounded border border-neutral-300 px-2 py-1"
                  type="email"
                  placeholder="you@example.com"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                />
              </label>
              <label>
                Password:{" "}
                <input
                  className="rounded border border-neutral-300 px-2 py-1"
                  type="password"
                  placeholder="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                />
              </label>
            </div>
            <div className="flex flex-wrap gap-2">
              <button
                className="rounded bg-blue-600 px-3 py-1 text-sm text-white hover:bg-blue-700 disabled:opacity-40"
                disabled={busy !== null || !credentialsReady}
                onClick={() =>
                  void runAuth("signing in…", () =>
                    signInWithEmailAndPassword(
                      getFirebaseAuth(),
                      trimmedEmail,
                      trimmedPassword,
                    ),
                  )
                }
              >
                🔑 Sign in
              </button>
              <button
                className="rounded bg-blue-600 px-3 py-1 text-sm text-white hover:bg-blue-700 disabled:opacity-40"
                disabled={busy !== null || !credentialsReady}
                onClick={() =>
                  void runAuth("creating account…", () =>
                    createUserWithEmailAndPassword(
                      getFirebaseAuth(),
                      trimmedEmail,
                      trimmedPassword,
                    ),
                  )
                }
              >
                ✨ Sign up
              </button>
              <button
                className="rounded bg-neutral-200 px-3 py-1 text-sm hover:bg-neutral-300 disabled:opacity-40"
                disabled={busy !== null}
                onClick={() =>
                  void runAuth("signing in anonymously…", () =>
                    signInAnonymously(getFirebaseAuth()),
                  )
                }
              >
                👤 Sign in anonymously
              </button>
            </div>
          </div>
        )}

        {!authReady && (
          <p className="text-sm text-neutral-500">Restoring session…</p>
        )}
        {log.length > 0 && (
          <ul className="space-y-0.5 text-xs text-neutral-500">
            {log.map((line, i) => (
              <li key={`${i}-${line}`}>{line}</li>
            ))}
          </ul>
        )}
      </header>

      {user && (
        <section className="grid gap-4 md:grid-cols-[280px_1fr]">
          <div className="space-y-3">
            <div className="rounded border border-neutral-300 p-3">
              <h2 className="mb-2 text-sm font-semibold">New note</h2>
              <label className="mb-1 block text-xs text-neutral-500">
                Title (document id)
                <input
                  className="mt-0.5 w-full rounded border border-neutral-300 px-2 py-1 text-sm"
                  value={newNoteId}
                  onChange={(e) => setNewNoteId(e.target.value)}
                  placeholder="my-note-title"
                />
              </label>
              <label className="mb-2 block text-xs text-neutral-500">
                Content
                <textarea
                  className="mt-0.5 w-full rounded border border-neutral-300 px-2 py-1 text-sm"
                  rows={4}
                  value={newNoteContent}
                  onChange={(e) => setNewNoteContent(e.target.value)}
                />
              </label>
              <button
                className="rounded bg-blue-600 px-3 py-1 text-sm text-white hover:bg-blue-700 disabled:opacity-40"
                disabled={busy !== null || !newNoteId.trim()}
                onClick={() => void handleCreateNote()}
              >
                Create note
              </button>
            </div>

            <div className="rounded border border-neutral-300">
              <h2 className="border-b border-neutral-300 px-3 py-2 text-sm font-semibold">
                Notes ({notes.length})
              </h2>
              <ul className="max-h-96 divide-y divide-neutral-200 overflow-y-auto">
                {notes.length === 0 && (
                  <li className="px-3 py-2 text-sm text-neutral-500">
                    No notes yet.
                  </li>
                )}
                {notes.map((note) => (
                  <li key={note.id}>
                    <button
                      className={`block w-full px-3 py-2 text-left text-sm hover:bg-neutral-100 ${
                        selectedNote?.id === note.id ? "bg-neutral-100 font-semibold" : ""
                      }`}
                      onClick={() => void handleSelectNote(note.id)}
                    >
                      <div className="truncate">{note.id}</div>
                      <div className="truncate text-xs text-neutral-500">
                        {formatDateTime(note.createdAt)}
                      </div>
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          </div>

          <div className="rounded border border-neutral-300 p-3">
            {selectedNote ? (
              <div className="space-y-3">
                <div className="text-sm">
                  <div className="font-semibold">#{selectedNote.id}</div>
                  <div className="text-xs text-neutral-500">
                    created {formatDateTime(selectedNote.createdAt)}
                    {selectedNote.updatedAt
                      ? ` · updated ${formatDateTime(selectedNote.updatedAt)}`
                      : ""}
                  </div>
                </div>
                <textarea
                  className="h-64 w-full rounded border border-neutral-300 px-2 py-1 font-mono text-sm"
                  value={editContent}
                  onChange={(e) => setEditContent(e.target.value)}
                />
                <button
                  className="rounded bg-blue-600 px-3 py-1 text-sm text-white hover:bg-blue-700 disabled:opacity-40"
                  disabled={busy !== null}
                  onClick={() => void handleSaveNote()}
                >
                  Save changes
                </button>
              </div>
            ) : (
              <p className="text-sm text-neutral-500">
                Select a note to view or edit it.
              </p>
            )}
          </div>
        </section>
      )}
    </main>
  );
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function formatDuration(ms: number): string {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(totalSeconds / 3600);
  const m = Math.floor((totalSeconds % 3600) / 60);
  const s = totalSeconds % 60;
  return h > 0
    ? `${h}h ${m}m ${s}s`
    : m > 0
      ? `${m}m ${s}s`
      : `${s}s`;
}
