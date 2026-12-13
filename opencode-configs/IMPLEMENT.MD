Process unchecked tasks in order from BOT_TASKS.MD.

After each task is complete add all modified files (`git add -Av`) and commit them with a summary (`git commit -m "<SUMMARY_OF_CHANGE>"`).

Update the checklist itself as a separate commit only after the first commit succeeds.

Use scripts/send-slack-message to communicate steps you are about to take and steps completed.