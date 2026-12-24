//! Behaviour tests for the blue Murders at Karlov Manor Commander (MKC)
//! cards: each test plays the card and checks the result against its oracle
//! text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A `{0}` instant of ours with this effect, named by its id.
fn free_instant(id: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(targets, effect)
}

fn surveil_spell() -> CardDefinition {
    free_instant("test-surveil", vec![], Effect::Surveil(Amount::Fixed(1)))
}

fn draw_spell(id: &str, n: i32) -> CardDefinition {
    free_instant(id, vec![], Effect::draw(n))
}

/// Casts one of the `free_instant`s and resolves it.
fn cast_free(s: &GameState, player: PlayerId, id: &str, targets: Vec<Target>) -> GameState {
    play(s, player, &OracleId::new(id), targets)
}

fn surveils(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    )
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.card.name == name && o.controller == player)
        .count()
}

/// Case of the Shifting Visage: "At the beginning of your upkeep, surveil 1."
#[test]
fn case_of_the_shifting_visage_surveils_each_upkeep() {
    let s = at_upkeep_of(
        Scenario::new().battlefield(P0, &[CASE_OF_THE_SHIFTING_VISAGE]),
        P0,
    );
    let s = resolve_top(&s);
    assert!(surveils(&s), "{:?}", s.pending);
    let top = s.player(P0).library.len();
    let s = keep_all(&s);
    assert_eq!(s.player(P0).library.len(), top);
}

/// Case of the Shifting Visage: "To solve — There are fifteen or more cards
/// in your graveyard."
#[test]
fn case_of_the_shifting_visage_is_solved_with_fifteen_cards_in_your_graveyard() {
    for (mine, theirs, solved) in [(15, 0, true), (14, 15, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_SHIFTING_VISAGE])
            .graveyard(P0, &vec![ISLAND; mine])
            .graveyard(P1, &vec![ISLAND; theirs])
            .build();
        let case = bf(&s, P0, &CASE_OF_THE_SHIFTING_VISAGE);
        let s = through_end_step(&s);
        assert_eq!(is_solved(&s, case), solved, "{mine} cards");
    }
}

/// Case of the Shifting Visage: "Solved — Whenever you cast a nonlegendary
/// creature spell, copy that spell. (The copy becomes a token.)" The copy
/// isn't cast, resolves first, and isn't created as a token would be.
#[test]
fn case_of_the_shifting_visage_copies_nonlegendary_creature_spells_once_solved() {
    let start = |solved: bool| {
        let mut s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[CASE_OF_THE_SHIFTING_VISAGE])
            .hand(P0, &[GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA])
            .card_in_hand(P0, draw_spell("test-draw", 0));
        if solved {
            s = s.solved(P0, &CASE_OF_THE_SHIFTING_VISAGE);
        }
        s.build()
    };
    let s = cast(
        &start(true),
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = resolve_top(&s);
    assert_eq!(
        s.stack.len(),
        2,
        "the spell and its copy, which triggers nothing"
    );
    let s = resolve_top(&s);
    let first = s.permanents_controlled_by(P0);
    let copy = *first.last().unwrap();
    assert!(
        s.object(copy).unwrap().card.is_token,
        "the copy resolves first"
    );
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Grizzly Bears"), 2);

    // Neither a legendary creature spell nor a noncreature one.
    for card in [ISAMARU_HOUND_OF_KONDA, OracleId::new("test-draw")] {
        let s = cast(&start(true), P0, &card, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1, "{card}");
    }
    let s = cast(
        &start(false),
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "unsolved");
}

/// Copy Catchers: "Whenever you surveil, you may pay {1}{U}. If you do,
/// create a token that's a copy of this creature." The token makes tokens
/// too.
#[test]
fn copy_catchers_pays_for_a_copy_of_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[COPY_CATCHERS])
        .card_in_hand(P0, surveil_spell())
        .card_in_hand(P0, surveil_spell())
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 5)
        .build();
    let after = keep_all(&cast_free(&s, P0, "test-surveil", vec![]));
    let asked = resolve_top(&after);
    let declined = pay(&asked, P0, None);
    assert_eq!(count_named(&declined, P0, "Copy Catchers"), 1);
    assert_eq!(declined.player(P0).mana_pool.total(), 6);

    let paid = pay(&asked, P0, Some(Payment::from_pool()));
    assert_eq!(count_named(&paid, P0, "Copy Catchers"), 2);
    assert_eq!(paid.player(P0).mana_pool.total(), 4);
    let token = *paid.permanents_controlled_by(P0).last().unwrap();
    assert!(paid.object(token).unwrap().card.is_token);
    assert!(paid.has_keyword(token, Keyword::Flying));

    // Both of them trigger the next time.
    let s = keep_all(&cast_free(&paid, P0, "test-surveil", vec![]));
    assert_eq!(s.stack.len(), 2);
}

/// Copy Catchers: it triggers with no cards in the library (701.25d), and an
/// opponent's surveil doesn't trigger it.
#[test]
fn copy_catchers_triggers_only_for_your_surveils_even_with_no_library() {
    let s = Scenario::new()
        .battlefield(P0, &[COPY_CATCHERS])
        .card_in_hand(P0, surveil_spell())
        .card_in_hand(P1, surveil_spell())
        .unknown_library(P1, 5)
        .build();
    let mine = cast_free(&s, P0, "test-surveil", vec![]);
    assert_eq!(mine.stack.len(), 1);
    let theirs = keep_all(&cast_free(
        &act(&s, GameAction::pass(P0)),
        P1,
        "test-surveil",
        vec![],
    ));
    assert!(theirs.stack.is_empty());
}

/// Copy Catchers: if it leaves before the trigger resolves, the token is a
/// copy of it as it last was.
#[test]
fn copy_catchers_copies_itself_after_it_has_left() {
    let s = Scenario::new()
        .battlefield(P0, &[COPY_CATCHERS])
        .card_in_hand(P0, surveil_spell())
        .card_in_hand(
            P0,
            free_instant(
                "test-destroy",
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .build();
    let catchers = bf(&s, P0, &COPY_CATCHERS);
    let s = keep_all(&cast_free(&s, P0, "test-surveil", vec![]));
    let s = cast_free(&s, P0, "test-destroy", vec![Target::Object(catchers)]);
    assert_eq!(count_named(&s, P0, "Copy Catchers"), 0);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Copy Catchers"), 1);
}

/// Detective of the Month: "As long as you have the city's blessing,
/// Detectives you control can't be blocked." The blessing lasts.
#[test]
fn detective_of_the_month_makes_detectives_unblockable_with_the_citys_blessing() {
    let run = |lands: usize| {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[DETECTIVE_OF_THE_MONTH, FINAL_WORD_PHANTOM, GRIZZLY_BEARS],
            )
            .battlefield(P0, &vec![ISLAND; lands])
            .battlefield(P1, &[FINAL_WORD_PHANTOM])
            .card_in_hand(
                P0,
                free_instant(
                    "test-destroy-lands",
                    vec![],
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )),
                ),
            )
            .build();
        // Rule 702.131b: got as soon as the game checks.
        cast_free(&s, P0, "test-destroy-lands", vec![])
    };
    let unblockable =
        |s: &GameState, p: PlayerId, card: &OracleId| s.cant_be_blocked(bf(s, p, card));
    let s = run(7);
    assert!(unblockable(&s, P0, &DETECTIVE_OF_THE_MONTH));
    assert!(unblockable(&s, P0, &FINAL_WORD_PHANTOM));
    assert!(!unblockable(&s, P0, &GRIZZLY_BEARS), "not a Detective");
    assert!(!unblockable(&s, P1, &FINAL_WORD_PHANTOM), "not yours");
    let s = run(6);
    assert!(
        !unblockable(&s, P0, &DETECTIVE_OF_THE_MONTH),
        "nine permanents"
    );
}

/// Detective of the Month: "Whenever you draw your second card each turn,
/// create a 2/2 white and blue Detective creature token."
#[test]
fn detective_of_the_month_makes_a_detective_for_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[DETECTIVE_OF_THE_MONTH])
        .card_in_hand(P0, draw_spell("test-draw-one", 1))
        .card_in_hand(P0, draw_spell("test-draw-two", 2))
        .unknown_library(P0, 5)
        .build();
    let s = cast_free(&s, P0, "test-draw-one", vec![]);
    assert!(s.stack.is_empty(), "the first card");
    let s = cast_free(&s, P0, "test-draw-two", vec![]);
    assert_eq!(s.stack.len(), 1, "the second, not the third");
    let s = resolve_top(&s);
    let token = *s.permanents_controlled_by(P0).last().unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert_eq!(pt(&s, token), (2, 2));
    assert!(s.characteristics(token).unwrap().has_subtype("Detective"));
}

/// Final-Word Phantom: "During each opponent's end step, you may cast spells
/// as though they had flash."
#[test]
fn final_word_phantom_gives_flash_only_in_an_opponents_end_step() {
    let at = |active: PlayerId, step: Step| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[FINAL_WORD_PHANTOM])
            .hand(P0, &[GRIZZLY_BEARS, DIVINATION])
            .unknown_library(P0, 5)
            .active_player(active)
            .step(step)
            .build();
        if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        }
    };
    let allowed = |s: &GameState, card: &OracleId| {
        try_cast(s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    let end = at(P1, Step::End);
    assert!(allowed(&end, &GRIZZLY_BEARS));
    assert!(allowed(&end, &DIVINATION));
    assert!(!allowed(&at(P1, Step::Upkeep), &GRIZZLY_BEARS));
    assert!(!allowed(&at(P1, Step::PostcombatMain), &DIVINATION));
    assert!(
        !allowed(&at(P0, Step::End), &GRIZZLY_BEARS),
        "your own end step"
    );
}

/// Follow the Bodies: "Gravestorm" counts every permanent put into a
/// graveyard from the battlefield this turn, tokens and other players'
/// included; "Investigate."
#[test]
fn follow_the_bodies_investigates_for_each_permanent_that_died() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOLLOW_THE_BODIES, RAISE_THE_ALARM])
        .card_in_hand(
            P0,
            free_instant(
                "test-wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let none = play_out(&cast(
        &s,
        P0,
        &FOLLOW_THE_BODIES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&none, P0, "Clue Token"), 1, "nothing died");

    // Two tokens, a creature of ours and one of theirs.
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = cast_free(&s, P0, "test-wrath", vec![]);
    let s = cast(&s, P0, &FOLLOW_THE_BODIES, vec![], Payment::from_pool());
    let copied = resolve_top(&s);
    assert_eq!(copied.stack.len(), 5, "four copies and the spell");
    assert_eq!(count_named(&play_out(&copied), P0, "Clue Token"), 5);
}

/// Resolves the whole stack.
fn play_out(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Tangletrove Kelp: "At the beginning of each combat, other Clues you
/// control become 6/6 Plant creatures in addition to their other types until
/// end of turn." and "{2}, Sacrifice this creature: Draw a card."
#[test]
fn tangletrove_kelp_animates_your_other_clues() {
    for active in [P0, P1] {
        let s = Scenario::new()
            .battlefield(P0, &[TANGLETROVE_KELP, FOREST])
            .card_in_hand(
                P0,
                free_instant("test-investigate", vec![], Effect::investigate()),
            )
            .card_in_hand(
                P1,
                free_instant("test-investigate", vec![], Effect::investigate()),
            )
            .active_player(active)
            .build();
        let other = if active == P0 { P1 } else { P0 };
        let s = cast_free(&s, active, "test-investigate", vec![]);
        let s = act(&s, GameAction::pass(active));
        let s = cast_free(&s, other, "test-investigate", vec![]);
        let clue = |s: &GameState, p: PlayerId| {
            s.permanents()
                .find(|o| o.card.name == "Clue Token" && o.controller == p)
                .unwrap()
                .id
        };
        let (mine, theirs) = (clue(&s, P0), clue(&s, P1));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        let types = s.characteristics(mine).unwrap();
        assert_eq!(pt(&s, mine), (6, 6));
        assert!(types.has_type(CardType::Creature) && types.has_type(CardType::Artifact));
        assert!(types.has_subtype("Clue") && types.has_subtype("Plant"));
        assert_eq!(s.abilities_of(mine).len(), 1, "it keeps its own ability");
        assert!(
            !s.characteristics(theirs)
                .unwrap()
                .has_type(CardType::Creature)
        );
        let forest = bf(&s, P0, &FOREST);
        assert!(
            !s.characteristics(forest)
                .unwrap()
                .has_type(CardType::Creature)
        );
        let s = advance_until(&s, |s| s.turn.active_player == other);
        assert!(
            !s.characteristics(mine)
                .unwrap()
                .has_type(CardType::Creature)
        );
    }
}

#[test]
fn tangletrove_kelp_is_sacrificed_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLETROVE_KELP])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 2)
        .build();
    let s = use_ability(&s, P0, &TANGLETROVE_KELP, "Draw a card", vec![]).unwrap();
    assert!(s.find_in_graveyard(P0, &TANGLETROVE_KELP).is_some());
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
}

/// Watcher of Hours: "Suspend 6—{1}{U}" and "Whenever you remove a time
/// counter from this card while it's exiled, surveil 1.": in your upkeep.
#[test]
fn watcher_of_hours_surveils_as_its_suspend_counts_down() {
    let s = Scenario::new()
        .hand(P0, &[WATCHER_OF_HOURS])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let card = s.find_in_hand(P0, &WATCHER_OF_HOURS).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let time = |s: &GameState| {
        s.object(exiled(s, &WATCHER_OF_HOURS))
            .unwrap()
            .counter(&CounterKind::time())
    };
    assert_eq!(time(&s), 6);
    let s = to_upkeep_trigger(&s);
    let s = resolve_top(&s);
    assert_eq!(time(&s), 5);
    let s = resolve_top(&s);
    assert!(surveils(&s), "{:?}", s.pending);
}

/// Watcher of Hours: only when "you" remove them, once for each counter.
#[test]
fn watcher_of_hours_triggers_only_for_counters_you_remove() {
    let remove = || {
        free_instant(
            "test-remove",
            vec![],
            Effect::RemoveCounters {
                from: Objects::Matching(ObjectFilter::card_in_exile()),
                counter: CounterKind::time(),
                count: Amount::Fixed(2),
            },
        )
    };
    let s = Scenario::new()
        .exile(P0, &[WATCHER_OF_HOURS])
        .counters(P0, &WATCHER_OF_HOURS, CounterKind::time(), 5)
        .card_in_hand(P0, remove())
        .card_in_hand(P1, remove())
        .unknown_library(P0, 5)
        .build();
    let mine = cast_free(&s, P0, "test-remove", vec![]);
    assert_eq!(mine.stack.len(), 2);
    let theirs = cast_free(&act(&s, GameAction::pass(P0)), P1, "test-remove", vec![]);
    assert!(theirs.stack.is_empty());
    assert_eq!(
        theirs
            .object(exiled(&theirs, &WATCHER_OF_HOURS))
            .unwrap()
            .counter(&CounterKind::time()),
        3
    );
}
