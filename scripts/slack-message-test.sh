
# SLACK_BOT_TOKEN=... . ./scripts/slack-message-test.sh
SLACK_CHANNEL_ID=G4NKS3G3D 

echo "start"


payload=$(jq -n \
  --arg channel "$SLACK_CHANNEL_ID" \
  --arg text "test" \
  '{channel: $channel, text: $text}')

  echo $payload

curl -fsS https://slack.com/api/chat.postMessage \
  -H "Authorization: Bearer $SLACK_BOT_TOKEN" \
  -H "Content-Type: application/json; charset=utf-8" \
  --data "$payload"
