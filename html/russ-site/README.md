# Personal site (Next.js)

- `/` — landing page linking to the resume (Google Doc)
- `/apps/notes` — note-taking app: Next.js port of the Rust app at
  `/c/Users/russj/dev/godot-tetris/rust/firebase/note_taker`.
  Firebase for login. Firestore for storage.

## Firebase config

Same `firebaseConfig` as the Rust app (project `russ-8bb71`, database
`(default)`). Values live in `lib/firebase.ts` and can be overridden with
`NEXT_PUBLIC_FIREBASE_*` env vars:

- `apiKey`: `AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM`
- `projectId`: `russ-8bb71`
- `databaseId`: `(default)`
- `authDomain`: `russ-8bb71.firebaseapp.com`
- `storageBucket`: `russ-8bb71.firebasestorage.app`
- `messagingSenderId`: `773172484876`
- `appId`: `1:773172484876:web:43c6177745ed1d7a784729`

## Features (parity with the Rust GUI)

- Sign in with email/password, sign up, or sign in anonymously
- Link an anonymous account to email/password in place (uid — and note
  ownership — is preserved via `linkWithCredential`)
- Create / list / view / edit notes in the `notes` collection with the
  same schema: `{ userId, content, createdAt, updatedAt? }`
- ID-token expiry countdown with automatic rotation 15 minutes before
  expiry, plus a manual "Refresh token" button
- Session persistence via the Firebase JS SDK (localStorage), replacing
  the Rust app's `session/refresh_token` file

## Development

```bash
npm install
npm run dev
```

Open [http://localhost:3000](http://localhost:3000).

Firestore security rules must allow the signed-in user to read/write
their own `notes` documents (see
`godot-tetris/infrastructure_as_code/firebase/firestore.rules`).

## Deploying to Vercel

```bash
npx vercel login    # once
npx vercel          # preview deployment (unique URL each time)
npx vercel --prod   # production deploy
```

Production: https://russ-site-2026.vercel.app

Deploys are manual only — the GitHub repo is intentionally not
connected to Vercel, so pushes do not trigger builds. The project link
lives in `.vercel/project.json` (committed; contains only project/org
IDs, no secrets).

**Firebase Auth authorized domains:** sign-in only works on domains
listed in the Firebase Console under *Authentication → Settings →
Authorized domains*. `localhost` is allowed by default; after deploying
you must add your `*.vercel.app` domain there or sign-in fails with
`auth/unauthorized-domain`.

## Differences from the Rust implementation

- Uses the Firebase JS SDK instead of raw Firestore/Identity Toolkit
  REST calls; the SDK handles token refresh automatically.
- Note listing filters by `userId` in the query (required by the
  security rules) and sorts client-side to avoid a composite index.
- No delete command (the Rust app doesn't implement one either).




https://russ-site-2026.vercel.app/

russjohnson09.com
