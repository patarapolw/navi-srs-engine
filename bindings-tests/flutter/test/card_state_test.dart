// Checks the flutter_rust_bridge bindings from Dart: that CardState, its
// methods and the enums are exported, and behave as the engine's Rust tests
// say.
//
// frb sees CardState, its SM-2 or FSRS state and ReviewError as opaque Rust
// objects: Dart reads and sets CardState's plain fields, but not the SM-2 or
// FSRS values inside `srs_state`, and cannot tell ReviewError's variants apart.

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

  test('a new card is New and not yet due', () async {
    final card = await CardState.default_();

    expect(card.status, SrsStatus.new_);
    expect(card.dueDate, isNull);
    expect(card.isRelearning, isFalse);
    expect(card.introducedAt, isNull);
  });

  test('Good on a new SM-2 card gives 1 day', () async {
    final card = await (await CardState.default_()).processReview(
      rating: SrsRating.good,
      nowMs: nowMs,
    );

    expect(card.dueDate, nowMs + dayMs);
    expect(card.status, SrsStatus.review);
    expect(card.introducedAt, nowMs);
  });

  test('Good on a new FSRS card gives about 2.3 days', () async {
    final fsrs = await (await CardState.default_()).convertSm2ToFsrs();
    final card = await fsrs.processReview(rating: SrsRating.good, nowMs: nowMs);

    // FSRS-6's first Good: stability w[2] = 2.3065 days, and at 0.9 retention
    // the interval equals the stability.
    expect((card.dueDate! - nowMs) / dayMs, closeTo(2.3065, 1e-4));
  });

  test('Again on a new card brings it back in 1 hour', () async {
    final card = await (await CardState.default_()).processReview(
      rating: SrsRating.again,
      nowMs: nowMs,
    );

    expect(card.dueDate, nowMs + hourMs);
    expect(card.status, SrsStatus.learning);
    expect(card.isRelearning, isTrue);
    expect(card.lapses, 0);
  });

  test('Hard and Easy on a new card throw ReviewError', () async {
    final card = await CardState.default_();

    for (final rating in [SrsRating.hard, SrsRating.easy]) {
      await expectLater(
        card.processReview(rating: rating, nowMs: nowMs),
        throwsA(isA<ReviewError>()),
      );
    }
  });

  test('a card set from saved fields reviews and stays unchanged', () async {
    final card = await CardState.default_();
    card.status = SrsStatus.review;
    card.dueDate = 0;
    card.lastReviewed = 0;
    card.introducedAt = 1;

    final reviewed = await card.processReview(
      rating: SrsRating.hard,
      nowMs: nowMs,
    );

    // Hard: due in 12 hours, whatever the interval.
    expect(reviewed.dueDate, nowMs + 12 * hourMs);
    expect(reviewed.introducedAt, 1);
    // processReview returns a new card and leaves this one unchanged.
    expect(card.dueDate, 0);
    expect(card.lastRating, isNull);
  });
}
