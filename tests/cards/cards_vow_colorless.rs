//! Behaviour tests for the colorless Innistrad: Crimson Vow (VOW) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn has_mana(s: &GameState, mana: ManaType) -> bool {
    s.player(P0).mana_pool.units.iter().any(|u| u.kind == mana)
}

fn blood() -> CardDefinition {
    cards::token(&cards::token_ids::BLOOD).unwrap()
}

// ---------------------------------------------------------------------------
// Cards

/// Blood Servitor: a Blood token when it enters.
#[test]
fn blood_servitor_makes_a_blood_token() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_SERVITOR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_and_settle(&s, &BLOOD_SERVITOR, vec![]);
    assert_eq!(named(&s, P0, "Blood Token"), 1);
}

/// Boarded Window: attackers get -1/-0; exiled at an end step if you were
/// dealt 4 or more damage this turn.
#[test]
fn boarded_window_weakens_attackers_and_exiles_itself_after_4_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BOARDED_WINDOW])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P1, &[giant], P0);
    assert_eq!(s.power(giant), Some(2));

    let build = |bolts: usize| {
        Scenario::new()
            .battlefield(P0, &[BOARDED_WINDOW])
            .hand(P0, &vec![LIGHTNING_BOLT; bolts])
            .mana(P0, ManaType::Red, bolts as u32)
            .build()
    };
    let mut s = build(2);
    for _ in 0..2 {
        s = cast_and_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    }
    assert_eq!(s.player(P0).life, 14);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &BOARDED_WINDOW).is_none());

    // 3 damage isn't enough.
    let s = cast_and_settle(&build(1), &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &BOARDED_WINDOW).is_some());
}

/// Ceremonial Knife: +1/+0 and combat damage makes Blood.
#[test]
fn ceremonial_knife_pumps_and_makes_blood() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, CEREMONIAL_KNIFE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knife = s.find_on_battlefield(P0, &CEREMONIAL_KNIFE).unwrap();
    let i = ability_index(&s, knife, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            knife,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain || !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(named(&s, P0, "Blood Token"), 1);
}

/// Dollhouse of Horrors: a hasty 0/0 Construct copy of an exiled creature card
/// that gets +1/+1 for each Construct you control.
#[test]
fn dollhouse_of_horrors_makes_construct_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[DOLLHOUSE_OF_HORRORS])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let d = s.find_on_battlefield(P0, &DOLLHOUSE_OF_HORRORS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let i = ability_index(&s, d, "Create a token that's a copy");
    let pay_with = |id| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, d, i, vec![], pay_with(forest)).is_err(),
        "a creature card"
    );
    let s = settle(&activate(&s, P0, d, i, vec![], pay_with(giant)).unwrap());
    let copy = s.find_on_battlefield_named(P0, "Hill Giant").unwrap();
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(1), Some(1)));
    let ch = s.characteristics(copy).unwrap();
    assert!(ch.has_subtype("Construct"));
    assert!(ch.has_type(CardType::Artifact));
    assert!(s.has_keyword(copy, Keyword::Haste));
    assert!(named(&s, P0, "Dollhouse of Horrors") == 1);
}

/// Foreboding Statue: taps for any color and gets an omen counter; with three
/// at your end step it untaps and transforms into Forsaken Thresher.
#[test]
fn foreboding_statue_transforms_after_three_omens() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREBODING_STATUE_FORSAKEN_THRESHER])
        .build();
    let statue = s
        .find_on_battlefield(P0, &FOREBODING_STATUE_FORSAKEN_THRESHER)
        .unwrap();
    let i = s
        .abilities_of(statue)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let t = activate_for_mana(&s, P0, statue, i, Payment::default(), ManaType::Blue).unwrap();
    assert!(has_mana(&t, ManaType::Blue));
    assert_eq!(
        t.object(statue)
            .unwrap()
            .counters
            .get(&CounterKind::Named("omen".into())),
        Some(&1)
    );

    let s = Scenario::new()
        .battlefield_tapped(P0, &[FOREBODING_STATUE_FORSAKEN_THRESHER])
        .counters(
            P0,
            &FOREBODING_STATUE_FORSAKEN_THRESHER,
            CounterKind::Named("omen".into()),
            3,
        )
        .build();
    let statue = s
        .find_on_battlefield(P0, &FOREBODING_STATUE_FORSAKEN_THRESHER)
        .unwrap();
    let s = through_end_step(&s);
    assert_eq!(face_name(&s, statue), "Forsaken Thresher");
    assert!(!s.object(statue).unwrap().tapped);
    assert_eq!((s.power(statue), s.toughness(statue)), (Some(5), Some(5)));
}

/// Forsaken Thresher: adds a mana at the beginning of your first main phase.
#[test]
fn forsaken_thresher_adds_mana_each_main_phase() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[FOREBODING_STATUE_FORSAKEN_THRESHER])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert_eq!(s.player(P0).mana_pool.units.len(), 1);
}

/// Honored Heirloom: any color; {2},{T}: exile a graveyard card.
#[test]
fn honored_heirloom_makes_mana_and_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[HONORED_HEIRLOOM])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let h = s.find_on_battlefield(P0, &HONORED_HEIRLOOM).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, h, "Exile target card");
    let t = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    let m = s
        .abilities_of(h)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let t = activate_for_mana(&s, P0, h, m, Payment::default(), ManaType::Green).unwrap();
    assert!(has_mana(&t, ManaType::Green));
}

/// Investigator's Journal: enters with suspect counters equal to the most
/// creatures a player controls; draw by removing one or sacrificing.
#[test]
fn investigators_journal_counts_suspects() {
    let s = Scenario::new()
        .hand(P0, &[INVESTIGATORS_JOURNAL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast_and_settle(&s, &INVESTIGATORS_JOURNAL, vec![]);
    let j = s.find_on_battlefield(P0, &INVESTIGATORS_JOURNAL).unwrap();
    let suspects = |s: &GameState| {
        s.object(j)
            .unwrap()
            .counters
            .get(&CounterKind::Named("suspect".into()))
            .copied()
    };
    assert_eq!(suspects(&s), Some(3));
    let i = ability_index(&s, j, "Remove a suspect counter");
    let t = settle(&activate(&s, P0, j, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(suspects(&t), Some(2));
    assert_eq!(t.player(P0).hand.len(), 1);
    let k = ability_index(&s, j, "Sacrifice this artifact");
    let t = settle(&activate(&s, P0, j, k, vec![], Payment::from_pool()).unwrap());
    assert!(t.find_on_battlefield(P0, &INVESTIGATORS_JOURNAL).is_none());
    assert_eq!(t.player(P0).hand.len(), 1);
}

/// Lantern of the Lost: exile a graveyard card; later exile every graveyard
/// and draw.
#[test]
fn lantern_of_the_lost_exiles_graveyards() {
    let s = Scenario::new()
        .hand(P0, &[LANTERN_OF_THE_LOST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LANTERN_OF_THE_LOST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    let lantern = s.find_on_battlefield(P0, &LANTERN_OF_THE_LOST).unwrap();
    let i = ability_index(&s, lantern, "Exile all cards from all graveyards");
    let s = settle(&activate(&s, P0, lantern, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P0).graveyard.is_empty() && s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Wedding Invitation: draw; sacrifice for an unblockable creature, with
/// lifelink if it's a Vampire.
#[test]
fn wedding_invitation_draws_and_gives_evasion() {
    let s = Scenario::new()
        .hand(P0, &[WEDDING_INVITATION])
        .battlefield(P0, &[VAMPIRE_INTERLOPER, GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let vampire = s.find_on_battlefield(P0, &VAMPIRE_INTERLOPER).unwrap();
    let s = cast_and_settle(&s, &WEDDING_INVITATION, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let inv = s.find_on_battlefield(P0, &WEDDING_INVITATION).unwrap();
    // It entered this turn: artifacts can tap at once.
    let i = ability_index(&s, inv, "can't be blocked this turn");
    let t = settle(
        &activate(
            &s,
            P0,
            inv,
            i,
            vec![Target::Object(vampire)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.has_keyword(vampire, Keyword::Lifelink));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = settle(
        &activate(
            &s,
            P0,
            inv,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!t.has_keyword(bears, Keyword::Lifelink));
}

/// Voldaren Estate: colorless; any color for Vampire spells at 1 life; Blood
/// tokens for {5}, cheaper with Vampires.
#[test]
fn voldaren_estate_taps_for_vampires_and_makes_blood() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLDAREN_ESTATE])
        .hand(P0, &[VAMPIRE_INTERLOPER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let estate = s.find_on_battlefield(P0, &VOLDAREN_ESTATE).unwrap();
    let abilities: Vec<usize> = s
        .abilities_of(estate)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect();
    let t = activate_for_mana(
        &s,
        P0,
        estate,
        abilities[1],
        Payment::default(),
        ManaType::Black,
    )
    .unwrap();
    assert_eq!(t.player(P0).life, 19);
    // Only a Vampire spell may use it: the Bears need {G}, which it can't pay.
    assert!(try_cast(&t, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let t = settle(&cast(
        &t,
        P0,
        &VAMPIRE_INTERLOPER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &VAMPIRE_INTERLOPER).is_some());

    // {5},{T}: Blood, {1} less for each Vampire.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VOLDAREN_ESTATE, VAMPIRE_INTERLOPER, VAMPIRE_INTERLOPER],
        )
        .mana(P0, ManaType::Red, 3)
        .build();
    let estate = s.find_on_battlefield(P0, &VOLDAREN_ESTATE).unwrap();
    let i = ability_index(&s, estate, "Create a Blood token");
    let s = settle(&activate(&s, P0, estate, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Blood Token"), 1);
    let _ = blood;
}
