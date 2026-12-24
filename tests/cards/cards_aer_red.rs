//! Behaviour tests for the red Aether Revolt (AER) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

/// A test Vehicle: 3/3, crew 1.
fn test_vehicle() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-vehicle-aerr"), "Test Vehicle", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(1))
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

/// Casts Lightning Bolt from P0's hand at `target` and resolves it.
fn bolt(s: &GameState, target: Target) -> GameState {
    settle(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

// ----- Red spells and creatures -------------------------------------------------

/// Chandra's Revolution: 4 damage to a creature; tap target land, which
/// doesn't untap during its controller's next untap step (even if already
/// tapped).
#[test]
fn chandras_revolution_burns_and_freezes_a_land() {
    let s = Scenario::new()
        .hand(P0, &[CHANDRAS_REVOLUTION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[ISLAND])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANDRAS_REVOLUTION,
        vec![Target::Object(bears), Target::Object(island)],
        Payment::from_pool(),
    ));
    assert!(s.object(island).unwrap().tapped);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(island).unwrap().tapped, "doesn't untap");
    let _ = forest;
}

/// Embraal Gear-Smasher: {T}, sacrifice an artifact: 2 damage to each
/// opponent.
#[test]
fn embraal_gear_smasher_burns_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBRAAL_GEAR_SMASHER, SOL_RING])
        .build();
    let smasher = s.find_on_battlefield(P0, &EMBRAAL_GEAR_SMASHER).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, smasher, "Sacrifice an artifact");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, smasher, i, vec![], paid).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(smasher).unwrap().tapped);
}

/// Enraged Giant, Sweatworks Brawler, Lathnu Sailback, Frontline Rebel and
/// Freejam Regent: bodies and keywords.
#[test]
fn red_bodies_and_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ENRAGED_GIANT,
                SWEATWORKS_BRAWLER,
                LATHNU_SAILBACK,
                FREEJAM_REGENT,
            ],
        )
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &ENRAGED_GIANT).unwrap();
    let brawler = s.find_on_battlefield(P0, &SWEATWORKS_BRAWLER).unwrap();
    let sailback = s.find_on_battlefield(P0, &LATHNU_SAILBACK).unwrap();
    let regent = s.find_on_battlefield(P0, &FREEJAM_REGENT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Trample) && s.has_keyword(giant, Keyword::Haste));
    assert!(s.has_keyword(brawler, Keyword::Menace));
    assert_eq!(
        (s.power(sailback), s.toughness(sailback)),
        (Some(5), Some(4))
    );
    assert!(s.has_keyword(regent, Keyword::Flying));
    let i = ability_index(&s, regent, "+2/+0");
    let s = settle(&activate(&s, P0, regent, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(regent), Some(6));
}

/// Frontline Rebel: attacks each combat if able.
#[test]
fn frontline_rebel_must_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FRONTLINE_REBEL])
        .build();
    let rebel = s.find_on_battlefield(P0, &FRONTLINE_REBEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let _ = rebel;
}

/// Gremlin Infestation: 2 damage to the enchanted artifact's controller at
/// your end step; when it goes to the graveyard, a 2/2 Gremlin.
#[test]
fn gremlin_infestation_burns_and_makes_a_gremlin() {
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .battlefield(P1, &[SOL_RING])
        .attached(P0, &GREMLIN_INFESTATION, P1, &SOL_RING)
        .mana(P0, ManaType::White, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let burned = settle(&advance_until(&s, |s| s.turn.step == Step::End));
    assert_eq!(burned.player(P1).life, 18);
    assert_eq!(burned.player(P0).life, 20);
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(named_count(&s, P0, "Gremlin Token"), 1);
    let gremlin = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Gremlin Token")
        .unwrap();
    assert_eq!((s.power(gremlin), s.toughness(gremlin)), (Some(2), Some(2)));
}

/// Hungry Flames: 3 damage to a creature and 2 to a player; both targets
/// are required.
#[test]
fn hungry_flames_hits_both_targets() {
    let s = Scenario::new()
        .hand(P0, &[HUNGRY_FLAMES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HUNGRY_FLAMES,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNGRY_FLAMES,
        vec![Target::Object(bears), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Indomitable Creativity: destroy X creatures and/or artifacts; their
/// controllers each reveal until an artifact or creature and put it onto the
/// battlefield.
#[test]
fn indomitable_creativity_replaces_the_destroyed_permanents() {
    let s = Scenario::new()
        .hand(P0, &[INDOMITABLE_CREATIVITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND, FOREST, SOL_RING])
        .library(P1, &[ISLAND, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &INDOMITABLE_CREATIVITY,
        vec![Target::Object(bears), Target::Object(giant)],
        2,
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(
        s.find_on_battlefield(P0, &SOL_RING).is_some(),
        "my replacement"
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(), "theirs");
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// Indomitable Creativity: only the players who lost a permanent reveal and
/// shuffle; destroying only the opponent's creature leaves your library's
/// order alone, and shuffles theirs.
#[test]
fn indomitable_creativity_shuffles_only_the_libraries_it_revealed_from() {
    let names = |s: &GameState, p: PlayerId| -> Vec<String> {
        s.player(p)
            .library
            .iter()
            .map(|id| s.object(*id).unwrap().card.name.clone())
            .collect()
    };
    // A permanent Rest in Peace exiled instead was still destroyed (701.8a).
    for mine in [&[][..], &[REST_IN_PEACE]] {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .hand(P0, &[INDOMITABLE_CREATIVITY])
            .battlefield(P1, &[HILL_GIANT])
            .library(
                P0,
                &[
                    ISLAND, FOREST, MOUNTAIN, PLAINS, SOL_RING, ISLAND, FOREST, MOUNTAIN,
                ],
            )
            .library(
                P1,
                &[
                    ISLAND,
                    FOREST,
                    MOUNTAIN,
                    PLAINS,
                    ISLAND,
                    FOREST,
                    MOUNTAIN,
                    SERRA_ANGEL,
                    PLAINS,
                    ISLAND,
                    FOREST,
                    MOUNTAIN,
                ],
            )
            .mana(P0, ManaType::Red, 4)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let mine_before = names(&s, P0);
        let theirs_before = names(&s, P1);
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &INDOMITABLE_CREATIVITY,
            vec![Target::Object(giant)],
            1,
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
        assert_eq!(names(&s, P0), mine_before, "my library wasn't touched");
        let mut expected = theirs_before.clone();
        expected.remove(expected.iter().position(|n| n == "Serra Angel").unwrap());
        let theirs_after = names(&s, P1);
        let mut sorted_after = theirs_after.clone();
        sorted_after.sort();
        let mut sorted_expected = expected.clone();
        sorted_expected.sort();
        assert_eq!(sorted_after, sorted_expected, "the same cards");
        assert_ne!(theirs_after, expected, "their library was shuffled");
    }
}

/// Invigorated Rampage: +4/+0 and trample, or two creatures +2/+0 and
/// trample.
#[test]
fn invigorated_rampage_has_two_modes() {
    let s = Scenario::new()
        .hand(P0, &[INVIGORATED_RAMPAGE, INVIGORATED_RAMPAGE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &INVIGORATED_RAMPAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(one.power(bears), Some(6));
    assert!(one.has_keyword(bears, Keyword::Trample));
    let two = resolve_top(&cast_mode(
        &s,
        P0,
        &INVIGORATED_RAMPAGE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((two.power(bears), two.power(giant)), (Some(4), Some(5)));
    assert!(two.has_keyword(giant, Keyword::Trample));
}

/// Kari Zev's Expertise: gain control of target creature or Vehicle until
/// end of turn, untap it, haste; cast a spell with mana value 2 or less
/// free.
#[test]
fn kari_zevs_expertise_steals_and_casts_free() {
    let s = Scenario::new()
        .hand(P0, &[KARI_ZEVS_EXPERTISE, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .permanent(P1, test_vehicle())
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KARI_ZEVS_EXPERTISE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let stolen = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(!s.object(stolen).unwrap().tapped);
    assert!(s.has_keyword(stolen, Keyword::Haste));
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    let s = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Pia's Revolution: when a nontoken artifact of yours goes to your
/// graveyard, return it unless the opponent has it deal 3 damage to them.
#[test]
fn pias_revolution_returns_the_artifact_or_burns_them() {
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT])
        .battlefield(P0, &[PIAS_REVOLUTION, SOL_RING])
        .mana(P0, ManaType::White, 2)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let s = target_trigger(&s, P0, vec![Target::Player(P1)]);
    // P1 chooses: option 0 takes 3 damage, option 1 lets you have the card.
    let burned = settle(&option(&s, P1, 0));
    assert_eq!(burned.player(P1).life, 17);
    assert!(burned.find_in_graveyard(P0, &SOL_RING).is_some());
    let returned = settle(&option(&s, P1, 1));
    assert_eq!(returned.player(P1).life, 20);
    assert!(returned.find_in_hand(P0, &SOL_RING).is_some());
}

/// Precise Strike: +1/+0 and first strike.
#[test]
fn precise_strike_pumps_and_grants_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[PRECISE_STRIKE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRECISE_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Quicksmith Rebel: the artifact gains "{T}: 2 damage to any target" while
/// you control the Rebel.
#[test]
fn quicksmith_rebel_makes_an_artifact_a_gun() {
    let s = Scenario::new()
        .hand(P0, &[QUICKSMITH_REBEL, LIGHTNING_BOLT])
        .battlefield(P0, &[ARCANE_SIGNET])
        .mana(P0, ManaType::Red, 5)
        .build();
    let signet = s.find_on_battlefield(P0, &ARCANE_SIGNET).unwrap();
    let before = s.abilities_of(signet).len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUICKSMITH_REBEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, P0, vec![Target::Object(signet)]);
    assert_eq!(s.abilities_of(signet).len(), before + 1);
    let i = ability_index(&s, signet, "2 damage to any target");
    let shot = settle(
        &activate(
            &s,
            P0,
            signet,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(shot.player(P1).life, 18);
    let rebel = s.find_on_battlefield(P0, &QUICKSMITH_REBEL).unwrap();
    let s = bolt(&s, Target::Object(rebel));
    assert_eq!(s.abilities_of(signet).len(), before, "the Rebel left");
}

/// Ravenous Intruder: sacrifice an artifact: +2/+2.
#[test]
fn ravenous_intruder_feeds_on_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_INTRUDER, SOL_RING])
        .build();
    let intruder = s.find_on_battlefield(P0, &RAVENOUS_INTRUDER).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, intruder, "Sacrifice an artifact");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, intruder, i, vec![], paid).unwrap());
    assert_eq!(
        (s.power(intruder), s.toughness(intruder)),
        (Some(3), Some(4))
    );
}

/// Reckless Racer: first strike; whenever it becomes tapped, you may
/// discard a card, then draw.
#[test]
fn reckless_racer_loots_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RECKLESS_RACER])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let racer = s.find_on_battlefield(P0, &RECKLESS_RACER).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(racer, Keyword::FirstStrike));
    let attacked = settle(&attack(&s, P0, &[racer], P1));
    let looted = choose(&attacked, P0, vec![bears]);
    assert!(looted.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(looted.player(P0).hand.len(), 1);
    let declined = choose(&attacked, P0, vec![]);
    assert!(declined.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Release the Gremlins: destroy X target artifacts; create X Gremlins.
#[test]
fn release_the_gremlins_destroys_artifacts_for_gremlins() {
    let s = Scenario::new()
        .hand(P0, &[RELEASE_THE_GREMLINS])
        .battlefield(P1, &[SOL_RING, ARCANE_SIGNET, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let signet = s.find_on_battlefield(P1, &ARCANE_SIGNET).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RELEASE_THE_GREMLINS,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &RELEASE_THE_GREMLINS,
        vec![Target::Object(ring), Target::Object(signet)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &ARCANE_SIGNET).is_none());
    assert_eq!(named_count(&s, P0, "Gremlin Token"), 2);
}

/// Siege Modification: a Vehicle enchanted becomes a creature; +3/+0 and
/// first strike.
#[test]
fn siege_modification_animates_a_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[SIEGE_MODIFICATION])
        .permanent(P0, test_vehicle())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let vehicle = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-aerr"))
        .unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SIEGE_MODIFICATION,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIEGE_MODIFICATION,
        vec![Target::Object(vehicle)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(vehicle));
    assert_eq!((s.power(vehicle), s.toughness(vehicle)), (Some(6), Some(3)));
    assert!(s.has_keyword(vehicle, Keyword::FirstStrike));
}

#[test]
fn siege_modification_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SIEGE_MODIFICATION, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Wrangle: gain control of a creature with power 4 or less until end of
/// turn; untap it; haste.
#[test]
fn wrangle_steals_a_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[WRANGLE])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[FEN_HAULER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let hauler = s.find_on_battlefield(P1, &FEN_HAULER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WRANGLE,
            vec![Target::Object(hauler)],
            Payment::from_pool()
        )
        .is_err(),
        "power 5"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WRANGLE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(!s.object(mine).unwrap().tapped);
    assert!(s.has_keyword(mine, Keyword::Haste));
}

// ----- Energy -----------------------------------------------------------------

/// Aether Chaser: first strike; two {E}; attacking, pay {E}{E} for a Servo.
#[test]
fn aether_chaser_makes_a_servo_for_energy() {
    let s = cast_red(&AETHER_CHASER, 2);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AETHER_CHASER])
        .build();
    s.player_mut(P0).set_energy(2);
    let chaser = s.find_on_battlefield(P0, &AETHER_CHASER).unwrap();
    assert!(s.has_keyword(chaser, Keyword::FirstStrike));
    let attacked = resolve_top(&attack(&s, P0, &[chaser], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(named_count(&paid, P0, "Servo Token"), 1);
    let declined = option(&attacked, P0, 1);
    assert_eq!(named_count(&declined, P0, "Servo Token"), 0);
}

/// Lightning Runner: double strike, haste; attacking gives {E}{E}; paying
/// eight untaps all your creatures and adds a combat phase.
#[test]
fn lightning_runner_untaps_your_creatures_for_energy() {
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LIGHTNING_RUNNER])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .build();
    let runner = s.find_on_battlefield(P0, &LIGHTNING_RUNNER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(runner, Keyword::DoubleStrike));
    assert!(s.has_keyword(runner, Keyword::Haste));
    s.player_mut(P0).set_energy(6);
    let attacked = resolve_top(&attack(&s, P0, &[runner], P1));
    assert_eq!(attacked.player(P0).energy(), 8);
    let paid = option(&attacked, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    assert!(!paid.object(bears).unwrap().tapped, "all creatures untap");
    let declined = option(&attacked, P0, 1);
    assert!(declined.object(bears).unwrap().tapped);
}

/// Scrapper Champion: double strike; two {E}; attacking, pay {E}{E} for a
/// +1/+1 counter.
#[test]
fn scrapper_champion_pays_energy_for_a_counter() {
    let s = cast_red(&SCRAPPER_CHAMPION, 4);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCRAPPER_CHAMPION])
        .build();
    s.player_mut(P0).set_energy(2);
    let champion = s.find_on_battlefield(P0, &SCRAPPER_CHAMPION).unwrap();
    assert!(s.has_keyword(champion, Keyword::DoubleStrike));
    let attacked = resolve_top(&attack(&s, P0, &[champion], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(counters_on(&paid, champion), 1);
    let declined = option(&attacked, P0, 1);
    assert_eq!(counters_on(&declined, champion), 0);
}
