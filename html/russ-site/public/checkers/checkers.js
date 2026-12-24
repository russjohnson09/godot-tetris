"use strict";

/* Static checkers front-end. All rules live in the Rust
 * checkers_core compiled to wasm (rust/checkers/web); this file only
 * renders the board, translates clicks into single hops, and paces
 * the AI one hop at a time — the same split the ggez app uses.
 *
 * Piece codes (checkers_web ABI): 0 empty, 1 light man, 2 light king,
 * 3 dark man, 4 dark king. A packed square is `file | rank << 4`; a
 * packed hop is `from | to << 8 | capture_flag << 16 | captured << 17`.
 */

const BOARD_SIZE = 8;
const CELL = 64;
const BOARD_PX = BOARD_SIZE * CELL;
const PIECE_RADIUS = CELL * 0.375;

// Colours mirror rust/checkers/app/src/render.rs.
const LIGHT_SQUARE = "#eed6af";
const DARK_SQUARE = "#7a4f30";
const LIGHT_PIECE = "#c63428";
const DARK_PIECE = "#202026";
const PIECE_EDGE = "#140e0c";
const SELECT_COLOR = "#ffc828";
const DEST_COLOR = "#ffdc5a";
const JUMP_COLOR = "#ff5a32";
const LAST_MOVE_FILL = "rgba(38, 191, 217, 0.35)";
const LAST_MOVE_EDGE = "rgba(20, 158, 184, 0.95)";
const HOVER_COLOR = "#ffffff";

const AI_HOP_DELAY_MS = 450;
const AI_TURN_DELAY_MS = 600;

const canvas = document.getElementById("board");
const ctx = canvas.getContext("2d");
const statusEl = document.getElementById("status");
const menuSection = document.getElementById("menu");
const gameSection = document.getElementById("game");
const loadError = document.getElementById("loadError");
const newBtn = document.getElementById("newBtn");
const undoBtn = document.getElementById("undoBtn");
const menuBtn = document.getElementById("menuBtn");
const rematchBtn = document.getElementById("rematchBtn");
const declineBtn = document.getElementById("declineBtn");

let wasm = null;
let gameHandle = -1;
// Each side is "human" or "ai".
const players = { light: "human", dark: "ai" };

// Online play (net.js): a CheckersNetSession while connected (or
// handshaking), the colour this browser plays, and the rematch
// handshake state — mirroring the Godot CheckersCore node's
// net/peer_connected/rematch_status fields.
let net = null;
let netColor = ""; // "light" (host) or "dark" (joiner)
let peerConnected = false;
let netStatus = ""; // handshake progress / errors for the status line
let rematchStatus = "none"; // "none" | "requested" | "incoming"

let selected = null; // {file, rank} of the highlighted piece
let hoverSquare = null; // {file, rank} under the cursor
let flipped = false; // board drawn with Dark at the bottom
let aiTimer = 0;
let aiPlan = []; // queued packed hops of the AI turn in progress
let message = ""; // transient status text ("jump again!", errors, …)
let drawn = false; // threefold-repetition draw (the core has no draw rule)
const positionCounts = new Map(); // position key -> times seen

// ---------- wasm loading ----------

function decodeBase64(text) {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
}

/* The rules engine ships twice (html/build.sh): as checkers.wasm for
 * normal static hosting and, because browsers refuse fetch() on
 * file:// pages, inlined as base64 in checkers.wasm.js so the page
 * also works when opened straight from disk. */
async function loadCore() {
  let bytes;
  if (typeof CHECKERS_WASM_B64 === "string") {
    bytes = decodeBase64(CHECKERS_WASM_B64);
  } else {
    bytes = new Uint8Array(await (await fetch("checkers.wasm")).arrayBuffer());
  }
  const { instance } = await WebAssembly.instantiate(bytes, {});
  wasm = instance.exports;
}

// ---------- packed-value decoding ----------

function packSquare(file, rank) {
  return file | (rank << 4);
}

function hopFrom(hop) {
  return { file: hop & 15, rank: (hop >> 4) & 15 };
}

function hopTo(hop) {
  return { file: (hop >> 8) & 15, rank: (hop >> 12) & 15 };
}

function hopIsJump(hop) {
  return (hop & 0x10000) !== 0;
}

function errorMessage(code) {
  switch (-code) {
    case 1: return "the game is over";
    case 2: return "not a playable dark square with your piece";
    case 3: return "that piece belongs to the other player";
    case 4: return "you must continue jumping with the same piece";
    case 5: return "that move is not legal here (captures are mandatory)";
    case 6: return "the destination square is occupied";
    case 7: return "that jump is not legal";
    default: return "something went wrong";
  }
}

// ---------- game state queries ----------

function isGameOver() {
  return drawn || wasm.checkers_is_game_over(gameHandle) === 1;
}

function sideToMove() {
  return wasm.checkers_current_player(gameHandle) === 1 ? "dark" : "light";
}

function humanToMove() {
  if (isGameOver() || gameHandle < 0) {
    return false;
  }
  if (net) {
    // Online: only the local colour may move, and only once the
    // data channel is actually open.
    return peerConnected && sideToMove() === netColor;
  }
  return players[sideToMove()] === "human";
}

/* Every legal single hop for the side to move (packed). The core
 * already applies mandatory captures and the mid-multi-jump lock. */
function legalHops() {
  const hops = [];
  const count = wasm.checkers_legal_step_count(gameHandle);
  for (let i = 0; i < count; i++) {
    hops.push(wasm.checkers_legal_step(gameHandle, i));
  }
  return hops;
}

function legalSources() {
  return new Set(legalHops().map((hop) => hop & 0xff));
}

function destinationsFor(square) {
  const packedFrom = packSquare(square.file, square.rank);
  return legalHops()
    .filter((hop) => (hop & 0xff) === packedFrom)
    .map((hop) => ({ ...hopTo(hop), jump: hopIsJump(hop) }));
}

/* The core has no draw rule, so the page applies the usual threefold
 * repetition convention to keep king-shuffling games — especially
 * AI-vs-AI — from running forever. */
function positionKey() {
  let key = `${wasm.checkers_current_player(gameHandle)}:${wasm.checkers_jump_from(gameHandle)}:`;
  for (let rank = 0; rank < BOARD_SIZE; rank++) {
    for (let file = 0; file < BOARD_SIZE; file++) {
      key += wasm.checkers_piece_at(gameHandle, file, rank);
    }
  }
  return key;
}

function recordPosition() {
  const key = positionKey();
  const count = (positionCounts.get(key) || 0) + 1;
  positionCounts.set(key, count);
  if (count >= 3 && !isGameOver() && !net) {
    drawn = true;
    message = "Draw — position repeated three times";
  }
}

// ---------- board display ----------

function displaySquare(file, rank) {
  return flipped
    ? { x: BOARD_SIZE - 1 - file, y: BOARD_SIZE - 1 - rank }
    : { x: file, y: rank };
}

/* Display->logical is the same flip (a 180° rotation is its own
 * inverse). */
function eventSquare(evt) {
  const rect = canvas.getBoundingClientRect();
  const scale = BOARD_PX / rect.width;
  const dx = Math.floor(((evt.clientX - rect.left) * scale) / CELL);
  const dy = Math.floor(((evt.clientY - rect.top) * scale) / CELL);
  if (dx < 0 || dy < 0 || dx >= BOARD_SIZE || dy >= BOARD_SIZE) {
    return null;
  }
  const display = { x: dx, y: dy };
  return flipped
    ? { file: BOARD_SIZE - 1 - display.x, rank: BOARD_SIZE - 1 - display.y }
    : { file: display.x, rank: display.y };
}

function squareCenter(file, rank) {
  const display = displaySquare(file, rank);
  return { x: display.x * CELL + CELL / 2, y: display.y * CELL + CELL / 2 };
}

// ---------- rendering ----------

function render() {
  const dpr = window.devicePixelRatio || 1;
  if (canvas.width !== BOARD_PX * dpr) {
    canvas.width = BOARD_PX * dpr;
    canvas.height = BOARD_PX * dpr;
  }
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  drawSquares();
  if (gameHandle >= 0) {
    drawLastMove();
    drawDestinations();
    drawSelection();
    drawHover();
    drawPieces();
  }
  updateStatus();
}

function drawSquares() {
  for (let file = 0; file < BOARD_SIZE; file++) {
    for (let rank = 0; rank < BOARD_SIZE; rank++) {
      ctx.fillStyle = (file + rank) % 2 === 1 ? DARK_SQUARE : LIGHT_SQUARE;
      ctx.fillRect(file * CELL, rank * CELL, CELL, CELL);
    }
  }
}

function drawLastMove() {
  const packed = wasm.checkers_last_move(gameHandle);
  if (packed < 0) {
    return;
  }
  for (const square of [hopFrom(packed), hopTo(packed)]) {
    const display = displaySquare(square.file, square.rank);
    ctx.fillStyle = LAST_MOVE_FILL;
    ctx.fillRect(display.x * CELL + 3, display.y * CELL + 3, CELL - 6, CELL - 6);
    ctx.strokeStyle = LAST_MOVE_EDGE;
    ctx.lineWidth = 3;
    ctx.strokeRect(display.x * CELL + 3, display.y * CELL + 3, CELL - 6, CELL - 6);
  }
}

function ring(center, radius, color, width) {
  ctx.strokeStyle = color;
  ctx.lineWidth = width;
  ctx.beginPath();
  ctx.arc(center.x, center.y, radius, 0, Math.PI * 2);
  ctx.stroke();
}

function disc(center, radius, color) {
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.arc(center.x, center.y, radius, 0, Math.PI * 2);
  ctx.fill();
}

function drawDestinations() {
  if (!selected) {
    return;
  }
  for (const dest of destinationsFor(selected)) {
    const center = squareCenter(dest.file, dest.rank);
    if (dest.jump) {
      ring(center, CELL * 0.4375, JUMP_COLOR, 4);
    } else {
      disc(center, 8, DEST_COLOR);
    }
  }
}

function drawSelection() {
  if (!selected) {
    return;
  }
  ring(squareCenter(selected.file, selected.rank), CELL / 2 - 3, SELECT_COLOR, 4);
}

function drawHover() {
  if (!hoverSquare || !humanToMove()) {
    return;
  }
  if (!legalSources().has(packSquare(hoverSquare.file, hoverSquare.rank))) {
    return;
  }
  ring(squareCenter(hoverSquare.file, hoverSquare.rank), PIECE_RADIUS + 6, HOVER_COLOR, 3);
}

function drawPieces() {
  for (let file = 0; file < BOARD_SIZE; file++) {
    for (let rank = 0; rank < BOARD_SIZE; rank++) {
      const code = wasm.checkers_piece_at(gameHandle, file, rank);
      if (code !== 0) {
        drawPiece(file, rank, code);
      }
    }
  }
}

/* One piece: dark outline disc, coloured disc, inner ring; kings get
 * five crown dots in an arc — the same glyph the ggez renderer uses. */
function drawPiece(file, rank, code) {
  const center = squareCenter(file, rank);
  disc(center, PIECE_RADIUS + 2, PIECE_EDGE);
  disc(center, PIECE_RADIUS, code <= 2 ? LIGHT_PIECE : DARK_PIECE);
  ring(center, PIECE_RADIUS - 7, LIGHT_SQUARE, 2.5);
  if (code === 2 || code === 4) {
    for (let i = 0; i < 5; i++) {
      const angle = Math.PI * (0.15 + 0.175 * i);
      disc(
        { x: center.x + Math.cos(angle) * 9, y: center.y - Math.sin(angle) * 9 },
        2.6,
        LIGHT_SQUARE,
      );
    }
  }
}

function updateStatus() {
  let text;
  if (net && !peerConnected) {
    // Still handshaking (or the handshake failed): the net status
    // line carries the progress/error instead of a turn prompt.
    text = netStatus || "Connecting…";
  } else if (drawn) {
    text = "Draw — position repeated three times";
  } else if (wasm.checkers_is_game_over(gameHandle) === 1) {
    const winner = wasm.checkers_winner(gameHandle) === 1 ? "Dark" : "Light";
    const you = net && winner === netColor ? " (you)" : "";
    text = `${winner} wins!${you}`;
  } else {
    const side = sideToMove() === "dark" ? "Dark" : "Light";
    const suffix = players[sideToMove()] === "ai" ? " (AI)" : "";
    const jumping = wasm.checkers_must_jump_again(gameHandle) === 1 ? " — jump again!" : "";
    text = `Turn: ${side}${suffix}${jumping}`;
    if (message) {
      text += `    ${message}`;
    }
  }
  const light = wasm.checkers_piece_count(gameHandle, 0);
  const dark = wasm.checkers_piece_count(gameHandle, 1);
  statusEl.textContent =
    `${text}    —    Light: ${light}  Dark: ${dark}  Moves: ${wasm.checkers_moves_made(gameHandle)}`;
  syncNetControls();
}

// Online games replace the local-only controls: no New game / Undo
// (mirroring the Godot front-end), and Rematch / Decline buttons
// appear on the finished board while the peer is still connected.
function syncNetControls() {
  const online = net !== null;
  newBtn.hidden = online;
  undoBtn.hidden = online;
  const finished =
    online &&
    wasm !== null &&
    gameHandle >= 0 &&
    wasm.checkers_is_game_over(gameHandle) === 1;
  const showRematch = finished && peerConnected;
  rematchBtn.hidden = !showRematch;
  declineBtn.hidden = !(showRematch && rematchStatus === "incoming");
  if (showRematch) {
    if (rematchStatus === "incoming") {
      rematchBtn.textContent = "Accept rematch";
    } else if (rematchStatus === "requested") {
      rematchBtn.textContent = "Waiting for opponent…";
    } else {
      rematchBtn.textContent = "Rematch";
    }
    rematchBtn.disabled = rematchStatus === "requested";
  } else {
    rematchBtn.disabled = false;
  }
}

// ---------- moves ----------

/* Play one hop and refresh every piece of UI state it can change:
 * selection, transient message, repetition tracking, AI scheduling.
 * `sendMove === false` marks a hop received from the peer — it is
 * applied to the board but never echoed back over the wire. */
function applyStep(from, to, sendMove) {
  const mover = sideToMove();
  const result = wasm.checkers_make_step(gameHandle, from.file, from.rank, to.file, to.rank);
  if (result < 0) {
    message = errorMessage(result);
    selected = null;
    render();
    return false;
  }
  if (sendMove !== false && net && mover === netColor) {
    net.send(formatMove(from, to));
  }
  const crowned = (result & 4) !== 0;
  const captured = (result & 8) !== 0;
  if (wasm.checkers_must_jump_again(gameHandle) === 1) {
    selected = { file: to.file, rank: to.rank };
    message = "jump again!";
  } else {
    selected = null;
    message = crowned ? "crowned a king!" : captured ? "captured!" : "";
    recordPosition();
  }
  render();
  const midJump = wasm.checkers_must_jump_again(gameHandle) === 1;
  scheduleAi(midJump ? AI_HOP_DELAY_MS : AI_TURN_DELAY_MS);
  return true;
}

function handleSquare(square) {
  if (selected) {
    const dest = destinationsFor(selected)
      .find((d) => d.file === square.file && d.rank === square.rank);
    if (dest) {
      applyStep(selected, square);
      return;
    }
  }
  if (legalSources().has(packSquare(square.file, square.rank))) {
    const samePiece =
      selected && selected.file === square.file && selected.rank === square.rank;
    selected = samePiece ? null : square;
    message = "";
    render();
    return;
  }
  // Clicking anywhere else deselects — except mid-multi-jump, where
  // the core locks the turn to the jumping piece anyway.
  if (selected && wasm.checkers_must_jump_again(gameHandle) !== 1) {
    selected = null;
    render();
  }
}

// ---------- AI pacing ----------

function scheduleAi(delay = AI_TURN_DELAY_MS) {
  clearTimeout(aiTimer);
  if (!isGameOver() && players[sideToMove()] === "ai") {
    aiTimer = setTimeout(aiStep, delay);
  }
}

/* One AI hop per call so multi-jumps play out visibly. The full turn
 * is read out of the core once (checkers_ai_turn clears on the first
 * applied hop), then fed back through make_step one hop at a time. */
function aiStep() {
  if (isGameOver() || players[sideToMove()] !== "ai") {
    return;
  }
  if (aiPlan.length === 0) {
    if (wasm.checkers_must_jump_again(gameHandle) === 1) {
      // Mid-multi-jump (e.g. after an undo landed mid-sequence):
      // best_turn only plans whole turns, so continue with the first
      // legal hop — the core forces the sequence to complete anyway.
      const hops = legalHops();
      if (hops.length > 0) {
        aiPlan.push(hops[0]);
      }
    } else {
      const hopCount = wasm.checkers_ai_turn(gameHandle);
      for (let i = 0; i < hopCount; i++) {
        aiPlan.push(wasm.checkers_ai_turn_hop(gameHandle, i));
      }
    }
  }
  const hop = aiPlan.shift();
  if (hop === undefined) {
    return;
  }
  applyStep(hopFrom(hop), hopTo(hop));
}

// ---------- screens and input ----------

/* Reset the board to the standard start position and clear every
 * piece of per-game UI state. Shared by local games, networked
 * games and rematches (a rematch keeps the connection, so it goes
 * through startNetGame's caller, not startGame). */
function resetBoard() {
  clearTimeout(aiTimer);
  aiPlan = [];
  selected = null;
  drawn = false;
  positionCounts.clear();
  message = "";
  if (gameHandle < 0) {
    gameHandle = wasm.checkers_new();
  } else {
    wasm.checkers_reset(gameHandle);
  }
  recordPosition();
}

function startGame() {
  if (!wasm) {
    return;
  }
  players.light = document.getElementById("lightSide").value;
  players.dark = document.getElementById("darkSide").value;
  // Human at the bottom: flip only when the lone human side is Dark,
  // mirroring the ggez app's local-game rule.
  flipped = players.dark === "human" && players.light === "ai";
  resetBoard();
  menuSection.hidden = true;
  gameSection.hidden = false;
  render();
  scheduleAi();
}

function showMenu() {
  closeNet();
  clearTimeout(aiTimer);
  aiPlan = [];
  gameSection.hidden = true;
  menuSection.hidden = false;
  refreshHostedGames();
}

canvas.addEventListener("click", (evt) => {
  if (!wasm || !humanToMove()) {
    return;
  }
  const square = eventSquare(evt);
  if (square) {
    handleSquare(square);
  }
});

canvas.addEventListener("mousemove", (evt) => {
  const square = eventSquare(evt);
  const changed =
    (square === null) !== (hoverSquare === null) ||
    (square && hoverSquare && (square.file !== hoverSquare.file || square.rank !== hoverSquare.rank));
  if (changed) {
    hoverSquare = square;
    render();
  }
});

document.getElementById("startBtn").addEventListener("click", startGame);
newBtn.addEventListener("click", startGame);
menuBtn.addEventListener("click", showMenu);
undoBtn.addEventListener("click", undoHop);
rematchBtn.addEventListener("click", requestRematch);
declineBtn.addEventListener("click", declineRematch);

function undoHop() {
  if (!wasm || gameHandle < 0 || net) {
    // Undo is local-only, matching the Godot front-end.
    return;
  }
  clearTimeout(aiTimer);
  aiPlan = [];
  if (wasm.checkers_undo(gameHandle) === 1) {
    selected = null;
    message = "";
    render();
  }
  scheduleAi();
}

document.addEventListener("keydown", (evt) => {
  if (gameSection.hidden || !wasm) {
    return;
  }
  if (evt.key === " ") {
    evt.preventDefault();
    if (!net) {
      startGame();
    }
  } else if (evt.key === "u" || evt.key === "U") {
    undoHop();
  } else if (evt.key === "Escape" || evt.key === "q" || evt.key === "Q") {
    showMenu();
  }
});

// ---------- online play (net.js) ----------

/* Wire format helpers — the same strings checkers_network uses:
 * `move <from-file> <from-rank> <to-file> <to-rank>` per hop and
 * the rematch_request/accept/decline sentinels. */
function formatMove(from, to) {
  return `move ${from.file} ${from.rank} ${to.file} ${to.rank}`;
}

function parseMove(text) {
  const parts = text.trim().split(/\s+/);
  if (parts.length !== 5 || parts[0] !== "move") {
    return null;
  }
  const n = parts.slice(1).map(Number);
  if (n.some((v) => !Number.isInteger(v) || v < 0 || v > 15)) {
    return null;
  }
  return { from: { file: n[0], rank: n[1] }, to: { file: n[2], rank: n[3] } };
}

function parseRematch(text) {
  if (text === "rematch_request") {
    return "request";
  }
  if (text === "rematch_accept") {
    return "accept";
  }
  if (text === "rematch_decline") {
    return "decline";
  }
  return null;
}

function handleNetText(text) {
  if (!net) {
    return;
  }
  const rematch = parseRematch(text);
  if (rematch) {
    handleRematch(rematch);
    return;
  }
  const move = parseMove(text);
  if (move) {
    // A hop from the peer: apply it for the side to move, never
    // echo it back. An illegal hop means the boards desynced —
    // report it like the Godot front-end does.
    if (!applyStep(move.from, move.to, false)) {
      message = "Ignored an out-of-sync move from the opponent";
      render();
    }
  }
}

/* One rematch-control message from the peer — the same state
 * machine as CheckersCore::handle_rematch: offers only count on
 * the finished board with the peer still connected. */
function handleRematch(kind) {
  if (!net || !peerConnected || !isGameOver()) {
    return;
  }
  if (kind === "request") {
    if (rematchStatus === "none") {
      rematchStatus = "incoming";
      message = "Opponent wants a rematch!";
      render();
    } else if (rematchStatus === "requested") {
      // Offers crossed: mutual agreement.
      startRematchGame();
    }
  } else if (kind === "accept") {
    if (rematchStatus === "requested") {
      startRematchGame();
    }
  } else if (kind === "decline") {
    if (rematchStatus === "requested") {
      rematchStatus = "none";
      message = "Opponent declined the rematch";
      render();
    }
  }
}

function requestRematch() {
  if (!net || !peerConnected || !isGameOver() || rematchStatus === "requested") {
    return;
  }
  if (rematchStatus === "incoming") {
    // The peer already offered: our click accepts theirs.
    net.send("rematch_accept");
    startRematchGame();
    return;
  }
  net.send("rematch_request");
  rematchStatus = "requested";
  render();
}

function declineRematch() {
  if (!net || rematchStatus !== "incoming") {
    return;
  }
  net.send("rematch_decline");
  rematchStatus = "none";
  render();
}

/* Both sides agreed: reset the board and play again on the same
 * connection (session and colours are kept). Dark — the joiner —
 * moves first in every round, exactly like the first game. */
function startRematchGame() {
  rematchStatus = "none";
  resetBoard();
  netStatus = "";
  message = "Rematch — Dark to move";
  render();
}

function closeNet() {
  if (net) {
    net.close();
    net = null;
  }
  netColor = "";
  peerConnected = false;
  rematchStatus = "none";
  netStatus = "";
}

/* Enter the game screen for an online match (`net` must already
 * hold the session). `color` is "light" for the host, "dark" for
 * the joiner; `label` is the session text shown while waiting. */
function startNetGame(color, sessionLabel) {
  players.light = "human";
  players.dark = "human";
  netColor = color;
  flipped = color === "dark";
  peerConnected = false;
  rematchStatus = "none";
  netStatus = `Session ${sessionLabel} — waiting for opponent… (you are ${color === "light" ? "Light" : "Dark"})`;
  resetBoard();
  menuSection.hidden = true;
  gameSection.hidden = false;
  render();
}

function connectOnline(kind, fields) {
  if (!wasm) {
    return;
  }
  closeNet();
  const name = (fields.name || "").trim();
  const session = new CheckersNetSession({
    // Every callback is ignored once `net` points at a different
    // session, so a torn-down handshake can't write into a newer
    // game.
    onStatus: (text) => {
      if (net !== session) {
        return;
      }
      netStatus = text;
      render();
    },
    onConnected: (peer) => {
      if (net !== session) {
        return;
      }
      peerConnected = true;
      rematchStatus = "none";
      netStatus = "";
      message = `Connected to ${peer}!`;
      render();
    },
    onMessage: (text) => {
      if (net === session) {
        handleNetText(text);
      }
    },
    onClosed: () => {
      if (net !== session) {
        return;
      }
      peerConnected = false;
      rematchStatus = "none";
      netStatus = "Opponent disconnected";
      render();
    },
    onError: (text) => {
      if (net !== session) {
        return;
      }
      netStatus = `Connection error: ${text}`;
      render();
    },
  });
  net = session;
  startNetGame(kind === "host" ? "light" : "dark", fields.session || "(hosting)");
  const handshake =
    kind === "host"
      ? session.host(name, fields.gameName)
      : session.join(name, fields.session);
  handshake.catch((error) => {
    const text = String(error && error.message ? error.message : error);
    if (/cancelled/i.test(text)) {
      return; // user left via Menu; closeNet already ran
    }
    netStatus = `Online play failed: ${text}`;
    render();
  });
}

// ---------- online menu ----------

const playerNameInput = document.getElementById("playerName");
const gameNameInput = document.getElementById("gameName");
const sessionInput = document.getElementById("sessionCode");
const hostBtn = document.getElementById("hostBtn");
const joinBtn = document.getElementById("joinBtn");
const refreshBtn = document.getElementById("refreshBtn");
const onlineStatusEl = document.getElementById("onlineStatus");
const gamesListEl = document.getElementById("gamesList");

function setOnlineStatus(text) {
  onlineStatusEl.textContent = text || "";
  onlineStatusEl.hidden = !text;
}

function shortTimestamp(rfc3339) {
  const trimmed = (rfc3339 || "").trim();
  return trimmed ? trimmed.slice(0, 16).replace("T", " ") : "unknown time";
}

let hostedGames = [];
let selectedGameSession = "";
let gamesLoading = false;

async function refreshHostedGames() {
  if (gamesLoading) {
    return;
  }
  gamesLoading = true;
  setOnlineStatus("Loading open games…");
  try {
    hostedGames = await listHostedGames();
    setOnlineStatus(
      hostedGames.length === 0 ? "No open games right now." : "",
    );
  } catch (error) {
    hostedGames = [];
    setOnlineStatus(`Could not list games: ${error.message || error}`);
  } finally {
    gamesLoading = false;
    renderGamesList();
  }
}

function renderGamesList() {
  gamesListEl.innerHTML = "";
  selectedGameSession = "";
  joinBtn.disabled = sessionInput.value.trim() === "";
  for (const game of hostedGames) {
    const host = (game.hostName || "").trim() || "unknown host";
    const li = document.createElement("li");
    li.textContent = `${game.displayName} · host ${host} · ${shortTimestamp(game.createdAt)}`;
    li.dataset.session = game.session;
    li.addEventListener("click", () => {
      selectedGameSession = game.session;
      sessionInput.value = game.session;
      for (const item of gamesListEl.children) {
        item.classList.toggle("selected", item === li);
      }
      joinBtn.disabled = false;
    });
    li.addEventListener("dblclick", () => {
      selectedGameSession = game.session;
      sessionInput.value = game.session;
      startJoin();
    });
    gamesListEl.appendChild(li);
  }
}

function onlineFields() {
  return {
    name: playerNameInput.value,
    gameName: gameNameInput.value,
    session: sessionInput.value.trim() || selectedGameSession,
  };
}

function startHost() {
  connectOnline("host", onlineFields());
}

function startJoin() {
  const fields = onlineFields();
  if (!fields.session) {
    setOnlineStatus("Pick a game from the list or type the host's session code first.");
    return;
  }
  connectOnline("join", fields);
}

hostBtn.addEventListener("click", startHost);
joinBtn.addEventListener("click", startJoin);
refreshBtn.addEventListener("click", refreshHostedGames);
sessionInput.addEventListener("input", () => {
  selectedGameSession = "";
  joinBtn.disabled = sessionInput.value.trim() === "";
  for (const item of gamesListEl.children) {
    item.classList.remove("selected");
  }
});

// Populate the lobby list once on load (also signs in anonymously
// on first use — the same provider the Godot client offers), then
// keep it fresh while the menu is up so a game hosted in another
// tab appears without a manual refresh.
refreshHostedGames();
setInterval(() => {
  if (!menuSection.hidden && !net) {
    refreshHostedGames();
  }
}, 15000);

loadCore().catch((err) => {
  loadError.textContent = `Could not load the game engine (checkers.wasm): ${err}`;
  loadError.hidden = false;
});
