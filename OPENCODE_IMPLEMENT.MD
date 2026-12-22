# Implementation Summary: Firebase Login on Board Games Game Select Page

Added Firebase authentication options (`Sign in temp` and `Sign in email`) to the main game select page (`godot/board_games/game_select.tscn` and `godot/board_games/game_select_android.tscn`, along with their underlying scripts `game_select.gd` and `game_select_android.gd`), allowing players to authenticate anonymously or via email before or while choosing a game.

## Changes Made:
1. **Game Select Scene & UI**:
   - Ensured the `SignInTempBtn` and `SignInEmailBtn` options are available on both desktop and Android main game select pages.
   - Connected these buttons to trigger anonymous session authentication and the online popup auth form respectively via `CheckersCore`.
   - Handled dynamic UI updates through `_on_auth_changed()` to toggle visibility depending on sign-in state.
2. **Implementation Documentation**:
   - Documented the changes in `OPENCODE_IMPLEMENT.MD`.
