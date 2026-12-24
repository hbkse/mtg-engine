//! Behaviour tests for the blue Tarkir: Dragonstorm Commander (TDC) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn charge() -> CounterKind {
    CounterKind::Named("charge".into())
}

// ----- Adaptive Training Post -------------------------------------------------

/// Adaptive Training Post: a charge counter for each instant or sorcery
/// spell, never more than three this way, and none for a creature spell.
#[test]
fn adaptive_training_post_charges_up_to_three() {
    for (before, after) in [(0, 1), (2, 3), (3, 3)] {
        let mut setup = plenty(Scenario::new(), P0)
            .battlefield(P0, &[ADAPTIVE_TRAINING_POST])
            .hand(P0, &[SHOCK, GRIZZLY_BEARS]);
        if before > 0 {
            setup = setup.counters(P0, &ADAPTIVE_TRAINING_POST, charge(), before);
        }
        let s = setup.build();
        let post = bf(&s, P0, &ADAPTIVE_TRAINING_POST);
        let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        assert_eq!(creature.stack.len(), 1);
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        // Rule 603.4: with three it doesn't even trigger.
        assert_eq!(s.stack.len(), if before == 3 { 1 } else { 2 });
        let s = resolve_stack(&s);
        assert_eq!(s.object(post).unwrap().counter(&charge()), after);
    }
}

/// Three counters: the next instant or sorcery spell this turn is copied,
/// the copy with a new target if you like.
#[test]
fn adaptive_training_post_copies_the_next_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ADAPTIVE_TRAINING_POST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &ADAPTIVE_TRAINING_POST, charge(), 3)
        .hand(P0, &[SHOCK, SHOCK])
        .build();
    let post = bf(&s, P0, &ADAPTIVE_TRAINING_POST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&use_ability(&s, P0, &ADAPTIVE_TRAINING_POST, "copy it", vec![]).unwrap());
    assert_eq!(s.object(post).unwrap().counter(&charge()), 0);
    assert!(use_ability(&s, P0, &ADAPTIVE_TRAINING_POST, "copy it", vec![]).is_err());
    let mut s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3, "the copying trigger and the counter one");
    while s.pending.is_none() {
        s = resolve_top(&s);
    }
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_stack(&s);
    assert!(s.object(bears).is_none());
    assert_eq!(s.player(P1).life, 18);
    // Only the next one.
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
}

// ----- Deceptive Frostkite ----------------------------------------------------

/// Deceptive Frostkite: a copy of your creature with power 4 or greater,
/// a flying Dragon too; or a 1/1.
#[test]
fn deceptive_frostkite_copies_your_big_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CRAW_WURM, HILL_GIANT])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .hand(P0, &[DECEPTIVE_FROSTKITE])
        .build();
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = play(&s, P0, &DECEPTIVE_FROSTKITE, vec![]);
    for refused in [bf(&s, P0, &HILL_GIANT), bf(&s, P1, &SHIVAN_DRAGON)] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![refused]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let copied = choose(&s, P0, vec![wurm]);
    let copy = copied
        .find_all_on_battlefield(P0, &CRAW_WURM)
        .into_iter()
        .find(|c| *c != wurm)
        .unwrap();
    assert_eq!(pt(&copied, copy), (6, 4));
    let c = copied.characteristics(copy).unwrap();
    assert!(c.has_subtype("Wurm") && c.has_subtype("Dragon"));
    assert!(copied.has_keyword(copy, Keyword::Flying));
    assert!(!copied.has_keyword(wurm, Keyword::Flying));
    let plain = choose(&s, P0, vec![]);
    let kite = bf(&plain, P0, &DECEPTIVE_FROSTKITE);
    assert_eq!(pt(&plain, kite), (1, 1));
    assert!(plain.has_keyword(kite, Keyword::Flying));
}

// ----- Diviner of Mist --------------------------------------------------------

/// Diviner of Mist: mills four, then one instant or sorcery spell with mana
/// value 4 or less from the graveyard, milled or not, for free; it's exiled.
#[test]
fn diviner_of_mist_casts_a_cheap_spell_from_the_graveyard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DIVINER_OF_MIST])
        .graveyard(P0, &[SHOCK])
        .library(
            P0,
            &[LIGHTNING_BOLT, TIDINGS, GRIZZLY_BEARS, FOREST, ISLAND],
        )
        .build();
    let diviner = bf(&s, P0, &DIVINER_OF_MIST);
    let s = resolve_top(&attack(&s, P0, &[diviner], P1));
    assert_eq!(s.player(P0).library.len(), 1);
    let card = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let face = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, card(&TIDINGS), vec![], free()).is_err(),
        "mana value 5"
    );
    assert!(cast_from(&s, P0, card(&GRIZZLY_BEARS), vec![], free()).is_err());
    for (spell, life) in [(LIGHTNING_BOLT, 17), (SHOCK, 18)] {
        let s = cast_from(&s, P0, card(&spell), face.clone(), free()).unwrap();
        assert!(s.pending.is_none(), "one spell");
        let s = resolve_top(&s);
        assert_eq!(s.player(P1).life, life);
        exiled(&s, &spell);
    }
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
}

// ----- Hammerhead Tyrant ------------------------------------------------------

/// Hammerhead Tyrant: a nonland permanent an opponent controls with mana
/// value up to the spell's (the X chosen counts).
#[test]
fn hammerhead_tyrant_bounces_up_to_the_spells_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HAMMERHEAD_TYRANT, MEMNITE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .hand(P0, &[GRIZZLY_BEARS, BLAZE])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let ok = |s: &GameState, target| {
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(target)],
            },
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    let two = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(ok(&two, bears));
    assert!(!ok(&two, giant), "mana value 4");
    assert!(!ok(&two, bf(&s, P1, &FOREST)));
    assert!(!ok(&two, bf(&s, P0, &MEMNITE)));
    let returned = resolve_top(&choose_targets(&two, P0, vec![obj(bears)]));
    assert!(returned.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let none = resolve_top(&choose_targets(&two, P0, vec![]));
    assert!(none.object(bears).is_some());
    for (x, reaches) in [(2, false), (3, true)] {
        let blaze = cast_x(
            &s,
            P0,
            &BLAZE,
            vec![Target::Player(P1)],
            x,
            Payment::from_pool(),
        );
        assert_eq!(ok(&blaze, giant), reaches, "Blaze with X = {x}");
    }
}

// ----- Transcendent Dragon ----------------------------------------------------

/// P1's Hill Giant met by Transcendent Dragon: its trigger about to resolve.
fn transcendent_dragon_answers(spell: &OracleId) -> GameState {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .hand(P1, std::slice::from_ref(spell))
        .hand(P0, &[TRANSCENDENT_DRAGON])
        .build();
    let s = cast(&s, P1, spell, vec![], Payment::from_pool());
    let countered = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRANSCENDENT_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(countered)])
    } else {
        s
    }
}

/// Transcendent Dragon: the countered spell is exiled, and you may cast it
/// for free, then and there.
#[test]
fn transcendent_dragon_takes_the_countered_spell() {
    let s = resolve_top(&transcendent_dragon_answers(&HILL_GIANT));
    let giant = exiled(&s, &HILL_GIANT);
    let taken = resolve_top(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    assert!(taken.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let declined = option(&s, P0, 0);
    exiled(&declined, &HILL_GIANT);
    assert!(declined.pending.is_none());
    let giant = exiled(&declined, &HILL_GIANT);
    assert!(
        cast_from(&declined, P0, giant, vec![], free()).is_err(),
        "not later"
    );
}

/// A spell that can't be countered isn't exiled, so there's nothing to cast.
#[test]
fn transcendent_dragon_cant_take_an_uncounterable_spell() {
    let s = resolve_top(&transcendent_dragon_answers(&CARNAGE_TYRANT));
    assert!(s.pending.is_none());
    assert!(s.exile.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &CARNAGE_TYRANT).is_some());
}

/// Put onto the battlefield without being cast, it counters nothing.
#[test]
fn transcendent_dragon_must_be_cast() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHOCK, RESURRECTION])
        .graveyard(P0, &[TRANSCENDENT_DRAGON])
        .build();
    let dragon = s.find_in_graveyard(P0, &TRANSCENDENT_DRAGON).unwrap();
    let s = play(&s, P0, &RESURRECTION, vec![obj(dragon)]);
    assert!(s.find_on_battlefield(P0, &TRANSCENDENT_DRAGON).is_some());
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Voracious Bibliophile --------------------------------------------------

fn bibliophile() -> GameState {
    plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[VORACIOUS_BIBLIOPHILE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(
            P0,
            &[
                SHOCK,
                RUN_AWAY_TOGETHER,
                SEEDS_OF_STRENGTH,
                HILL_GIANT,
                PACIFISM,
            ],
        )
        .hand(P1, &[COUNTERSPELL, SHOCK])
        .unknown_library(P0, 9)
        .build()
}

/// Voracious Bibliophile: a card for each target, players included, an Aura
/// spell's target too; nothing for a spell without targets.
#[test]
fn voracious_bibliophile_draws_a_card_for_each_target() {
    let s = bibliophile();
    let me = obj(bf(&s, P0, &VORACIOUS_BIBLIOPHILE));
    let bears = obj(bf(&s, P1, &GRIZZLY_BEARS));
    let drawn = |card: &OracleId, targets: Vec<Target>| {
        let cast = cast(&s, P0, card, targets, Payment::from_pool());
        if cast.stack.len() == 1 {
            return 0;
        }
        9 - resolve_top(&cast).player(P0).library.len()
    };
    assert_eq!(drawn(&SHOCK, vec![Target::Player(P1)]), 1);
    assert_eq!(drawn(&SHOCK, vec![Target::Player(P0)]), 1);
    assert_eq!(drawn(&SHOCK, vec![bears]), 1);
    assert_eq!(drawn(&RUN_AWAY_TOGETHER, vec![me, bears]), 2);
    assert_eq!(drawn(&PACIFISM, vec![bears]), 1);
    assert_eq!(drawn(&HILL_GIANT, vec![]), 0);
    // The same creature chosen for three instances of "target" is one target.
    assert_eq!(drawn(&SEEDS_OF_STRENGTH, vec![bears; 3]), 1);
    assert_eq!(drawn(&SEEDS_OF_STRENGTH, vec![bears, me, bears]), 2);
}

/// The spell countered, or a target gone, before the trigger resolves: as
/// many cards all the same.
#[test]
fn voracious_bibliophile_counts_the_targets_the_spell_was_cast_with() {
    let s = bibliophile();
    let me = obj(bf(&s, P0, &VORACIOUS_BIBLIOPHILE));
    let bears = obj(bf(&s, P1, &GRIZZLY_BEARS));
    let s = cast(
        &s,
        P0,
        &RUN_AWAY_TOGETHER,
        vec![me, bears],
        Payment::from_pool(),
    );
    let spell = obj(spell_at(&s, 0));
    let s = act(&s, GameAction::pass(P0));
    for (answer, target) in [(COUNTERSPELL, spell), (SHOCK, bears)] {
        let s = play(&s, P1, &answer, vec![target]);
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).library.len(), 7);
    }
}

// ----- Will of the Temur ------------------------------------------------------

/// Will of the Temur: a 4/4 flying Dragon creature copy of any permanent, or
/// cards for the greatest mana value among your permanents.
#[test]
fn will_of_the_temur_copies_or_draws() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT, MEMNITE])
        .battlefield(P1, &[SOL_RING, CRAW_WURM])
        .hand(P0, &[WILL_OF_THE_TEMUR])
        .unknown_library(P1, 9)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let copied = resolve_top(&cast_mode(
        &s,
        P0,
        &WILL_OF_THE_TEMUR,
        vec![obj(ring)],
        Payment::from_pool(),
        Some(0),
    ));
    let copy = bf(&copied, P0, &SOL_RING);
    assert_eq!(pt(&copied, copy), (4, 4));
    let c = copied.characteristics(copy).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_subtype("Dragon"));
    assert!(copied.has_keyword(copy, Keyword::Flying));
    let drew = resolve_top(&cast_mode(
        &s,
        P0,
        &WILL_OF_THE_TEMUR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(drew.player(P1).hand.len(), 4, "your Hill Giant's");
    let card = s.find_in_hand(P0, &WILL_OF_THE_TEMUR).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1])
                .targets(vec![obj(ring), Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "no commander"
    );
}
