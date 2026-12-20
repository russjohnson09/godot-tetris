

# Notes are stored remotely on a firestore database
https://console.firebase.google.com/project/russ-8bb71/firestore/databases/-default-

```
{
    api_key: "AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM".to_string(),
    project_id: "russ-8bb71".to_string(),
    database_id: "(default)".to_string(),
    auth_domain: "russ-8bb71.firebaseapp.com".to_string(),
    storage_bucket: "russ-8bb71.firebasestorage.app".to_string(),
    messaging_sender_id: "773172484876".to_string(),
    app_id: "1:773172484876:web:43c6177745ed1d7a784729".to_string(),
}
```

Both anonymous and email signins are allowed.

One first startup it should default to anonymous. There should be an option to link this to an existing or new email / password sign in.


The collection for notes is called notes. Users should only be able to see their own notes.

The refresh token should be stored in an appropriate location based on the os you are running on.