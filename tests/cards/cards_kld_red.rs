//! Behaviour tests for the red Kaladesh (KLD) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Harnessed Lightning: you get {E}{E}{E}, then pay any amount; it deals
/// that much damage; the rest of the energy stays.
#[test]
fn harnessed_lightning_deals_the_energy_paid() {
    let s = Scenario::new()
        .hand(P0, &[HARNESSED_LIGHTNING])
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARNESSED_LIGHTNING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).energy(), 3);
    let two = option(&s, P0, 1);
    assert_eq!(two.object(angel).unwrap().damage, 2);
    assert_eq!(two.player(P0).energy(), 1);
    let none = option(&s, P0, 3);
    assert_eq!(none.object(angel).unwrap().damage, 0);
    assert_eq!(none.player(P0).energy(), 3);
}

/// Territorial Gorger: whenever you get one or more {E}, +2/+2 until end
/// of turn, once for three.
#[test]
fn territorial_gorger_grows_once_per_energy_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRITORIAL_GORGER])
        .hand(P0, &[HARNESSED_LIGHTNING])
        .mana(P0, ManaType::Red, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let gorger = s.find_on_battlefield(P0, &TERRITORIAL_GORGER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARNESSED_LIGHTNING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 3);
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = resolve_top(&s);
    assert_eq!((s.power(gorger), s.toughness(gorger)), (Some(4), Some(4)));
}

// ----- Shared helpers ------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

/// Taps `creatures` to pay a crew cost.
fn tapping(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

/// A test Vehicle: 3/3, crew 1.
fn test_vehicle() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-vehicle-kldr"), "Test Vehicle", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(1))
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

/// Casts `card` from P0's hand with `mana` red and resolves it and its
/// enters trigger up to a decision.
fn cast_red(card: &OracleId, mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Red, mana)
        .build();
    settle(&resolve_top(&cast(
        &s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )))
}

/// Whether P1's `blocker` may block P0's `attacker` right now.
fn may_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// Advances to P1's declare blockers decision after P0 attacks with `attackers`.
fn to_blocks(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, attackers, P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Red creatures and spells -------------------------------------------------

/// Built to Smash: target attacking creature gets +3/+3; an artifact
/// creature also gains trample.
#[test]
fn built_to_smash_pumps_attackers_and_tramples_with_artifacts() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[BUILT_TO_SMASH, BUILT_TO_SMASH])
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[bears, thopter], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &BUILT_TO_SMASH,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUILT_TO_SMASH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(!s.has_keyword(bears, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUILT_TO_SMASH,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(3), Some(5)));
    assert!(s.has_keyword(thopter, Keyword::Trample));
}

/// Combustible Gearhulk: the opponent may have you draw three; if not, you
/// mill three and it deals damage equal to their total mana value.
#[test]
fn combustible_gearhulk_deals_damage_or_draws() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[COMBUSTIBLE_GEARHULK])
            .library(P0, &[HILL_GIANT, SOL_RING, GRIZZLY_BEARS, ISLAND])
            .mana(P0, ManaType::Red, 6)
            .build()
    };
    let go = || {
        let s = setup();
        let s = resolve_top(&cast(
            &s,
            P0,
            &COMBUSTIBLE_GEARHULK,
            vec![],
            Payment::from_pool(),
        ));
        target_trigger(&s, P0, vec![Target::Player(P1)])
    };
    let s = go();
    let hulk = s.find_on_battlefield(P0, &COMBUSTIBLE_GEARHULK).unwrap();
    assert!(s.has_keyword(hulk, Keyword::FirstStrike));
    let draw = option(&s, P1, 0);
    assert_eq!(draw.player(P0).hand.len(), 3);
    assert_eq!(draw.player(P1).life, 20);
    let mill = option(&s, P1, 1);
    assert_eq!(mill.player(P0).graveyard.len(), 3);
    assert_eq!(mill.player(P1).life, 13, "4 + 1 + 2");
}

/// Fateful Showdown: damage equal to the cards in your hand (the spell
/// isn't counted), discard the hand, draw that many.
#[test]
fn fateful_showdown_counts_the_hand_as_it_resolves() {
    let s = Scenario::new()
        .hand(P0, &[FATEFUL_SHOWDOWN, GRIZZLY_BEARS, HILL_GIANT, ISLAND])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FATEFUL_SHOWDOWN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 3, "drew three");
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Furious Reprisal: 2 damage to each of two targets (not one twice).
#[test]
fn furious_reprisal_hits_two_different_targets() {
    let s = Scenario::new()
        .hand(P0, &[FURIOUS_REPRISAL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FURIOUS_REPRISAL,
            vec![Target::Player(P1), Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FURIOUS_REPRISAL,
        vec![Target::Player(P1), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Giant Spectacle: +2/+1 and menace.
#[test]
fn giant_spectacle_pumps_and_grants_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &GIANT_SPECTACLE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Menace));
}

/// Incendiary Sabotage: sacrifice an artifact as you cast it; 3 damage to
/// each creature.
#[test]
fn incendiary_sabotage_damages_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[INCENDIARY_SABOTAGE])
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(&s, P0, &INCENDIARY_SABOTAGE, vec![], Payment::from_pool()).is_err(),
        "needs a sacrifice"
    );
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &INCENDIARY_SABOTAGE, vec![], paid));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
        "4/4 survives"
    );
}

/// Inventor's Apprentice: +1/+1 while you control an artifact.
#[test]
fn inventors_apprentice_needs_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[INVENTORS_APPRENTICE])
        .battlefield(P1, &[SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &INVENTORS_APPRENTICE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(2)));
    let s = Scenario::new()
        .battlefield(P0, &[INVENTORS_APPRENTICE, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &INVENTORS_APPRENTICE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
}

/// Madcap Experiment: reveal until an artifact; it enters; the rest go to
/// the bottom; damage equal to the number revealed, the artifact included.
#[test]
fn madcap_experiment_deals_damage_for_each_revealed_card() {
    let s = Scenario::new()
        .hand(P0, &[MADCAP_EXPERIMENT])
        .library(P0, &[GRIZZLY_BEARS, ISLAND, SOL_RING, HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MADCAP_EXPERIMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).life, 17, "three cards revealed");
    assert_eq!(s.player(P0).library.len(), 3);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(
        top.card.name, "Hill Giant",
        "the unrevealed card stays on top"
    );
    // No artifact: reveal the whole library.
    let none = Scenario::new()
        .hand(P0, &[MADCAP_EXPERIMENT])
        .library(P0, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &none,
        P0,
        &MADCAP_EXPERIMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Pia Nalaar: a Thopter when it enters; {1}{R}: +1/+0 to an artifact
/// creature (not to Pia); {1}, sacrifice an artifact: target creature can't
/// block.
#[test]
fn pia_nalaar_makes_a_thopter_and_pumps_artifact_creatures() {
    let s = cast_red(&PIA_NALAAR, 3);
    assert_eq!(named_count(&s, P0, "Thopter Token"), 1);
    let s = Scenario::new()
        .battlefield(P0, &[PIA_NALAAR, ORNITHOPTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let pia = s.find_on_battlefield(P0, &PIA_NALAAR).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, pia, "Target artifact creature gets");
    assert!(
        activate(
            &s,
            P0,
            pia,
            i,
            vec![Target::Object(pia)],
            Payment::from_pool()
        )
        .is_err(),
        "Pia isn't an artifact creature"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            pia,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(1), Some(2)));
}

#[test]
fn pia_nalaar_stops_a_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[PIA_NALAAR, SOL_RING, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let pia = s.find_on_battlefield(P0, &PIA_NALAAR).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, pia, "can't block this turn");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, pia, i, vec![Target::Object(bears)], paid).unwrap());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    let s = to_blocks(&s, &[giant]);
    assert!(!may_block(&s, bears, giant));
    assert!(may_block(&s, angel, giant));
}

/// Quicksmith Genius: whenever an artifact you control enters, you may
/// discard a card; if you do, draw a card.
#[test]
fn quicksmith_genius_loots_for_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .battlefield(P0, &[QUICKSMITH_GENIUS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    let paid = choose(&s, P0, vec![bears]);
    assert!(paid.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(paid.player(P0).hand.len(), 1, "drew a card");
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Reckless Fireweaver: 1 damage to each opponent when an artifact you
/// control enters (not theirs).
#[test]
fn reckless_fireweaver_pings_for_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING])
        .battlefield(P0, &[RECKLESS_FIREWEAVER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 19);
}

/// Renegade Tactics: target creature can't block this turn; draw a card.
#[test]
fn renegade_tactics_stops_a_blocker_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[RENEGADE_TACTICS])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RENEGADE_TACTICS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = to_blocks(&s, &[giant]);
    assert!(!may_block(&s, bears, giant));
    assert!(may_block(&s, angel, giant));
}

/// Ruinous Gremlin: {2}{R}, sacrifice it: destroy target artifact.
#[test]
fn ruinous_gremlin_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[RUINOUS_GREMLIN])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let gremlin = s.find_on_battlefield(P0, &RUINOUS_GREMLIN).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, gremlin, "Destroy target artifact");
    assert!(
        activate(
            &s,
            P0,
            gremlin,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            gremlin,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P0, &RUINOUS_GREMLIN).is_none());
}

/// Salivating Gremlins: +2/+0 and trample when an artifact you control
/// enters.
#[test]
fn salivating_gremlins_grow_when_an_artifact_enters() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING])
        .battlefield(P0, &[SALIVATING_GREMLINS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let gremlins = s.find_on_battlefield(P0, &SALIVATING_GREMLINS).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(
        (s.power(gremlins), s.toughness(gremlins)),
        (Some(4), Some(3))
    );
    assert!(s.has_keyword(gremlins, Keyword::Trample));
}

/// Skyship Stalker: flying; {R}: +1/+0, first strike, haste.
#[test]
fn skyship_stalker_firebreathes() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYSHIP_STALKER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let id = s.find_on_battlefield(P0, &SKYSHIP_STALKER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    let pump = ability_index(&s, id, "+1/+0");
    let strike = ability_index(&s, id, "first strike");
    let haste = ability_index(&s, id, "haste");
    let s = settle(&activate(&s, P0, id, pump, vec![], Payment::from_pool()).unwrap());
    let s = settle(&activate(&s, P0, id, strike, vec![], Payment::from_pool()).unwrap());
    let s = settle(&activate(&s, P0, id, haste, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(id), Some(4));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert!(s.has_keyword(id, Keyword::Haste));
}

/// Spark of Creativity: exile the top card; deal damage equal to its mana
/// value, or (if you don't) you may play it this turn.
#[test]
fn spark_of_creativity_damages_or_lets_you_play() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SPARK_OF_CREATIVITY])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[HILL_GIANT, ISLAND])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPARK_OF_CREATIVITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    exiled(&s, &HILL_GIANT);
    let damage = option(&s, P0, 0);
    assert!(
        damage.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "4 damage kills it"
    );
    let play = option(&s, P0, 1);
    assert_eq!(play.object(bears).unwrap().damage, 0);
}

/// Speedway Fanatic: haste; the Vehicle it crews gains haste.
#[test]
fn speedway_fanatic_gives_haste_to_the_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[SPEEDWAY_FANATIC, GRIZZLY_BEARS])
        .permanent(P0, test_vehicle())
        .build();
    let fanatic = s.find_on_battlefield(P0, &SPEEDWAY_FANATIC).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(fanatic, Keyword::Haste));
    let vehicle = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-kldr"))
        .unwrap();
    let i = ability_index(&s, vehicle, "Crew");
    let other = settle(&activate(&s, P0, vehicle, i, vec![], tapping(&[bears])).unwrap());
    assert!(!other.has_keyword(vehicle, Keyword::Haste));
    let crewed = settle(&activate(&s, P0, vehicle, i, vec![], tapping(&[fanatic])).unwrap());
    assert!(crewed.has_keyword(vehicle, Keyword::Haste));
}

/// Spireside Infiltrator: 1 damage to each opponent whenever it becomes
/// tapped.
#[test]
fn spireside_infiltrator_pings_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPIRESIDE_INFILTRATOR])
        .build();
    let id = s.find_on_battlefield(P0, &SPIRESIDE_INFILTRATOR).unwrap();
    let s = settle(&attack(&s, P0, &[id], P1));
    assert_eq!(s.player(P1).life, 19);
}

/// Start Your Engines: Vehicles become artifact creatures, and creatures
/// (Vehicles included) get +2/+0; not the opponent's Vehicle.
#[test]
fn start_your_engines_animates_vehicles_and_pumps_creatures() {
    let s = Scenario::new()
        .hand(P0, &[START_YOUR_ENGINES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, test_vehicle())
        .permanent(P1, test_vehicle())
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-kldr"))
        .unwrap();
    let theirs = s
        .find_on_battlefield(P1, &OracleId::new("test-vehicle-kldr"))
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &START_YOUR_ENGINES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(mine));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(5), Some(3)));
    assert_eq!(s.power(bears), Some(4));
    assert!(!s.is_creature(theirs));
}

/// Terror of the Fairgrounds and Wayward Giant: their bodies.
#[test]
fn red_bodies() {
    let s = Scenario::new()
        .battlefield(P0, &[TERROR_OF_THE_FAIRGROUNDS, WAYWARD_GIANT])
        .build();
    let terror = s
        .find_on_battlefield(P0, &TERROR_OF_THE_FAIRGROUNDS)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &WAYWARD_GIANT).unwrap();
    assert_eq!((s.power(terror), s.toughness(terror)), (Some(5), Some(2)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(5)));
    assert!(s.has_keyword(giant, Keyword::Menace));
}

/// Welding Sparks: 3 plus the number of artifacts you control (counted as it
/// resolves).
#[test]
fn welding_sparks_scales_with_artifacts() {
    let setup = |artifacts: usize| {
        let mut cards = vec![];
        cards.extend(std::iter::repeat_n(SOL_RING, artifacts));
        Scenario::new()
            .hand(P0, &[WELDING_SPARKS])
            .battlefield(P0, &cards)
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    for (artifacts, dies) in [(0, false), (1, true), (2, true)] {
        let s = setup(artifacts);
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &WELDING_SPARKS,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert_eq!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(), dies);
    }
}

/// Chandra, Pyrogenius: +2: 2 damage to each opponent; -3: 4 damage to a
/// creature; -10: 6 damage to target player and each creature they control.
#[test]
fn chandra_pyrogenius_uses_its_loyalty_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_PYROGENIUS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_PYROGENIUS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let loyalty = |s: &GameState| s.object(chandra).unwrap().counter(&CounterKind::Loyalty);
    let i = ability_index(&s, chandra, "+2:");
    let plus = settle(&activate(&s, P0, chandra, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus.player(P1).life, 18);
    assert_eq!(loyalty(&plus), 7);
    let i = ability_index(&s, chandra, "−3:");
    let minus = settle(
        &activate(
            &s,
            P0,
            chandra,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let minus = act(&minus, GameAction::pass(P0));
    assert!(minus.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(loyalty(&minus), 2);
}

#[test]
fn chandra_pyrogenius_ultimate_hits_their_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_PYROGENIUS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .counters(P0, &CHANDRA_PYROGENIUS, CounterKind::Loyalty, 5)
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_PYROGENIUS).unwrap();
    let i = ability_index(&s, chandra, "−10:");
    let s = settle(
        &activate(
            &s,
            P0,
            chandra,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Liberating Combustion: 6 damage to a creature; you may search your
/// library and/or graveyard for Chandra, Pyrogenius.
#[test]
fn liberating_combustion_burns_and_fetches_chandra() {
    let s = Scenario::new()
        .hand(P0, &[LIBERATING_COMBUSTION])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[CHANDRA_PYROGENIUS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let chandra = find_in_library(&s, P0, &CHANDRA_PYROGENIUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIBERATING_COMBUSTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 6);
    let s = option(&s, P0, 1);
    // Library only (the first zone), then take Chandra.
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        choose(&s, P0, vec![chandra])
    } else {
        choose(&option(&s, P0, 0), P0, vec![chandra])
    };
    assert!(s.find_in_hand(P0, &CHANDRA_PYROGENIUS).is_some());
}

/// Renegade Firebrand: +1/+0 and first strike while you control a Chandra
/// planeswalker.
#[test]
fn renegade_firebrand_likes_chandra() {
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_FIREBRAND])
        .battlefield(P1, &[CHANDRA_PYROGENIUS])
        .build();
    let id = s.find_on_battlefield(P0, &RENEGADE_FIREBRAND).unwrap();
    assert_eq!(s.power(id), Some(3));
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
    let s = Scenario::new()
        .battlefield(P0, &[RENEGADE_FIREBRAND, CHANDRA_PYROGENIUS])
        .build();
    let id = s.find_on_battlefield(P0, &RENEGADE_FIREBRAND).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(2)));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

// ----- Energy -----------------------------------------------------------------

/// Aethertorch Renegade: four {E}; {T}, pay {E}{E}: 1 damage to a creature;
/// {T}, pay eight {E}: 6 damage to a player.
#[test]
fn aethertorch_renegade_shoots_for_energy() {
    let s = cast_red(&AETHERTORCH_RENEGADE, 3);
    assert_eq!(s.player(P0).energy(), 4);
    let mut s = Scenario::new()
        .battlefield(P0, &[AETHERTORCH_RENEGADE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    s.player_mut(P0).set_energy(8);
    let renegade = s.find_on_battlefield(P0, &AETHERTORCH_RENEGADE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let small = ability_index(&s, renegade, "1 damage");
    let shot = settle(
        &activate(
            &s,
            P0,
            renegade,
            small,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(shot.object(bears).unwrap().damage, 1);
    assert_eq!(shot.player(P0).energy(), 6);
    let big = ability_index(&s, renegade, "6 damage");
    let boom = settle(
        &activate(
            &s,
            P0,
            renegade,
            big,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(boom.player(P1).life, 14);
    assert_eq!(boom.player(P0).energy(), 0);
    s.player_mut(P0).set_energy(7);
    assert!(
        activate(
            &s,
            P0,
            renegade,
            big,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Lathnu Hellion: haste; two {E}; at your end step sacrifice it unless you
/// pay {E}{E}.
#[test]
fn lathnu_hellion_must_be_paid_for() {
    let s = cast_red(&LATHNU_HELLION, 3);
    assert_eq!(s.player(P0).energy(), 2);
    let hellion = s.find_on_battlefield(P0, &LATHNU_HELLION).unwrap();
    assert!(s.has_keyword(hellion, Keyword::Haste));
    let s = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    let paid = option(&s, P0, 0);
    assert!(paid.find_on_battlefield(P0, &LATHNU_HELLION).is_some());
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&s, P0, 1);
    assert!(declined.find_on_battlefield(P0, &LATHNU_HELLION).is_none());
}

/// Maulfist Doorbuster: two {E}; attacking, pay {E}: target creature can't
/// block this turn (any creature, not only it).
#[test]
fn maulfist_doorbuster_stops_a_blocker() {
    let s = cast_red(&MAULFIST_DOORBUSTER, 4);
    assert_eq!(s.player(P0).energy(), 2);
    let build = || {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MAULFIST_DOORBUSTER, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        s.player_mut(P0).set_energy(1);
        s
    };
    let s = build();
    let door = s.find_on_battlefield(P0, &MAULFIST_DOORBUSTER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P0, &[door, giant], P1);
    let attacked = target_trigger(&attacked, P0, vec![Target::Object(bears)]);
    let paid = advance_until(&option(&attacked, P0, 0), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(!may_block(&paid, bears, door));
    assert!(!may_block(&paid, bears, giant), "can't block any creature");
    let declined = advance_until(&option(&attacked, P0, 1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(may_block(&declined, bears, door));
}

/// Spontaneous Artist: one {E}; Pay {E}: target creature gains haste.
#[test]
fn spontaneous_artist_gives_haste() {
    let s = cast_red(&SPONTANEOUS_ARTIST, 4);
    assert_eq!(s.player(P0).energy(), 1);
    let artist = s.find_on_battlefield(P0, &SPONTANEOUS_ARTIST).unwrap();
    let i = ability_index(&s, artist, "gains haste");
    let s = settle(
        &activate(
            &s,
            P0,
            artist,
            i,
            vec![Target::Object(artist)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(artist, Keyword::Haste));
    assert_eq!(s.player(P0).energy(), 0);
}

/// Thriving Grubs: two {E}; attacking, pay {E}{E} for a +1/+1 counter.
#[test]
fn thriving_grubs_pays_energy_for_a_counter() {
    let s = cast_red(&THRIVING_GRUBS, 2);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THRIVING_GRUBS])
        .build();
    s.player_mut(P0).set_energy(2);
    let grubs = s.find_on_battlefield(P0, &THRIVING_GRUBS).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[grubs], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(counters_on(&paid, grubs), 1);
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&attacked, P0, 1);
    assert_eq!(counters_on(&declined, grubs), 0);
}
