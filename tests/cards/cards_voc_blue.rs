//! Crimson Vow Commander (VOC): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until a decision is pending or it's empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// `player`'s tokens of that name.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// `card` (a soulbond creature) from the position `base`: Grizzly Bears is
/// cast and paired with it (702.95a). The state, the soulbond creature and
/// the Bears.
fn paired(base: Scenario, card: OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = base
        .battlefield(P0, std::slice::from_ref(&card))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = option(&resolve_top(&s), P0, 1);
    let (me, bears) = (bf(&s, P0, &card), bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.object(me).unwrap().paired.map(|p| p.with), Some(bears));
    (s, me, bears)
}

// ----- Breath of the Sleepless -------------------------------------------

/// Breath of the Sleepless: a Spirit may be cast on the opponent's turn, not
/// another creature; it taps up to one target creature.
#[test]
fn breath_of_the_sleepless_flashes_spirits_and_taps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BREATH_OF_THE_SLEEPLESS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TIMIN_YOUTHFUL_GEIST, CORAL_MERFOLK])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &CORAL_MERFOLK, vec![], Payment::from_pool()).is_err());
    let s = cast(&s, P0, &TIMIN_YOUTHFUL_GEIST, vec![], Payment::from_pool());
    let giant = bf(&s, P1, &HILL_GIANT);
    let tapped = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(tapped.object(giant).unwrap().tapped);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(!none.object(giant).unwrap().tapped);
}

/// Breath of the Sleepless: nothing on your own turn.
#[test]
fn breath_of_the_sleepless_not_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BREATH_OF_THE_SLEEPLESS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CORAL_MERFOLK])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &CORAL_MERFOLK, vec![], Payment::from_pool());
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

// ----- Donal, Herald of Wings --------------------------------------------

/// Donal: a nonlegendary creature spell with flying may be copied as a 1/1
/// Spirit, once a turn; declining doesn't use up the turn's once.
#[test]
fn donal_copies_a_flier_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DONAL_HERALD_OF_WINGS])
        .hand(P0, &[WIND_DRAKE, WIND_DRAKE, WIND_DRAKE])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = resolve_top(&cast(&s, P0, &WIND_DRAKE, vec![], Payment::from_pool()));
    let s = settle(&option(&s, P0, 0));
    assert!(tokens(&s, P0, "Wind Drake").is_empty());
    let s = resolve_top(&cast(&s, P0, &WIND_DRAKE, vec![], Payment::from_pool()));
    let s = settle(&option(&s, P0, 1));
    let copy = tokens(&s, P0, "Wind Drake");
    assert_eq!(copy.len(), 1);
    assert_eq!(pt(&s, copy[0]), (1, 1));
    let c = s.characteristics(copy[0]).unwrap();
    assert!(c.has_subtype("Spirit") && c.has_subtype("Drake"));
    assert!(s.has_keyword(copy[0], Keyword::Flying));
    let s = cast(&s, P0, &WIND_DRAKE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "once each turn");
}

/// Donal: not for a legendary flier or a creature without flying.
#[test]
fn donal_ignores_legends_and_the_flightless() {
    for (card, n) in [(TIMIN_YOUTHFUL_GEIST, 5), (CORAL_MERFOLK, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &[DONAL_HERALD_OF_WINGS])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Blue, n)
            .build();
        let s = cast(&s, P0, &card, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1);
    }
}

// ----- Ethereal Investigator ---------------------------------------------

/// Ethereal Investigator: investigates once for the one opponent; the
/// second card drawn in a turn makes a Spirit, the first and third don't.
#[test]
fn ethereal_investigator_investigates_and_makes_spirits() {
    let s = pool_for(Scenario::new(), P0, "{3}{U}")
        .hand(P0, &[ETHEREAL_INVESTIGATOR])
        .build();
    let s = settle(&play(&s, P0, &ETHEREAL_INVESTIGATOR, vec![]));
    assert_eq!(tokens(&s, P0, "Clue Token").len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[ETHEREAL_INVESTIGATOR])
        .hand(P0, &[THINK_TWICE, DIVINATION])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 5)
        .build();
    let s = settle(&play(&s, P0, &THINK_TWICE, vec![]));
    assert!(tokens(&s, P0, "Spirit Token").is_empty());
    let s = settle(&play(&s, P0, &DIVINATION, vec![]));
    let spirits = tokens(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert!(s.has_keyword(spirits[0], Keyword::Flying));
}

// ----- Haunting Imitation ------------------------------------------------

/// Haunting Imitation: a 1/1 flying Spirit copy for each creature card on
/// top of a library, all under your control; the cards stay there.
#[test]
fn haunting_imitation_copies_the_revealed_creatures() {
    let position = |mine: OracleId, theirs: OracleId| {
        pool_for(Scenario::new(), P0, "{2}{U}")
            .hand(P0, &[HAUNTING_IMITATION])
            .library(P0, &[mine, FOREST])
            .library(P1, &[theirs, FOREST])
            .build()
    };
    let s = play(
        &position(HILL_GIANT, GRIZZLY_BEARS),
        P0,
        &HAUNTING_IMITATION,
        vec![],
    );
    for name in ["Hill Giant", "Grizzly Bears"] {
        let copy = tokens(&s, P0, name);
        assert_eq!(copy.len(), 1, "{name}");
        assert_eq!(pt(&s, copy[0]), (1, 1));
        assert!(s.has_keyword(copy[0], Keyword::Flying));
        assert!(s.characteristics(copy[0]).unwrap().has_subtype("Spirit"));
    }
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P1).library.len(), 2);
    assert!(s.find_in_graveyard(P0, &HAUNTING_IMITATION).is_some());

    let s = play(
        &position(FOREST, GRIZZLY_BEARS),
        P0,
        &HAUNTING_IMITATION,
        vec![],
    );
    assert_eq!(tokens(&s, P0, "Grizzly Bears").len(), 1);
    assert!(s.find_in_graveyard(P0, &HAUNTING_IMITATION).is_some());

    let s = play(
        &position(FOREST, LIGHTNING_BOLT),
        P0,
        &HAUNTING_IMITATION,
        vec![],
    );
    assert!(s.find_in_hand(P0, &HAUNTING_IMITATION).is_some());
    assert!(s.find_in_graveyard(P0, &HAUNTING_IMITATION).is_none());
}

// ----- Imperious Mindbreaker ---------------------------------------------

/// Imperious Mindbreaker: paired, each creature that attacks mills the
/// opponent for its own toughness.
#[test]
fn imperious_mindbreaker_pair_mills_by_toughness() {
    let base = Scenario::new().unknown_library(P1, 10);
    let (s, me, bears) = paired(base, IMPERIOUS_MINDBREAKER);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = settle(&attack(&s, P0, &[me], P1));
    assert_eq!(s.player(P1).library.len(), 6);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.abilities_of(bears).len(), 1);
}

// ----- Occult Epiphany ---------------------------------------------------

/// Occult Epiphany: one Spirit for each card type among the discarded cards
/// (an artifact creature is two types, two lands one).
#[test]
fn occult_epiphany_counts_card_types() {
    let s = Scenario::new()
        .hand(P0, &[OCCULT_EPIPHANY, ORNITHOPTER, FOREST, SWAMP])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let cast = cast_x(&s, P0, &OCCULT_EPIPHANY, vec![], 3, Payment::from_pool());
    let s = resolve_top(&cast);
    assert_eq!(s.player(P0).hand.len(), 6);
    let ids = |cards: &[OracleId]| -> Vec<ObjectId> {
        cards
            .iter()
            .map(|c| s.find_in_hand(P0, c).unwrap())
            .collect()
    };
    let done = choose(&s, P0, ids(&[ORNITHOPTER, FOREST, SWAMP]));
    let spirits = tokens(&done, P0, "Spirit Token");
    assert_eq!(spirits.len(), 3);
    assert!(done.has_keyword(spirits[0], Keyword::Flying));
    assert_eq!(done.player(P0).hand.len(), 3);
}

/// Occult Epiphany with X = 0 does nothing.
#[test]
fn occult_epiphany_for_zero() {
    let s = Scenario::new()
        .hand(P0, &[OCCULT_EPIPHANY, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &OCCULT_EPIPHANY,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(tokens(&s, P0, "Spirit Token").is_empty());
}

// ----- Spectral Arcanist -------------------------------------------------

/// Spectral Arcanist: casts an instant or sorcery from any graveyard with
/// mana value up to your Spirits (itself included), exiled afterwards.
#[test]
fn spectral_arcanist_casts_from_a_graveyard() {
    let base = || {
        pool_for(Scenario::new(), P0, "{3}{U}")
            .hand(P0, &[SPECTRAL_ARCANIST])
            .graveyard(P0, &[DIVINATION, GRIZZLY_BEARS])
            .graveyard(P1, &[LIGHTNING_BOLT])
            .unknown_library(P0, 5)
    };
    let bolt = |s: &GameState| s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let divination = |s: &GameState| s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let s = resolve_top(&play(&base().build(), P0, &SPECTRAL_ARCANIST, vec![]));
    assert!(
        cast_from(&s, P0, divination(&s), vec![], free()).is_err(),
        "mana value 3"
    );
    let target = vec![Target::Player(P1)];
    let done = settle(&cast_from(&s, P0, bolt(&s), target, free()).unwrap());
    assert_eq!(done.player(P1).life, 17);
    exiled(&done, &LIGHTNING_BOLT);

    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());

    // Three Spirits: Divination too.
    let s = base()
        .battlefield(P0, &[TIMIN_YOUTHFUL_GEIST, ETHEREAL_INVESTIGATOR])
        .build();
    let s = resolve_top(&play(&s, P0, &SPECTRAL_ARCANIST, vec![]));
    let done = settle(&cast_from(&s, P0, divination(&s), vec![], free()).unwrap());
    exiled(&done, &DIVINATION);
    assert!(
        done.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some(),
        "only one"
    );
}

// ----- Timin, Youthful Geist ---------------------------------------------

/// Timin: partner with Rhoda; at the beginning of each combat, the
/// opponent's too, taps up to one target creature.
#[test]
fn timin_finds_rhoda_and_taps_each_combat() {
    let s = pool_for(Scenario::new(), P0, "{4}{U}")
        .hand(P0, &[TIMIN_YOUTHFUL_GEIST])
        .library(P0, &[FOREST, RHODA_GEIST_AVENGER])
        .build();
    let s = play(&s, P0, &TIMIN_YOUTHFUL_GEIST, vec![]);
    assert!(s.has_keyword(bf(&s, P0, &TIMIN_YOUTHFUL_GEIST), Keyword::Partner));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let s = option(&s, P0, 1);
    let rhoda = find_in_library(&s, P0, &RHODA_GEIST_AVENGER).unwrap();
    let s = choose(&s, P0, vec![rhoda]);
    assert!(s.find_in_hand(P0, &RHODA_GEIST_AVENGER).is_some());

    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[TIMIN_YOUTHFUL_GEIST])
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        assert_eq!(s.turn.step, Step::BeginningOfCombat);
        let tapped = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
        assert!(tapped.object(giant).unwrap().tapped);
        let none = resolve_top(&choose_targets(&s, P0, vec![]));
        assert!(!none.object(giant).unwrap().tapped);
    }
}

/// Donal: the spell is copied even once it's been countered (608.2h).
#[test]
fn donal_copies_a_countered_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DONAL_HERALD_OF_WINGS])
        .hand(P0, &[WIND_DRAKE])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &WIND_DRAKE, vec![], Payment::from_pool());
    let drake = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &COUNTERSPELL, vec![Target::Object(drake)]);
    assert!(s.find_in_graveyard(P0, &WIND_DRAKE).is_some());
    let s = settle(&option(&settle(&s), P0, 1));
    assert_eq!(tokens(&s, P0, "Wind Drake").len(), 1);
}
