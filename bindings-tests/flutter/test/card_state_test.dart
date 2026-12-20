// Checks the flutter_rust_bridge bindings from Dart: that CardState, its
// methods, the SM-2 and FSRS states and the enums are exported, and behave as
// the engine's Rust tests say.
//
// frb keeps CardState opaque, as its `srs_state` enum carries data: Dart reads
// and sets the plain fields directly, and the SM-2 or FSRS state through
// sm2State, fsrsState, withSm2State and withFsrsState.

import 'package:navi_srs_frb_test/src/rust/frb_generated.dart';
import 'package:navi_srs_frb_test/src/rust/third_party/navi_srs.dart';
import 'package:test/test.dart';

const hourMs = 60 * 60 * 1000;
const dayMs = 24 * hourMs;
const nowMs = 1000;

void main() {
  // Loads rust/target/release/navi_srs_frb_test.dll (or .so, .dylib).
  setUpAll(() async => RustLib.init());
  tearDownAll(RustLib.dispose);

  test('a new card is New, not yet due and on SM-2', () async {
    final card = await CardState.newInstance();

    expect(card.status, SrsStatus.new_);
    expect(card.dueDate, isNull);
    expect(card.isRelearning, isFalse);
    expect(card.introducedAt, isNull);
    expect(
      await card.sm2State(),
      const SM2State(interval: 0, repetitions: 0, easeFactor: 2.5),
    );
    expect(await card.fsrsState(), isNull);
  });

  test('Good on a new SM-2 card gives 1 day', () async {
    final card = await (await CardState.newInstance()).processReview(
      rating: SrsRating.good,
      nowMs: nowMs,
    );

    expect(card.dueDate, nowMs + dayMs);
    expect(card.status, SrsStatus.review);
    expect(card.introducedAt, nowMs);
    expect(
      await card.sm2State(),
      const SM2State(interval: 1, repetitions: 1, easeFactor: 2.5),
    );
  });

  test('Good on a new FSRS card gives about 2.3 days', () async {
    final card = await CardState.newInstance();
    final fsrs = await card.convertSm2ToFsrs();
    final reviewed = await fsrs.processReview(
      rating: SrsRating.good,
      nowMs: nowMs,
    );

    // FSRS-6's first Good: stability w[2] = 2.3065 days, and at 0.9 retention
    // the interval equals the stability.
    expect((reviewed.dueDate! - nowMs) / dayMs, closeTo(2.3065, 1e-4));
    expect((await reviewed.fsrsState())!.stability, closeTo(2.3065, 1e-4));
    // convertSm2ToFsrs leaves the SM-2 card as it was.
    expect(await card.fsrsState(), isNull);
  });

  test('Again on a new card brings it back in 1 hour', () async {
    final card = await (await CardState.newInstance()).processReview(
      rating: SrsRating.again,
      nowMs: nowMs,
    );

    expect(card.dueDate, nowMs + hourMs);
    expect(card.status, SrsStatus.learning);
    expect(card.isRelearning, isTrue);
    expect(card.lapses, 0);
  });

  test('Hard and Easy on a new card throw ratingNotOffered', () async {
    final card = await CardState.newInstance();

    for (final rating in [SrsRating.hard, SrsRating.easy]) {
      await expectLater(
        card.processReview(rating: rating, nowMs: nowMs),
        throwsA(ReviewError.ratingNotOffered),
      );
    }
  });

  test('a saved SM-2 card reviews and stays unchanged', () async {
    final card = await (await CardState.newInstance()).withSm2State(
      state: const SM2State(interval: 6, repetitions: 2, easeFactor: 2.5),
    );
    card.status = SrsStatus.review;
    card.dueDate = 0;
    card.introducedAt = 1;

    final reviewed = await card.processReview(
      rating: SrsRating.hard,
      nowMs: nowMs,
    );

    // Hard: hidden interval 6 * 1.2 = 7, due in 12 hours, ease -0.15.
    final sm2 = (await reviewed.sm2State())!;
    expect(sm2.interval, 7);
    expect(sm2.easeFactor, closeTo(2.35, 1e-6));
    expect(reviewed.dueDate, nowMs + 12 * hourMs);
    expect(reviewed.introducedAt, 1);
    // processReview returns a new card and leaves this one unchanged.
    expect((await card.sm2State())!.interval, 6);
    expect(card.lastRating, isNull);
  });

  test('an FSRS card with an invalid state throws fsrsInvalidInput', () async {
    final card = await (await CardState.newInstance()).withFsrsState(
      state: const MemoryState(stability: double.nan, difficulty: 5),
    );
    card.status = SrsStatus.review;
    card.lastReviewed = 0;

    await expectLater(
      card.processReview(rating: SrsRating.good, nowMs: nowMs),
      throwsA(ReviewError.fsrsInvalidInput),
    );
  });
}
