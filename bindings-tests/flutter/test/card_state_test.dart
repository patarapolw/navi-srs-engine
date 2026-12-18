// Checks the flutter_rust_bridge bindings from Dart: that CardState, its
// methods and the enums are exported, and behave as the engine's Rust tests
// say.

import 'package:navi_srs_frb_test/src/rust/frb_generated.dart';
import 'package:navi_srs_frb_test/src/rust/third_party/navi_srs.dart';
import 'package:test/test.dart';

const hourMs = 60 * 60 * 1000;
const nowMs = 1000;

void main() {
  // Loads rust/target/release/navi_srs_frb_test.dll (or .so, .dylib).
  setUpAll(() async => RustLib.init());
  tearDownAll(RustLib.dispose);

  test('a new card is New and due now', () async {
    final card = await CardState.newInstance(nowMs: nowMs);

    expect(card.status, SrsStatus.new_);
    expect(card.dueDate, nowMs);
    expect(card.introducedAt, isNull);
  });

  test('Good on a new card gives 1 day', () async {
    final card = await (await CardState.newInstance(
      nowMs: nowMs,
    )).processReview(rating: SrsRating.good, nowMs: nowMs);

    expect(card.interval, 1);
    expect(card.status, SrsStatus.review);
    expect(card.introducedAt, nowMs);
  });

  test('Again on a new card brings it back in 1 hour', () async {
    final card = await (await CardState.newInstance(
      nowMs: nowMs,
    )).processReview(rating: SrsRating.again, nowMs: nowMs);

    expect(card.dueDate, nowMs + hourMs);
    expect(card.status, SrsStatus.learning);
  });

  test('Hard and Easy on a new card throw ReviewError', () async {
    final card = await CardState.newInstance(nowMs: nowMs);

    for (final rating in [SrsRating.hard, SrsRating.easy]) {
      await expectLater(
        card.processReview(rating: rating, nowMs: nowMs),
        throwsA(ReviewError.ratingNotOffered),
      );
    }
  });

  test('a saved card reviews and stays unchanged', () async {
    final card = CardState(
      interval: 6,
      repetitions: 2,
      easeFactor: 2.5,
      status: SrsStatus.review,
      lapses: 0,
      dueDate: 0,
      introducedAt: 1,
    );

    final reviewed = await card.processReview(
      rating: SrsRating.hard,
      nowMs: nowMs,
    );

    // Hard: hidden interval 6 * 1.2 = 7, due in 12 hours, ease -0.15.
    expect(reviewed.interval, 7);
    expect(reviewed.dueDate, nowMs + 12 * hourMs);
    expect(reviewed.easeFactor, closeTo(2.35, 1e-9));
    expect(reviewed.introducedAt, 1);
    // Dart classes from frb are immutable copies: the card keeps its fields.
    expect(card.interval, 6);
  });
}
