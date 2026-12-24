//! Behaviour tests for the blue March of the Machine: The Aftermath (MAT)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Training Grounds: "Activated abilities of creatures you control cost {2}
/// less to activate. This effect can't reduce the mana in that cost to less
/// than one mana."
#[test]
fn training_grounds_reduces_creature_abilities_down_to_one_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAINING_GROUNDS, CLAY_STATUE, CARRION_ANTS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let statue = s.find_on_battlefield(P0, &CLAY_STATUE).unwrap();
    let ants = s.find_on_battlefield(P0, &CARRION_ANTS).unwrap();
    // {2} costs {1}, not {0}.
    let regenerate = ability_index(&s, statue, "Regenerate");
    let s = activate(&s, P0, statue, regenerate, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    // {1} stays {1}.
    let pump = ability_index(&s, ants, "+1/+1");
    assert!(activate(&s, P0, ants, pump, vec![], Payment::from_pool()).is_err());
}

/// Filter Out: "Return all noncreature, nonland permanents to their
/// owners' hands."
#[test]
fn filter_out_returns_noncreature_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, CLAY_STATUE, FOREST])
        .battlefield(P1, &[DEIFICATION, SHIVAN_DRAGON, ISLAND])
        .hand(P0, &[FILTER_OUT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FILTER_OUT, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(
        s.find_in_hand(P1, &DEIFICATION).is_some(),
        "to its owner's hand"
    );
    assert!(
        s.find_on_battlefield(P0, &CLAY_STATUE).is_some(),
        "an artifact creature is a creature"
    );
    assert!(s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Tolarian Contempt: a rejection counter on each creature your opponents
/// control as it enters; at your end step, one of them goes to the top or
/// bottom of its owner's library.
#[test]
fn tolarian_contempt_marks_opponents_creatures_and_removes_one_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SHIVAN_DRAGON, SERRA_ANGEL])
        .hand(P0, &[TOLARIAN_CONTEMPT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOLARIAN_CONTEMPT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let rejection = CounterKind::Named("rejection".into());
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(dragon).unwrap().counter(&rejection), 1);
    assert_eq!(s.object(angel).unwrap().counter(&rejection), 1);
    assert_eq!(
        s.object(bears).unwrap().counter(&rejection),
        0,
        "only the opponents' creatures"
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.priority.is_some() && !s.stack.is_empty()
            || matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    // Only creatures with a counter are legal: P0's own Bears aren't.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(dragon)]);
    let s = resolve_top(&s);
    // Its owner chooses top or bottom of their library.
    let s = option(&s, P1, 0);
    assert!(s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none());
    assert!(find_in_library(&s, P1, &SHIVAN_DRAGON).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Vesuvan Drifter: "At the beginning of each combat, you may reveal the
/// top card of your library. If you reveal a creature card this way, this
/// creature becomes a copy of that card until end of turn, except it has
/// flying."
#[test]
fn vesuvan_drifter_copies_a_revealed_creature_card() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[VESUVAN_DRIFTER])
            .library(P0, &[top, MOUNTAIN])
            .build()
    };
    let to_combat = |s: &GameState| {
        let s = advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat && (!s.stack.is_empty() || s.pending.is_some())
        });
        resolve_top(&s)
    };
    // A creature on top: the Drifter becomes a Grizzly Bears with flying.
    let s = to_combat(&build(GRIZZLY_BEARS));
    let s = option(&s, P0, 1);
    let drifter = s.find_on_battlefield_named(P0, "Grizzly Bears").unwrap();
    assert_eq!((s.power(drifter), s.toughness(drifter)), (Some(2), Some(2)));
    assert!(s.has_keyword(drifter, Keyword::Flying));
    // Rule 707.2 (ruling): a copy, it has none of its own abilities but
    // the flying of the exception.
    let abilities = s.characteristics(drifter).unwrap().abilities.clone();
    assert!(
        !abilities
            .iter()
            .any(|a| matches!(a, Ability::Static(StaticAbility::MayLookAtTopOfLibrary))),
        "no longer looks at the top card"
    );
    assert!(!abilities.iter().any(|a| matches!(a, Ability::Triggered(_))));
    // It's a copy until end of turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.find_on_battlefield_named(P0, "Grizzly Bears").is_some());
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(s.find_on_battlefield(P0, &VESUVAN_DRIFTER).is_some());
    // A noncreature card on top: nothing happens.
    let s = to_combat(&build(LIGHTNING_BOLT));
    let s = option(&s, P0, 1);
    let drifter = s.find_on_battlefield(P0, &VESUVAN_DRIFTER).unwrap();
    assert_eq!((s.power(drifter), s.toughness(drifter)), (Some(2), Some(4)));
    // Declining reveals nothing and copies nothing.
    let s = to_combat(&build(GRIZZLY_BEARS));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &VESUVAN_DRIFTER).is_some());
}
