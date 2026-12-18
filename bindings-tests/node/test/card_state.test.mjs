// Checks the wasm-bindgen bindings from JavaScript: that CardState, its
// constructor, process_review and the enums are exported, and behave as the
// engine's Rust tests say.

import assert from "node:assert/strict";
import { test } from "node:test";

import wasm from "../pkg/navi_srs_wasm.js";

const { CardState, SrsRating, SrsStatus } = wasm;

const HOUR_MS = 60n * 60n * 1000n;
const NOW_MS = 1_000n;

test("a new card is New and due now", () => {
  const card = new CardState(NOW_MS);

  assert.equal(card.status, SrsStatus.New);
  assert.equal(card.due_date, NOW_MS);
  assert.equal(card.introduced_at, undefined);
});

test("Good on a new card gives 1 day", () => {
  const card = new CardState(NOW_MS).process_review(SrsRating.Good, NOW_MS);

  assert.equal(card.interval, 1);
  assert.equal(card.status, SrsStatus.Review);
  assert.equal(card.introduced_at, NOW_MS);
});

test("Again on a new card brings it back in 1 hour", () => {
  const card = new CardState(NOW_MS).process_review(SrsRating.Again, NOW_MS);

  assert.equal(card.due_date, NOW_MS + HOUR_MS);
  assert.equal(card.status, SrsStatus.Learning);
});

test("Hard and Easy on a new card throw an Error", () => {
  const card = new CardState(NOW_MS);

  for (const rating of [SrsRating.Hard, SrsRating.Easy]) {
    assert.throws(() => card.process_review(rating, NOW_MS), {
      name: "Error",
      message: "the card does not offer this rating",
    });
  }
  // The card is still usable after the throw.
  assert.equal(card.status, SrsStatus.New);
});

test("a saved card loads by setting fields", () => {
  const card = new CardState(0n);
  card.status = SrsStatus.Review;
  card.interval = 6;
  card.repetitions = 2;
  card.ease_factor = 2.5;
  card.introduced_at = 1n;

  const reviewed = card.process_review(SrsRating.Hard, NOW_MS);

  // Hard: hidden interval 6 * 1.2 = 7, due in 12 hours, ease -0.15.
  assert.equal(reviewed.interval, 7);
  assert.equal(reviewed.due_date, NOW_MS + 12n * HOUR_MS);
  assert.ok(Math.abs(reviewed.ease_factor - 2.35) < 1e-9);
  assert.equal(reviewed.introduced_at, 1n);
  // process_review returns a new card and leaves this one unchanged.
  assert.equal(card.interval, 6);
});
