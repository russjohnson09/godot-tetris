class_name BeatTracker
extends RefCounted
## Sliding-window tap counter for the BPM tapper (see README.MD).
##
## The BPM reading is defined by the task spec, not by tap-to-tap
## intervals: count the taps inside a rolling window of the last
## WINDOW_SECONDS (5s) seconds and multiply by BPM_MULTIPLIER (12),
## i.e. beats-per-minute = beats-in-5-seconds * (60 / 5).
##
## Times are plain seconds supplied by the caller (the UI passes
## `Time.get_ticks_msec() / 1000.0`), so the counting can be driven
## deterministically from tests with synthetic timestamps.

const WINDOW_SECONDS := 5.0
const BPM_MULTIPLIER := 12 ## 60 seconds / 5-second window

var _tap_times: Array[float] = []


func tap(now_sec: float) -> void:
	_tap_times.append(now_sec)


func prune(now_sec: float) -> void:
	## Drop taps at or before the window cutoff, so a tap exactly
	## WINDOW_SECONDS old no longer counts.
	var cutoff := now_sec - WINDOW_SECONDS
	while not _tap_times.is_empty() and _tap_times[0] <= cutoff:
		_tap_times.pop_front()


func tap_count(now_sec: float) -> int:
	prune(now_sec)
	return _tap_times.size()


func bpm(now_sec: float) -> int:
	return tap_count(now_sec) * BPM_MULTIPLIER


func reset() -> void:
	_tap_times.clear()
