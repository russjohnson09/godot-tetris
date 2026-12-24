import {
  collection,
  doc,
  getDoc,
  getDocs,
  limit,
  query,
  setDoc,
  Timestamp,
  updateDoc,
  where,
  type DocumentData,
  type Firestore,
} from "firebase/firestore";

// Port of the Rust note_taker data model:
//   notes/{noteId} = { userId, content, createdAt, updatedAt? }
// Field names must match rust/firebase/note_taker/src/lib.rs exactly —
// the Firestore security rules key on `userId`.

export interface Note {
  id: string;
  userId: string;
  content: string;
  /** Milliseconds since epoch, parsed from the Firestore timestamp. */
  createdAt: number;
  updatedAt: number | null;
}

const NOTES_COLLECTION = "notes";
const LIST_LIMIT = 200;

/// Port of `sanitize_note_id` in the Rust crate: document IDs cannot
/// contain `/`, be `.`/`..`, or match `__.*__`.
export function sanitizeNoteId(name: string): string {
  const trimmed = name.trim();
  if (!trimmed) {
    throw new Error("note must not be empty");
  }
  let id = trimmed.replaceAll("/", "-");
  if (id === "." || id === "..") {
    id = id.replaceAll(".", "_");
  }
  if (id.length >= 4 && id.startsWith("__") && id.endsWith("__")) {
    id = `_${id}`;
  }
  return id;
}

function tsToMillis(value: unknown): number {
  if (value instanceof Timestamp) {
    return value.toMillis();
  }
  if (typeof value === "string") {
    const parsed = Date.parse(value);
    return Number.isNaN(parsed) ? 0 : parsed;
  }
  return 0;
}

function parseNote(id: string, data: DocumentData): Note {
  return {
    id,
    userId: typeof data.userId === "string" ? data.userId : "",
    content: typeof data.content === "string" ? data.content : "",
    createdAt: tsToMillis(data.createdAt),
    updatedAt:
      data.updatedAt === undefined || data.updatedAt === null
        ? null
        : tsToMillis(data.updatedAt),
  };
}

function notesCollection(db: Firestore) {
  return collection(db, NOTES_COLLECTION);
}

/// Create a note. Throws if a document with the same id already exists
/// (the Rust client surfaces this as ALREADY_EXISTS).
export async function createNote(
  db: Firestore,
  userId: string,
  noteId: string,
  content: string,
): Promise<Note> {
  const id = sanitizeNoteId(noteId);
  const ref = doc(notesCollection(db), id);
  const existing = await getDoc(ref);
  if (existing.exists()) {
    throw new Error(`Note '${id}' already exists`);
  }
  const now = Timestamp.now();
  await setDoc(ref, {
    userId,
    content,
    createdAt: now,
    // `updatedAt` is intentionally omitted on create, matching the Rust client.
  });
  return { id, userId, content, createdAt: now.toMillis(), updatedAt: null };
}

/// Get a single note by id. Returns null when it does not exist.
export async function getNote(
  db: Firestore,
  noteId: string,
): Promise<Note | null> {
  const id = sanitizeNoteId(noteId);
  const snap = await getDoc(doc(notesCollection(db), id));
  if (!snap.exists()) return null;
  return parseNote(snap.id, snap.data());
}

/// List the signed-in user's notes, newest first.
///
/// Like the Rust client this avoids a server-side `orderBy createdAt`
/// combined with the `userId` filter (which would require a composite
/// index): we query by `userId` only — which the security rules require
/// anyway — and sort client-side.
export async function listNotes(db: Firestore, userId: string): Promise<Note[]> {
  const q = query(
    notesCollection(db),
    where("userId", "==", userId),
    limit(LIST_LIMIT),
  );
  const snap = await getDocs(q);
  const notes = snap.docs.map((d) => parseNote(d.id, d.data()));
  notes.sort((a, b) => b.createdAt - a.createdAt);
  return notes;
}

/// Update a note's content (and `updatedAt`), mirroring the Rust
/// client's PATCH of `content` + `updatedAt`.
export async function updateNote(
  db: Firestore,
  noteId: string,
  content: string,
): Promise<Note> {
  const id = sanitizeNoteId(noteId);
  const ref = doc(notesCollection(db), id);
  const updatedAt = Timestamp.now();
  await updateDoc(ref, { content, updatedAt });
  const snap = await getDoc(ref);
  return parseNote(id, snap.data() ?? {});
}
