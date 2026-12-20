```bash
npm install -g firebase-tools
firebase login
firebase deploy --only firestore:rules
```



# Firestore Security Rules (Infrastructure as Code)

This repository contains the Firestore security rules for the `note_taker` project. The rules are stored in a dedicated directory so they can be version-controlled and deployed independently of the Rust code.

## Directory structure

```
infrastructure_as_code/
└── firebase/
    ├── firestore.rules      # The security rules (this file)
    └── README.md            # Instructions for deploying and managing rules
```

## Deploying the rules

To deploy the Firestore security rules to your Firebase project, run:

```bash
# 1. Navigate to the firebase directory
cd infrastructure_as_code/firebase

# 2. Deploy the rules (this will apply to the active Firebase project)
firebase deploy --only firestore:rules
```

### Important notes:

- The rules are attached to the **database ID** you specify in `firebase.json`. If you have multiple databases (e.g., `(default)` and `mydb`), you need to deploy to each one individually:

```bash
# Deploy to the default database
firebase deploy --only firestore:rules

# Deploy to a named database (if configured in firebase.json)
firebase deploy --only firestore:mydb
```

- Make sure you have the correct **Firebase project** selected. You can check your current project with:

```bash
firebase use --list
```

- If you need to set the project ID explicitly:

```bash
firebase use --add russ-8bb71
```

## Configuring the database ID

The security rules are attached to a specific database ID. To configure this:

1. **Edit `firebase.json`** in your project root (or create it if it doesn't exist):

```json
{
  "firestore": [
    {
      "database": "(default)",
      "rules": "infrastructure_as_code/firebase/firestore.rules"
    },
    {
      "database": "mydb",
      "rules": "infrastructure_as_code/firebase/firestore.rules"
    }
  ]
}
```

2. **Deploy the rules** for the specific database:

```bash
# For the default database
firebase deploy --only firestore:rules

# For a named database
firebase deploy --only firestore:mydb
```

## Testing the rules

You can test the rules locally using the Firebase emulators:

```bash
# Start the emulators (this will start Firestore and Auth emulators)
firebase emulators start --only firestore,auth

# Then use the Firebase CLI to test rules:
firebase deploy --only firestore:rules --only firestore:auth
```

## Troubleshooting

- **Permission denied errors**: Make sure the rules are deployed to the correct database and that you're signed in with a valid Firebase account.
- **Rules not applying**: Verify that the `firebase.json` file correctly references the rules file and that the database ID matches what you deployed to.
- **CLI not recognizing the command**: Ensure you have the latest version of the Firebase CLI installed:

```bash
npm install -g firebase-tools
```

## Example workflow

```bash
# 1. Initialize Firebase (if not already done)
firebase init --only firestore

# 2. Configure the database ID in firebase.json (if needed)
# 2. Configure the project ID
firebase use --add your-project-id

# 3. Deploy the rules
cd infrastructure_as_code/firebase
firebase deploy --only firestore:rules

# 4. Verify deployment
firebase deploy --only firestore:rules --only firestore:auth
```

## References

- [Firebase CLI documentation](https://firebase.google.com/docs/cli)
- [Firestore security rules reference](https://firebase.google.com/docs/rules)