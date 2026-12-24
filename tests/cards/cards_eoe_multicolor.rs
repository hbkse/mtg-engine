//! Edge of Eternities (EOE) multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Answers a pending choice of targets for a trigger, if there is one.
fn targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// How many permanents named `name` `p` controls.
fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Passes until the end step begins; resolves what triggered there.
fn end_step(s: &GameState) -> GameState {
    let s = advance_until(s, |s| s.turn.step == Step::End);
    if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    }
}

/// Alpharael, Dreaming Acolyte: draws two, then discards an artifact card
/// or two cards; deathtouch only during its controller's turn.
#[test]
fn alpharael_dreaming_acolyte_draws_then_discards_an_artifact_or_two() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[ALPHARAEL_DREAMING_ACOLYTE])
        .library(P0, &[JEWELED_AMULET, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALPHARAEL_DREAMING_ACOLYTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
    let amulet = s.find_in_hand(P0, &JEWELED_AMULET).unwrap();
    let artifact = choose(&s, P0, vec![amulet]);
    assert!(artifact.find_in_graveyard(P0, &JEWELED_AMULET).is_some());
    assert!(
        artifact.find_in_hand(P0, &BEAR_CUB).is_some(),
        "kept the rest"
    );
    let two = choose(&s, P0, vec![]);
    assert!(two.player(P0).hand.is_empty(), "discarded two");
    assert_eq!(two.player(P0).graveyard.len(), 2);
    let alpharael = two
        .find_on_battlefield(P0, &ALPHARAEL_DREAMING_ACOLYTE)
        .unwrap();
    assert!(two.has_keyword(alpharael, Keyword::Deathtouch), "your turn");
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ALPHARAEL_DREAMING_ACOLYTE])
        .build();
    let alpharael = theirs
        .find_on_battlefield(P0, &ALPHARAEL_DREAMING_ACOLYTE)
        .unwrap();
    assert!(!theirs.has_keyword(alpharael, Keyword::Deathtouch));
}

/// Biomechan Engineer: a Lander on entering; {8} draws two and makes a
/// Robot.
#[test]
fn biomechan_engineer_makes_a_lander_and_draws_for_eight() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[BIOMECHAN_ENGINEER])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BIOMECHAN_ENGINEER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named(&s, P0, "Lander Token"), 1);
    let s = Scenario::new()
        .battlefield(P0, &[BIOMECHAN_ENGINEER])
        .mana(P0, ManaType::Blue, 8)
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let engineer = s.find_on_battlefield(P0, &BIOMECHAN_ENGINEER).unwrap();
    let index = ability_index(&s, engineer, "{8}");
    let s = resolve_top(&activate(&s, P0, engineer, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(named(&s, P0, "Robot Token"), 1);
}

/// Biotech Specialist: sacrificing an artifact deals 2 damage to target
/// opponent.
#[test]
fn biotech_specialist_punishes_on_artifact_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOTECH_SPECIALIST])
        .permanent(P0, cards::token(&cards::token_ids::LANDER).unwrap())
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[FOREST])
        .build();
    let lander = s.find_on_battlefield_named(P0, "Lander Token").unwrap();
    let index = ability_index(&s, lander, "Search");
    let s = activate(&s, P0, lander, index, vec![], Payment::from_pool()).unwrap();
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Cosmogoyf: */1+*, counting the cards its controller owns in exile.
#[test]
fn cosmogoyf_counts_your_exiled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[COSMOGOYF])
        .exile(P0, &[BEAR_CUB, FOREST])
        .exile(P1, &[BEAR_CUB])
        .build();
    let goyf = s.find_on_battlefield(P0, &COSMOGOYF).unwrap();
    assert_eq!(s.power(goyf), Some(2));
    assert_eq!(s.toughness(goyf), Some(3));
}

/// Dyadrine: enters with a counter per mana spent; attacking, removing a
/// counter from each of two creatures draws a card and makes a Robot.
#[test]
fn dyadrine_enters_with_counters_and_trades_them_when_attacking() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 1)
        .hand(P0, &[DYADRINE_SYNTHESIS_AMALGAM])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DYADRINE_SYNTHESIS_AMALGAM,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let dyadrine = s
        .find_on_battlefield(P0, &DYADRINE_SYNTHESIS_AMALGAM)
        .unwrap();
    assert_eq!(plus(&s, dyadrine), 4, "four mana spent");
    assert_eq!(s.power(dyadrine), Some(4));

    let position = |bear_counters: u32| {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DYADRINE_SYNTHESIS_AMALGAM, BEAR_CUB])
            .counters(
                P0,
                &DYADRINE_SYNTHESIS_AMALGAM,
                CounterKind::PlusOnePlusOne,
                2,
            )
            .library(P0, &[FOREST, FOREST]);
        if bear_counters > 0 {
            sc = sc.counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, bear_counters);
        }
        sc.build()
    };
    let attacked = |s: &GameState| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        resolve_top(&attack(s, P0, &[bear], P1))
    };
    let s = attacked(&position(1));
    let yes = option(&s, P0, 1);
    let dyadrine = yes
        .find_on_battlefield(P0, &DYADRINE_SYNTHESIS_AMALGAM)
        .unwrap();
    let bear = yes.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(plus(&yes, dyadrine), 1);
    assert_eq!(plus(&yes, bear), 0);
    assert_eq!(yes.player(P0).hand.len(), 1);
    assert_eq!(named(&yes, P0, "Robot Token"), 1);
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 0);
    assert_eq!(named(&no, P0, "Robot Token"), 0);
    // With only one creature with a counter, it can't be done.
    let s = attacked(&position(0));
    assert!(s.pending.is_none(), "nothing asked: {:?}", s.pending);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Genemorph Imago: landfall makes target creature 3/3, or 6/6 with six
/// lands.
#[test]
fn genemorph_imago_sets_base_power_by_land_count() {
    let run = |lands: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[GENEMORPH_IMAGO, BEAR_CUB])
            .battlefield(P0, &vec![FOREST; lands])
            .hand(P0, &[ISLAND])
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = play_land(&s, P0, &ISLAND);
        let s = resolve_top(&targets(&s, vec![obj(bear)]));
        (s.power(bear), s.toughness(bear))
    };
    assert_eq!(run(4), (Some(3), Some(3)), "five lands");
    assert_eq!(run(5), (Some(6), Some(6)), "six lands");
}

/// Haliya: a +1/+1 counter on entering and attacking; creatures with
/// +1/+1 counters dealing combat damage to a player draw a card.
#[test]
fn haliya_counters_and_draws_on_combat_damage() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HALIYA_ASCENDANT_CADET])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HALIYA_ASCENDANT_CADET,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets(&s, vec![obj(bear)]));
    assert_eq!(plus(&s, bear), 1);

    let position = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HALIYA_ASCENDANT_CADET, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .build();
    let haliya = position
        .find_on_battlefield(P0, &HALIYA_ASCENDANT_CADET)
        .unwrap();
    let bear = position.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&position, P0, &[haliya], P1);
    let s = resolve_top(&targets(&s, vec![obj(haliya)]));
    assert_eq!(plus(&s, haliya), 1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "a creature with a counter hit");
    // A creature without counters dealing damage draws nothing.
    let s = attack(&position, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Infinite Guideline Station: tapped Robots per multicolored permanent on
/// entering; at 12+ it flies and draws per multicolored permanent when it
/// attacks.
#[test]
fn infinite_guideline_station_counts_multicolored_permanents() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[STATION_MONITOR, BEAR_CUB])
        .hand(P0, &[INFINITE_GUIDELINE_STATION])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INFINITE_GUIDELINE_STATION,
        vec![],
        Payment::from_pool(),
    )));
    let robots: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Robot Token")
        .collect();
    assert_eq!(robots.len(), 2, "the Station and the Monitor");
    assert!(robots.iter().all(|o| o.tapped));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INFINITE_GUIDELINE_STATION, STATION_MONITOR])
        .counters(
            P0,
            &INFINITE_GUIDELINE_STATION,
            mtg_engine::mechanics::station::charge(),
            12,
        )
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let station = s
        .find_on_battlefield(P0, &INFINITE_GUIDELINE_STATION)
        .unwrap();
    assert!(s.has_keyword(station, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[station], P1));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Interceptor Mechan: returns an artifact or creature card on entering;
/// void grows it at your end step.
#[test]
fn interceptor_mechan_returns_a_card_and_grows_with_void() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[INTERCEPTOR_MECHAN])
        .graveyard(P0, &[JEWELED_AMULET, FOREST])
        .build();
    let amulet = s.find_in_graveyard(P0, &JEWELED_AMULET).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTERCEPTOR_MECHAN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets(&s, vec![obj(amulet)]));
    assert!(s.find_in_hand(P0, &JEWELED_AMULET).is_some());

    let run = |void: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[INTERCEPTOR_MECHAN])
            .creature_died_this_turn(void)
            .build();
        let mechan = s.find_on_battlefield(P0, &INTERCEPTOR_MECHAN).unwrap();
        plus(&end_step(&s), mechan)
    };
    assert_eq!(run(true), 1);
    assert_eq!(run(false), 0);
}

/// Mm'menon: whenever an artifact you control enters, a +1/+1 counter on
/// target creature.
#[test]
fn mmmenon_counters_when_artifacts_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[MMMENON_UTHROS_EXILE, BEAR_CUB])
        .hand(P0, &[JEWELED_AMULET, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let land = play_land(&s, P0, &FOREST);
    assert!(
        land.stack.is_empty() && land.pending.is_none(),
        "not an artifact"
    );
    let s = resolve_top(&cast(&s, P0, &JEWELED_AMULET, vec![], Payment::from_pool()));
    let s = resolve_top(&targets(&s, vec![obj(bear)]));
    assert_eq!(plus(&s, bear), 1);
}

/// Mutinous Massacre: destroys the creatures of the chosen parity, then
/// steals, untaps and hastes the rest.
#[test]
fn mutinous_massacre_destroys_by_parity_and_steals_the_rest() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[MUTINOUS_MASSACRE])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUTINOUS_MASSACRE,
        vec![],
        Payment::from_pool(),
    ));
    // Odd: the Angel (5) dies; the Bears (2) survive.
    let odd = option(&s, P0, 0);
    assert!(odd.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let stolen = odd.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(stolen.len(), 2, "both Bears are P0's");
    for bear in stolen {
        assert!(!odd.object(bear).unwrap().tapped);
        assert!(odd.has_keyword(bear, Keyword::Haste));
    }
    // Even: the Bears die; the Angel is stolen.
    let even = option(&s, P0, 1);
    assert!(even.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(even.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let angel = even.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(!even.object(angel).unwrap().tapped);
    assert!(even.has_keyword(angel, Keyword::Haste));
}

/// Pinnacle Emissary: a Drone for each artifact spell you cast; warp
/// {U/R}.
#[test]
fn pinnacle_emissary_makes_drones_and_warps() {
    let s = Scenario::new()
        .battlefield(P0, &[PINNACLE_EMISSARY])
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[JEWELED_AMULET, BEAR_CUB])
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "not an artifact spell");
    let s = resolve_top(&s);
    let s = cast(&s, P0, &JEWELED_AMULET, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Drone Token"), 1);

    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[PINNACLE_EMISSARY])
        .build();
    let warp = Payment {
        alternative: Some(AlternativeCost::Warp),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &PINNACLE_EMISSARY, vec![], warp));
    assert!(s.find_on_battlefield(P0, &PINNACLE_EMISSARY).is_some());
}

/// Ragost: artifacts are Foods with a life-gain ability; {1}, {T},
/// sacrifice a Food deals 3 to each opponent; untaps at an end step after
/// you gained life.
#[test]
fn ragost_makes_foods_and_burns_with_them() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[RAGOST_DEFT_GASTRONAUT, JEWELED_AMULET, GRAFDIGGERS_CAGE],
        )
        .mana(P0, ManaType::Red, 3)
        .build();
    let amulet = s.find_on_battlefield(P0, &JEWELED_AMULET).unwrap();
    let cage = s.find_on_battlefield(P0, &GRAFDIGGERS_CAGE).unwrap();
    let ragost = s.find_on_battlefield(P0, &RAGOST_DEFT_GASTRONAUT).unwrap();
    assert!(
        s.characteristics(cage)
            .unwrap()
            .subtypes
            .iter()
            .any(|t| t == "Food")
    );
    let food = ability_index(&s, amulet, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, amulet, food, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &JEWELED_AMULET).is_some());
    let burn = ability_index(&s, ragost, "each opponent");
    let s = activate(
        &s,
        P0,
        ragost,
        burn,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(cage)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(ragost).unwrap().tapped);
    let s = end_step(&s);
    assert!(!s.object(ragost).unwrap().tapped, "gained life this turn");

    // Without life gained, it stays tapped.
    let s = Scenario::new()
        .battlefield_tapped(P0, &[RAGOST_DEFT_GASTRONAUT])
        .build();
    let ragost = s.find_on_battlefield(P0, &RAGOST_DEFT_GASTRONAUT).unwrap();
    let s = end_step(&s);
    assert!(s.object(ragost).unwrap().tapped);
}

/// Sami, Ship's Engineer: a tapped Robot at your end step with two tapped
/// creatures.
#[test]
fn sami_ships_engineer_makes_robots_with_two_tapped_creatures() {
    let run = |tapped: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SAMI_SHIPS_ENGINEER])
            .battlefield_tapped(P0, tapped)
            .build();
        let s = end_step(&s);
        s.permanents()
            .filter(|o| o.card.name == "Robot Token" && o.tapped)
            .count()
    };
    assert_eq!(run(&[BEAR_CUB, BEAR_CUB]), 1);
    assert_eq!(run(&[BEAR_CUB]), 0);
}

/// Sami, Wildcat Captain: double strike, vigilance; spells cost {1} less
/// per artifact you control.
#[test]
fn sami_wildcat_captain_gives_spells_affinity_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMI_WILDCAT_CAPTAIN, JEWELED_AMULET])
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[BEAR_CUB])
        .build();
    let sami = s.find_on_battlefield(P0, &SAMI_WILDCAT_CAPTAIN).unwrap();
    assert!(s.has_keyword(sami, Keyword::DoubleStrike));
    assert!(s.has_keyword(sami, Keyword::Vigilance));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "{{G}} paid for it"
    );
    let without = Scenario::new()
        .battlefield(P0, &[SAMI_WILDCAT_CAPTAIN])
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[BEAR_CUB])
        .build();
    assert!(try_cast(&without, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

/// Seedship Broodtender: mills three on entering; sacrificed at sorcery
/// speed, it returns a creature or Spacecraft card to the battlefield.
#[test]
fn seedship_broodtender_mills_and_reanimates() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[SEEDSHIP_BROODTENDER])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SEEDSHIP_BROODTENDER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1);

    let position = |step: Step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[SEEDSHIP_BROODTENDER])
            .graveyard(P0, &[SERRA_ANGEL, LUMEN_CLASS_FRIGATE, FOREST])
            .mana(P0, ManaType::Black, 3)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = position(Step::PrecombatMain);
    let tender = s.find_on_battlefield(P0, &SEEDSHIP_BROODTENDER).unwrap();
    let index = ability_index(&s, tender, "Return target");
    let run = |s: &GameState, card: &OracleId| {
        let target = s.find_in_graveyard(P0, card).unwrap();
        activate(
            s,
            P0,
            tender,
            index,
            vec![obj(target)],
            Payment::from_pool(),
        )
    };
    assert!(run(&s, &FOREST).is_err(), "not a creature or Spacecraft");
    let angel = resolve_top(&run(&s, &SERRA_ANGEL).unwrap());
    assert!(angel.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(angel.find_in_graveyard(P0, &SEEDSHIP_BROODTENDER).is_some());
    let ship = resolve_top(&run(&s, &LUMEN_CLASS_FRIGATE).unwrap());
    assert!(ship.find_on_battlefield(P0, &LUMEN_CLASS_FRIGATE).is_some());
    let combat = position(Step::BeginningOfCombat);
    assert!(run(&combat, &SERRA_ANGEL).is_err(), "only as a sorcery");
}

/// Singularity Rupture: destroys all creatures, then each target player
/// mills half their library, rounded down.
#[test]
fn singularity_rupture_wipes_and_mills_half() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 4])
        .hand(P0, &[SINGULARITY_RUPTURE, SINGULARITY_RUPTURE])
        .build();
    let both = resolve_top(&cast(
        &s,
        P0,
        &SINGULARITY_RUPTURE,
        vec![Target::Player(P0), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(both.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(both.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(both.player(P0).library.len(), 3, "5 / 2 = 2 milled");
    assert_eq!(both.player(P1).library.len(), 2);
    let one = resolve_top(&cast(
        &s,
        P0,
        &SINGULARITY_RUPTURE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(one.player(P0).library.len(), 5);
    assert_eq!(one.player(P1).library.len(), 2);
}

/// Space-Time Anomaly: target player mills cards equal to your life total.
#[test]
fn space_time_anomaly_mills_your_life_total() {
    let s = Scenario::new()
        .life(P0, 3)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .library(P1, &[FOREST; 5])
        .hand(P0, &[SPACE_TIME_ANOMALY])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPACE_TIME_ANOMALY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Station Monitor: a Drone when you cast your second spell each turn.
#[test]
fn station_monitor_makes_a_drone_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[STATION_MONITOR])
        .hand(P0, &[JEWELED_AMULET, JEWELED_AMULET])
        .build();
    let s = resolve_top(&cast(&s, P0, &JEWELED_AMULET, vec![], Payment::from_pool()));
    assert_eq!(named(&s, P0, "Drone Token"), 0, "first spell");
    let s = cast(&s, P0, &JEWELED_AMULET, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Drone Token"), 1);
}

/// Syr Vondam, Sunstar Exemplar: grows and gains life when another of your
/// creatures dies or is exiled; leaving with power 4 or more, destroys up
/// to one nonland permanent.
#[test]
fn syr_vondam_sunstar_exemplar_grows_and_avenges_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_VONDAM_SUNSTAR_EXEMPLAR, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[LIGHTNING_BOLT, WANDER_OFF])
        .build();
    let vondam = s
        .find_on_battlefield(P0, &SYR_VONDAM_SUNSTAR_EXEMPLAR)
        .unwrap();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears[0])],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus(&s, vondam), 1, "died");
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WANDER_OFF,
        vec![obj(bears[1])],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(plus(&s, vondam), 2, "exiled");
    assert_eq!(s.player(P0).life, 22);

    let exiled_with = |counters: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[SYR_VONDAM_SUNSTAR_EXEMPLAR])
            .counters(
                P0,
                &SYR_VONDAM_SUNSTAR_EXEMPLAR,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Black, 4)
            .hand(P0, &[WANDER_OFF])
            .build();
        let vondam = s
            .find_on_battlefield(P0, &SYR_VONDAM_SUNSTAR_EXEMPLAR)
            .unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &WANDER_OFF,
            vec![obj(vondam)],
            Payment::from_pool(),
        ));
        (s.clone(), angel)
    };
    let (s, angel) = exiled_with(2);
    let s = resolve_top(&targets(&s, vec![obj(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "power 4");
    let (s, _) = exiled_with(1);
    assert!(s.stack.is_empty() && s.pending.is_none(), "power 3");
}

/// Syr Vondam, the Lucent: entering or attacking, other creatures you
/// control get +1/+0 and deathtouch.
#[test]
fn syr_vondam_the_lucent_pumps_the_team() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SYR_VONDAM_THE_LUCENT])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SYR_VONDAM_THE_LUCENT,
        vec![],
        Payment::from_pool(),
    )));
    let vondam = s.find_on_battlefield(P0, &SYR_VONDAM_THE_LUCENT).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert_eq!(s.power(vondam), Some(4), "other creatures");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SYR_VONDAM_THE_LUCENT, BEAR_CUB])
        .build();
    let vondam = s.find_on_battlefield(P0, &SYR_VONDAM_THE_LUCENT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[vondam], P1));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
}

/// Tannuk, Memorial Ensign: landfall pings each opponent, and draws on the
/// second resolution each turn.
#[test]
fn tannuk_memorial_ensign_pings_and_draws_the_second_time() {
    let s = Scenario::new()
        .battlefield(P0, &[TANNUK_MEMORIAL_ENSIGN])
        .permanent(P0, cards::token(&cards::token_ids::LANDER).unwrap())
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN, ISLAND])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.player(P0).hand.is_empty(), "first time");
    let lander = s.find_on_battlefield_named(P0, "Lander Token").unwrap();
    let index = ability_index(&s, lander, "Search");
    let s = resolve_top(&activate(&s, P0, lander, index, vec![], Payment::from_pool()).unwrap());
    let mountain = s.player(P0).library[0];
    let s = choose(&s, P0, vec![mountain]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1, "second time: drew");
}
