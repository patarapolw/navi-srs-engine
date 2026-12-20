// Checks the wasm-bindgen bindings from JavaScript: that CardState, its
// constructor and methods, the SM-2 and FSRS states and the enums are exported,
// and behave as the engine's Rust tests say.
//
// CardState hides its `srs_state` enum, which wasm-bindgen cannot export:
// JavaScript reads and replaces it through sm2_state, fsrs_state,
// with_sm2_state and with_fsrs_state.

import assert from "node:assert/strict";
import { test } from "node:test";

import wasm from "../pkg/navi_srs_wasm.js";

const { CardState, MemoryState, SM2State, SrsRating, SrsStatus } = wasm;

const HOUR_MS = 60n * 60n * 1000n;
const DAY_MS = 24n * HOUR_MS;
const NOW_MS = 1_000n;

/** An SM-2 state with these values, set through the field setters. */
function sm2State(interval, repetitions, easeFactor) {
  const state = new SM2State();
  state.interval = interval;
  state.repetitions = repetitions;
  state.ease_factor = easeFactor;
  return state;
}

test("a new card is New, not yet due and on SM-2", () => {
  const card = new CardState();

  assert.equal(card.status, SrsStatus.New);
  assert.equal(card.due_date, undefined);
  assert.equal(card.introduced_at, undefined);
  const sm2 = card.sm2_state();
  assert.deepEqual([sm2.interval, sm2.repetitions, sm2.ease_factor], [0, 0, 2.5]);
  assert.equal(card.fsrs_state(), undefined);
});

test("Good on a new SM-2 card gives 1 day", () => {
  const card = new CardState().process_review(SrsRating.Good, NOW_MS);

  assert.equal(card.due_date, NOW_MS + DAY_MS);
  assert.equal(card.status, SrsStatus.Review);
  assert.equal(card.introduced_at, NOW_MS);
  assert.equal(card.sm2_state().interval, 1);
});

test("Good on a new FSRS card gives about 2.3 days", () => {
  const card = new CardState();
  const reviewed = card.convert_sm2_to_fsrs().process_review(SrsRating.Good, NOW_MS);

  // FSRS-6's first Good: stability w[2] = 2.3065 days, and at 0.9 retention
  // the interval equals the stability.
  const days = Number(reviewed.due_date - NOW_MS) / Number(DAY_MS);
  assert.ok(Math.abs(days - 2.3065) < 1e-4, `${days} days`);
  assert.ok(Math.abs(reviewed.fsrs_state().stability - 2.3065) < 1e-4);
  // convert_sm2_to_fsrs borrows the card: it is still usable and on SM-2.
  assert.equal(card.fsrs_state(), undefined);
});

test("Again on a new card brings it back in 1 hour", () => {
  const card = new CardState().process_review(SrsRating.Again, NOW_MS);

  assert.equal(card.due_date, NOW_MS + HOUR_MS);
  assert.equal(card.status, SrsStatus.Learning);
  assert.equal(card.is_relearning, true);
  assert.equal(card.lapses, 0);
});

test("Hard and Easy on a new card throw an Error", () => {
  const card = new CardState();

  for (const rating of [SrsRating.Hard, SrsRating.Easy]) {
    assert.throws(() => card.process_review(rating, NOW_MS), {
      name: "Error",
      message: "the card does not offer this rating",
    });
  }
  // The card is still usable after the throw.
  assert.equal(card.status, SrsStatus.New);
});

test("a saved SM-2 card loads, reviews and stays unchanged", () => {
  const card = new CardState().with_sm2_state(sm2State(6, 2, 2.5));
  card.status = SrsStatus.Review;
  card.due_date = 0n;
  card.introduced_at = 1n;

  const reviewed = card.process_review(SrsRating.Hard, NOW_MS);

  // Hard: hidden interval 6 * 1.2 = 7, due in 12 hours, ease -0.15.
  const sm2 = reviewed.sm2_state();
  assert.equal(sm2.interval, 7);
  assert.ok(Math.abs(sm2.ease_factor - 2.35) < 1e-6);
  assert.equal(reviewed.due_date, NOW_MS + 12n * HOUR_MS);
  assert.equal(reviewed.introduced_at, 1n);
  // process_review returns a new card and leaves this one unchanged.
  assert.equal(card.sm2_state().interval, 6);
  assert.equal(card.last_rating, undefined);
});

test("an FSRS card with an invalid state throws an Error", () => {
  const state = new MemoryState();
  state.stability = NaN;
  state.difficulty = 5;
  const card = new CardState().with_fsrs_state(state);
  card.status = SrsStatus.Review;
  card.last_reviewed = 0n;

  assert.throws(() => card.process_review(SrsRating.Good, NOW_MS), {
    name: "Error",
    message: "fsrs: invalid input",
  });
});
