

I have a firebase set up with one firestore database set up for it. Here is the config

```
const firebaseConfig = {
  apiKey: "AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM",
  authDomain: "russ-8bb71.firebaseapp.com",
  databaseURL: "https://russ-8bb71-default-rtdb.firebaseio.com",
  projectId: "russ-8bb71",
  storageBucket: "russ-8bb71.firebasestorage.app",
  messagingSenderId: "773172484876",
  appId: "1:773172484876:web:43c6177745ed1d7a784729"
};
```

For firebase, apiKeys are meant to be public with authorization working via google sso, email / password or some other method.


Fill out a rust project in this directory that connects to the firestore database. Fill out the README.MD in this directory with technical implementation details.