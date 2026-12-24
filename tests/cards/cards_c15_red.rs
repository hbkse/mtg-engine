//! Behaviour tests for the red Commander 2015 (C15) cards, each checked
//! against its Oracle text and its rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

// ----- Dream Pillager --------------------------------------------------------

/// Dream Pillager hit P1 for 4 and its trigger resolved.
fn pillaged() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_PILLAGER, FOREST, PLAINS, PLAINS, MOUNTAIN])
        .library(
            P0,
            &[GRIZZLY_BEARS, MOUNTAIN, LIGHTNING_BOLT, SAVANNAH_LIONS],
        )
        .library(P0, &[SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let dragon = bf(&s, P0, &DREAM_PILLAGER);
    let s = resolve_stack(&hit_unblocked(&s, dragon));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(exiled_owned_by(&s, P0).len(), 4);
    s
}

/// Rulings: normal timing and costs apply; a land isn't cast; an instant
/// goes to the graveyard; the rest stay exiled.
#[test]
fn dream_pillager_lets_you_cast_what_it_exiled() {
    let s = pillaged();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let plains = bf(&s, P0, &PLAINS);
    let lions = exiled(&s, &SAVANNAH_LIONS);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let face = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, lions, vec![], Payment::tap(&[plains])).is_err(),
        "not in combat"
    );
    assert!(
        cast_from(&s, P0, bolt, face.clone(), Payment::default()).is_err(),
        "not for free"
    );
    let s = cast_from(&s, P0, bolt, face, Payment::tap(&[mountain])).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 13);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());

    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let land = GameAction::play_land(P0, exiled(&s, &MOUNTAIN)).build();
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    let s = cast_from(&s, P0, lions, vec![], Payment::tap(&[plains])).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(exiled_owned_by(&s, P0).len(), 2);
}

#[test]
fn dream_pillagers_cards_can_be_cast_only_that_turn() {
    let s = pillaged();
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P0));
    let face = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, bolt, face, Payment::tap(&[mountain])).is_err());
}

// ----- Magus of the Wheel ----------------------------------------------------

fn wheel(library: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_WHEEL])
        .hand(P0, &[ISLAND, ISLAND])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, library)
        .unknown_library(P1, library)
        .build();
    let s = use_ability(&s, P0, &MAGUS_OF_THE_WHEEL, "discards", vec![]).unwrap();
    assert!(s.find_in_graveyard(P0, &MAGUS_OF_THE_WHEEL).is_some());
    resolve_top(&s)
}

#[test]
fn magus_of_the_wheel_wheels_both_hands() {
    let s = wheel(10);
    for (player, graveyard) in [(P0, 3), (P1, 1)] {
        assert_eq!(s.player(player).hand.len(), 7);
        assert_eq!(s.player(player).graveyard.len(), graveyard);
    }
}

/// Ruling: fewer than seven cards in each library, "the game ends in a
/// draw".
#[test]
fn magus_of_the_wheel_can_draw_the_game() {
    let s = wheel(6);
    assert!(s.is_finished());
    assert!(!s.player(P0).in_game() && !s.player(P1).in_game());
}

// ----- Rite of the Raging Storm ----------------------------------------------

fn ragers(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Lightning Rager")
        .map(|o| o.id)
        .collect()
}

/// Each player gets a Rager in their own upkeep; it's gone at the end step.
#[test]
fn rite_of_the_raging_storm_makes_a_rager_each_upkeep() {
    let rite = Scenario::new().battlefield(P0, &[RITE_OF_THE_RAGING_STORM]);
    let s = resolve_stack(&at_upkeep_of(rite, P0));
    assert!(ragers(&s, P1).is_empty());
    let rager = ragers(&s, P0)[0];
    assert_eq!(pt(&s, rager), (5, 1));
    assert!(s.has_keyword(rager, Keyword::Trample));
    let s = hit_unblocked(&s, rager);
    assert_eq!(s.player(P1).life, 15);
    let s = through_end_step(&s);
    assert!(ragers(&s, P0).is_empty(), "sacrificed");
}

/// The opponent's Rager can't attack you or your planeswalkers, their other
/// creatures can; and (a ruling) it can once the Rite is gone.
#[test]
fn rite_of_the_raging_storm_keeps_ragers_off_its_controller() {
    let rite = Scenario::new()
        .battlefield(P0, &[RITE_OF_THE_RAGING_STORM, JACE_BELEREN])
        .battlefield(P1, &[HILL_GIANT, PLAINS])
        .hand(P1, &[DEMYSTIFY]);
    let s = resolve_stack(&at_upkeep_of(rite, P1));
    let rager = ragers(&s, P1)[0];
    let giant = bf(&s, P1, &HILL_GIANT);
    let jace = bf(&s, P0, &JACE_BELEREN);
    let attacks = to_declare_attackers(&s);
    assert!(try_declare_attack(&attacks, P1, &[rager], P0).is_err());
    let at_jace = vec![AttackDeclaration {
        attacker: rager,
        target: AttackTarget::Planeswalker(jace),
    }];
    assert!(
        apply(
            &attacks,
            GameAction::declare_attackers(P1, at_jace).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    try_declare_attack(&attacks, P1, &[giant], P0).unwrap();

    let rite = bf(&s, P0, &RITE_OF_THE_RAGING_STORM);
    let plains = bf(&s, P1, &PLAINS);
    let s = cast(&s, P1, &DEMYSTIFY, vec![obj(rite)], Payment::tap(&[plains]));
    let s = to_declare_attackers(&resolve_top(&s));
    try_declare_attack(&s, P1, &[rager], P0).unwrap();
}

// ----- Awaken the Sky Tyrant -------------------------------------------------

/// Ruling: it triggers for each source, "but you can sacrifice it only
/// once": one Dragon.
#[test]
fn awaken_the_sky_tyrant_makes_one_dragon_for_two_sources() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AWAKEN_THE_SKY_TYRANT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let attackers = [bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS)];
    let s = attack(&to_declare_attackers(&s), P1, &attackers, P0);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &AWAKEN_THE_SKY_TYRANT).is_some());
    let mine = s.permanents_controlled_by(P0);
    assert_eq!(mine.len(), 1);
    assert_eq!(pt(&s, mine[0]), (5, 5));
    assert!(s.has_keyword(mine[0], Keyword::Flying));
}

/// Any source, a spell too; not one you control.
#[test]
fn awaken_the_sky_tyrant_wants_an_opponents_source() {
    let base = |caster: PlayerId| {
        Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[AWAKEN_THE_SKY_TYRANT])
            .hand(caster, &[LIGHTNING_BOLT])
            .mana(caster, ManaType::Red, 1)
            .build()
    };
    let at_p0 = vec![Target::Player(P0)];
    let s = play(&base(P1), P1, &LIGHTNING_BOLT, at_p0.clone());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield_named(P0, "Dragon Token").is_some());
    let s = play(&base(P0), P0, &LIGHTNING_BOLT, at_p0);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &AWAKEN_THE_SKY_TYRANT).is_some());
}

// ----- Meteor Blast ----------------------------------------------------------

fn meteor(s: &GameState, x: u32, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &METEOR_BLAST).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .x(x)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Ruling: it can't target the same permanent or player more than once.
#[test]
fn meteor_blast_deals_four_to_each_of_x_targets() {
    let s = Scenario::new()
        .hand(P0, &[METEOR_BLAST])
        .battlefield(P1, &[SERRA_ANGEL, SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 6)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let dragon = bf(&s, P1, &SHIVAN_DRAGON);
    let face = Target::Player(P1);
    assert!(meteor(&s, 2, vec![face, face]).is_err());
    assert!(meteor(&s, 3, vec![face, obj(angel)]).is_err());
    assert!(meteor(&s, 1, vec![face, obj(angel)]).is_err());
    assert!(
        meteor(
            &s,
            4,
            vec![face, obj(angel), obj(dragon), Target::Player(P0)]
        )
        .is_err()
    );
    let s = resolve_top(&meteor(&s, 3, vec![face, obj(angel), obj(dragon)]).unwrap());
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.object(dragon).unwrap().damage, 4);
}

// ----- Mizzix's Mastery ------------------------------------------------------

/// The copies on offer.
fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => vec![*copy],
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) => copies.clone(),
        other => panic!("expected copies to cast, got {other:?}"),
    }
}

fn copy_named(s: &GameState, name: &str) -> ObjectId {
    offered(s)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == name)
        .unwrap_or_else(|| panic!("no copy of {name}"))
}

fn mastery(graveyard: &[OracleId]) -> GameState {
    plenty(
        Scenario::new()
            .hand(P0, &[MIZZIXS_MASTERY])
            .graveyard(P0, graveyard)
            .graveyard(P1, &[LIGHTNING_BOLT])
            .unknown_library(P0, 10),
        P0,
    )
    .build()
}

#[test]
fn mizzixs_mastery_casts_a_copy_of_one_card() {
    let s = mastery(&[LAVA_AXE, GRIZZLY_BEARS]);
    let axe = s.find_in_graveyard(P0, &LAVA_AXE).unwrap();
    for bad in [
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap(),
    ] {
        let paid = Payment::from_pool();
        assert!(try_cast(&s, P0, &MIZZIXS_MASTERY, vec![obj(bad)], paid).is_err());
    }
    let s = play(&s, P0, &MIZZIXS_MASTERY, vec![obj(axe)]);
    let copy = copy_named(&s, "Lava Axe");
    let cast_it = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    let done = resolve_stack(&cast_it);
    assert_eq!(done.player(P1).life, 15);
    // The card and Mizzix's Mastery stay exiled.
    assert_eq!(exiled_owned_by(&done, P0).len(), 2);

    let declined = option(&s, P0, 0);
    assert!(declined.stack.is_empty());
    assert_eq!(declined.player(P1).life, 20);
    assert_eq!(exiled_owned_by(&declined, P0).len(), 2);
}

/// Rulings: "you may cast the copies in any order. The last copy you cast
/// will be the first one to resolve"; overloaded, it has no targets.
#[test]
fn mizzixs_mastery_overloaded_casts_copies_of_them_all() {
    let s = mastery(&[LAVA_AXE, DIVINATION, LIGHTNING_BOLT, GRIZZLY_BEARS]);
    let overload = Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    };
    let s = play_with(&s, overload);
    assert_eq!(offered(&s).len(), 3);
    let face = vec![Target::Player(P1)];
    let s = cast_from(&s, P0, copy_named(&s, "Divination"), vec![], free()).unwrap();
    let s = cast_from(&s, P0, copy_named(&s, "Lava Axe"), face, free()).unwrap();
    let s = option(&s, P0, 0);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15, "Lava Axe first");
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(exiled_owned_by(&s, P0).len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

fn play_with(s: &GameState, payment: Payment) -> GameState {
    resolve_top(&cast(s, P0, &MIZZIXS_MASTERY, vec![], payment))
}

// ----- Fiery Confluence ------------------------------------------------------

fn fiery(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &FIERY_CONFLUENCE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

fn before_fiery(theirs: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, &[FIERY_CONFLUENCE])
        .mana(P0, ManaType::Red, 4)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, theirs)
        .build()
}

#[test]
fn fiery_confluence_does_all_three() {
    let s = before_fiery(&[HILL_GIANT, SOL_RING, GLORIOUS_ANTHEM]);
    let ring = bf(&s, P1, &SOL_RING);
    let anthem = bf(&s, P1, &GLORIOUS_ANTHEM);
    assert!(fiery(&s, vec![0, 1, 2], vec![obj(anthem)]).is_err());
    let s = resolve_top(&fiery(&s, vec![0, 1, 2], vec![obj(ring)]).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Ruling: the second mode three times against Guardian Seraph: "a total of
/// 3 damage".
#[test]
fn fiery_confluence_deals_its_damage_in_separate_events() {
    let s = before_fiery(&[GUARDIAN_SERAPH]);
    let s = resolve_top(&fiery(&s, vec![1, 1, 1], vec![]).unwrap());
    assert_eq!(s.player(P1).life, 17);
    let s = before_fiery(&[]);
    let s = resolve_top(&fiery(&s, vec![1, 1, 1], vec![]).unwrap());
    assert_eq!(s.player(P1).life, 14);
}

// ----- Warchief Giant --------------------------------------------------------

/// Haste; ruling: against its only opponent it makes no tokens.
#[test]
fn warchief_giant_attacks_at_once_and_alone() {
    let s = Scenario::new()
        .hand(P0, &[WARCHIEF_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = play(&s, P0, &WARCHIEF_GIANT, vec![]);
    let giant = bf(&s, P0, &WARCHIEF_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    assert_eq!(resolve_top(&s).battlefield.len(), 1);
}
