import { initializeApp, getApps, getApp, type FirebaseApp } from "firebase/app";
import { getAuth, type Auth } from "firebase/auth";
import { getFirestore, type Firestore } from "firebase/firestore";

// Same firebaseConfig values as the Rust note_taker defaults
// (rust/firebase/note_taker README.MD). NEXT_PUBLIC_FIREBASE_* env vars
// override them, mirroring the Rust crate's env overrides.
const firebaseConfig = {
  apiKey:
    process.env.NEXT_PUBLIC_FIREBASE_API_KEY ??
    "AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM",
  projectId: process.env.NEXT_PUBLIC_FIREBASE_PROJECT_ID ?? "russ-8bb71",
  // Not used by the web SDK directly, kept for parity with the Rust config.
  databaseId: process.env.NEXT_PUBLIC_FIREBASE_DATABASE_ID ?? "(default)",
  authDomain:
    process.env.NEXT_PUBLIC_FIREBASE_AUTH_DOMAIN ??
    "russ-8bb71.firebaseapp.com",
  storageBucket:
    process.env.NEXT_PUBLIC_FIREBASE_STORAGE_BUCKET ??
    "russ-8bb71.firebasestorage.app",
  messagingSenderId:
    process.env.NEXT_PUBLIC_FIREBASE_MESSAGING_SENDER_ID ?? "773172484876",
  appId:
    process.env.NEXT_PUBLIC_FIREBASE_APP_ID ??
    "1:773172484876:web:43c6177745ed1d7a784729",
};

export function getFirebaseApp(): FirebaseApp {
  return getApps().length ? getApp() : initializeApp(firebaseConfig);
}

let authInstance: Auth | null = null;
export function getFirebaseAuth(): Auth {
  if (!authInstance) {
    authInstance = getAuth(getFirebaseApp());
  }
  return authInstance;
}

let firestoreInstance: Firestore | null = null;
export function getFirebaseFirestore(): Firestore {
  if (!firestoreInstance) {
    firestoreInstance = getFirestore(getFirebaseApp());
  }
  return firestoreInstance;
}
