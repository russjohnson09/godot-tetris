# Google Play closed testing: testers, timeline, and later updates

Status: **research only** — this note answers the follow-up questions
left by [CHESS_GOOGLE_PLAY_AND_STEAM_RELEASE.MD](CHESS_GOOGLE_PLAY_AND_STEAM_RELEASE.MD),
ignoring Steam as requested. Official Play Console help was fetched
on 2026-12-13 and is linked inline, per `../AGENTS.MD`. Re-check the
pages at submission time; Google changes these rules.

## Questions

1. Is there a beta where anonymous testers can be used, so testers do
   not have to be people the developer personally knows?
2. Is there a limited timeline for this testing?
3. Will new features or minor bug fixes require a new round of
   12 testers?

## Short answers

1. **No Google-run anonymous tester pool is described in the official
   testing documentation.** Closed testing is still the required
   route before production access for a new personal account. A
   stranger may be a tester as far as the mechanism is concerned:
   Play Console adds testers by email list or Google Group, and each
   person then uses the opt-in link with a Google Account. Google's
   own recruitment guidance is broader than "people you know": it
   suggests personal/professional networks, communities where
   potential users already gather, and social media invitations.
   [[App testing requirements for new personal developer
   accounts](https://support.google.com/googleplay/android-developer/answer/14151465);
   [Set up an open, closed, or internal
   test](https://support.google.com/googleplay/android-developer/answer/9845334)]
2. **The limited window is a minimum qualifying window, not a total
   campaign deadline.** At application time, at least 12 testers
   must have been opted in **continuously for the preceding 14
   days**. A tester who opts out and back in restarts their own
   consecutive 14 days. The fetched official pages state no maximum
   deadline for finishing the campaign.
3. **No repeat 12-tester/14-day round is required merely because a
   later version adds features or fixes bugs.** The rule is a gate
   for first production access. Once approved, the app can use the
   Production and Open testing tracks; Google still advises thorough
   testing before production updates, and normal release review can
   still apply.

## What the official rule actually requires

For personal developer accounts created after 2023-11-13, Google
requires a closed test for the app with at least 12 testers opted in
continuously for at least 14 days before applying for production
access. Production and pre-registration remain disabled until the
requirements are met. Internal testing is optional and does not
replace the closed test; open testing becomes available only after
production access is gained.
([testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465))

The closed-test application asks how testers were recruited, whether
they used the available features, how their usage compared with
expected production use, and a summary of feedback received. If
fewer than 12 testers remain opted in or engagement was
insufficient, Google may require continued closed testing. Review
usually takes seven days or less, but can occasionally take longer.
([testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465))

## Tester recruitment, concretely

Closed-test managers can use:

- an email list saved in Play Console (up to 2,000 addresses per
  list), or
- a Google Group whose members can join the test.

Testers need a Google Account or Google Workspace account, must be
included in the list/group, and must actively opt in through the
shareable link. The opt-in page explains tester responsibilities.
Internal-test opt-in does not count as closed-test opt-in: that user
must opt out of internal testing and then opt in to the closed test.
([Set up an open, closed, or internal
test](https://support.google.com/googleplay/android-developer/answer/9845334))

Practical implication for chess: recruit a surplus (for example
18–25 people) from chess/board-game groups, local clubs, online
game communities, and public posts — not only friends and family.
Google explicitly recommends communities and social-media sign-up
invitations, and says a diverse tester group representing the
intended audience is more useful.
([testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465))

Keep the ask small and specific, because the requirement is
*continuous opt-in*, not daily play:

1. "Please stay opted in for at least 14 days from your opt-in
   date; opting out restarts your qualifying period."
2. "Install, finish at least one game against the AI, and try
   saving/resuming after backgrounding the app."
3. "Report bugs through the feedback address shown on the opt-in
   page, or by private Play feedback."

The continuous-opt-in mechanic has an important failure mode: losing
one tester below 12 during the window invalidates the *count at
application time*, even if more than 12 people tested on scattered
days. Recruiting a buffer and sending one midpoint reminder ("still
opted in?") is the simplest mitigation. Google also warns testers
explicitly that they must remain opted in continuously for at
least 14 days.
([testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465))

Note what "anonymous" can and cannot mean here: testers are not
public — the app is invisible to search during a closed test and
feedback from testers does not affect the public rating — but the
developer must hold their email addresses or group membership, and
each tester must consciously opt in. There is no official
"Google finds 12 strangers for you" track in the fetched pages.
([Set up an open, closed, or internal
test](https://support.google.com/googleplay/android-developer/answer/9845334))

## Timeline, concretely

- Day 0 for a tester = the day they opt in to the closed test.
- A tester counts only after 14 **consecutive** opted-in days; an
  opt-out/opt-in breaks the streak.
- When you apply, at least 12 testers must satisfy that condition
  for the preceding 14 days.
- There is no stated expiry such as "finish within 30 days", and
  the application review usually takes seven days or less.
  ([testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465))

So the operational deadline is soft but real: the longer recruitment
drags on, the more likely early testers drift away before a full
12-person/14-day window overlaps. Start the clock only when at
least 12 (preferably more) people are ready to opt in the same
week, and apply promptly once the window completes.

## Later versions: features and bug fixes

The 12-tester/14-day test is fulfilled for the app's production
access application. After approval, Google states the developer
can access Production and Open testing, while continuing thorough
testing before publishing production updates. Nothing in the
fetched requirements page says a bug-fix release or a feature
update re-triggers a fresh 12-tester closed test; updates instead
follow the ordinary release/review process.
([testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465))

Two caveats keep this honest:

- If the production-access application is rejected for too few
  testers or insufficient engagement, expect to **continue the
  existing closed test** rather than start over with new people.
- This covers only the closed-testing gate. Policy declarations,
  content rating, target-API deadlines, and per-release review
  obligations still apply to later versions.

## Recommended sequence for this repository

1. Finish app setup and run a short internal test (up to 100
   testers, minutes to publish) to shake out install/export bugs.
2. Recruit 18–25 testers from board-game/chess communities and
   public posts; add them via one saved email list.
3. Release the near-final build to closed testing, send the
   opt-in link with the three instructions above, and collect a
   written feedback log.
4. After the 14-day window completes with at least 12 still
   opted in, apply for production access, summarising recruitment,
   engagement, and changes made from feedback.
5. Ship later chess versions through staged production rollout;
   keep using closed/open testing voluntarily for risky changes,
   not because the 12/14 gate repeats.

## Sources

- [App testing requirements for new personal developer
  accounts](https://support.google.com/googleplay/android-developer/answer/14151465)
  — 12 testers, 14 continuous days, recruitment guidance,
  application contents, review timing, FAQ on continuous opt-in.
- [Set up an open, closed, or internal
  test](https://support.google.com/googleplay/android-developer/answer/9845334)
  — tester lists/Google Groups, opt-in links, track differences,
  internal-vs-closed opt-in interaction.
