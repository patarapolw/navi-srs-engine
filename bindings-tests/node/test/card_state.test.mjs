// Checks the wasm-bindgen bindings from JavaScript: that CardState, its
// methods and the enums are exported.
//
// CardState has no JavaScript constructor and hides its SM-2 or FSRS state
// (`srs_state`), so JavaScript cannot make a card yet. Reviews are tested here once
// the engine exports a way to make one.

import assert from "node:assert/strict";
import { test } from "node:test";

import wasm from "../pkg/navi_srs_wasm.js";

const { CardState, SrsRating, SrsStatus } = wasm;

test("CardState exports its methods", () => {
  assert.equal(typeof CardState.prototype.process_review, "function");
  assert.equal(typeof CardState.prototype.convert_sm2_to_fsrs, "function");
});

test("CardState exports its plain fields", () => {
  const fields = [
    "is_relearning",
    "status",
    "lapses",
    "due_date",
    "last_reviewed",
    "last_rating",
    "last_mistake_date",
    "introduced_at",
  ];
  for (const field of fields) {
    const property = Object.getOwnPropertyDescriptor(CardState.prototype, field);
    assert.ok(property?.get && property?.set, `${field} has a getter and a setter`);
  }
});

test("the enums export every variant, worst rating first", () => {
  assert.deepEqual(
    [SrsRating.Again, SrsRating.Hard, SrsRating.Good, SrsRating.Easy],
    [0, 1, 2, 3],
  );
  assert.deepEqual([SrsStatus.New, SrsStatus.Learning, SrsStatus.Review], [0, 1, 2]);
});
