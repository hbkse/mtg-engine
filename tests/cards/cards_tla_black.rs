//! Behaviour tests for the black Avatar: The Last Airbender (TLA) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 casts Lightning Bolt at `target`.
fn bolt_it(s: &GameState, target: ObjectId) -> GameState {
    cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    )
}

// ----- Azula Always Lies -----------------------------------------------------

/// Choose one or both: -1/-1 on the Savannah Lions (it dies), a +1/+1
/// counter on the Bear Cub.
#[test]
fn azula_always_lies_both_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[AZULA_ALWAYS_LIES])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand(P0, &AZULA_ALWAYS_LIES).unwrap();
    let cast_modes = |modes: Vec<usize>, targets: Vec<Target>| {
        resolve_top(
            &apply(
                &s,
                GameAction::cast(P0, card)
                    .targets(targets)
                    .modes(modes)
                    .payment(Payment::from_pool())
                    .build(),
                &ApplyFlags::NONE,
            )
            .unwrap(),
        )
    };
    let both = cast_modes(
        vec![0, 1],
        vec![Target::Object(lions), Target::Object(bear)],
    );
    assert!(both.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(plus_ones(&both, bear), 1);
    let one = cast_modes(vec![1], vec![Target::Object(bear)]);
    assert!(one.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(plus_ones(&one, bear), 1);
}

// ----- Azula, On the Hunt ----------------------------------------------------

/// Firebending 2 and "you lose 1 life and create a Clue token" as she
/// attacks.
#[test]
fn azula_on_the_hunt_attacks_for_a_clue() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AZULA_ON_THE_HUNT])
        .build();
    let azula = s.find_on_battlefield(P0, &AZULA_ON_THE_HUNT).unwrap();
    let s = settle(&attack(&s, P0, &[azula], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_some());
}

// ----- Beetle-Headed Merchants -----------------------------------------------

/// As it attacks: sacrifice another creature or artifact to draw a card and
/// put a +1/+1 counter on it; or decline.
#[test]
fn beetle_headed_merchants_may_sacrifice_as_they_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEETLE_HEADED_MERCHANTS, BEAR_CUB])
        .library(P0, &[SWAMP])
        .build();
    let merchants = s.find_on_battlefield(P0, &BEETLE_HEADED_MERCHANTS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[merchants], P1));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a sacrifice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![bear], "another creature or artifact");
    let declined = choose(&s, P0, vec![]);
    assert_eq!(plus_ones(&declined, merchants), 0);
    assert_eq!(declined.player(P0).hand.len(), 0);
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(plus_ones(&s, merchants), 1);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

// ----- Boiling Rock Rioter ---------------------------------------------------

/// "Tap an untapped Ally you control: Exile target card from a graveyard";
/// then, as it attacks, P0 may cast an Ally spell they own from among those
/// cards (paying for it): P1's Ally card isn't a choice.
#[test]
fn boiling_rock_rioter_casts_an_exiled_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[BOILING_ROCK_RIOTER, FOGGY_SWAMP_HUNTERS])
        .battlefield(P0, &[ISLAND, ISLAND])
        .graveyard(P0, &[FIRST_TIME_FLYER])
        .graveyard(P1, &[GEYSER_LEAPER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let rioter = s.find_on_battlefield(P0, &BOILING_ROCK_RIOTER).unwrap();
    let hunters = s.find_on_battlefield(P0, &FOGGY_SWAMP_HUNTERS).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, rioter, "Tap an untapped Ally");
    let tap = |ally| Payment {
        additional: vec![AdditionalCost::Tap(vec![ally])],
        ..Payment::default()
    };
    let flyer = s.find_in_graveyard(P0, &FIRST_TIME_FLYER).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rioter,
            index,
            vec![Target::Object(flyer)],
            tap(hunters),
        )
        .unwrap(),
    );
    assert!(s.object(hunters).unwrap().tapped);
    let leaper = s.find_in_graveyard(P1, &GEYSER_LEAPER).unwrap();
    // The Rioter can tap itself (it's an Ally) to exile P1's Ally card.
    let tapped_self = activate(
        &s,
        P0,
        rioter,
        index,
        vec![Target::Object(leaper)],
        tap(rioter),
    )
    .unwrap();
    assert!(tapped_self.object(rioter).unwrap().tapped);
    let s = resolve_top(&tapped_self);
    assert_eq!(s.exile.len(), 2);
    let flyer = exiled(&s, &FIRST_TIME_FLYER);
    // Next turn the Rioter attacks (untapped, and the cards still linked).
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[rioter], P1);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            })
        )
    });
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        unreachable!()
    };
    assert_eq!(candidates, vec![flyer], "only an Ally card P0 owns");
    let s = choose(&s, P0, vec![flyer]);
    let s = cast_from(&s, P0, flyer, vec![], Payment::tap(&islands)).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &FIRST_TIME_FLYER).is_some());
}

// ----- Buzzard-Wasp Colony ---------------------------------------------------

fn colony_enters() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BUZZARD_WASP_COLONY])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUZZARD_WASP_COLONY,
        vec![],
        Payment::from_pool(),
    ));
    (resolve_top(&s), bear)
}

/// As it enters, sacrificing an artifact or creature draws a card.
#[test]
fn buzzard_wasp_colony_sacrifices_to_draw() {
    let (s, bear) = colony_enters();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

#[test]
fn buzzard_wasp_colony_may_decline_the_sacrifice() {
    let (s, _) = colony_enters();
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Another creature P0 controls dies with counters: they move to the
/// Colony; without counters, nothing triggers.
#[test]
fn buzzard_wasp_colony_takes_the_counters_of_the_dead() {
    let position = |counters: u32| {
        Scenario::new()
            .battlefield(P0, &[BUZZARD_WASP_COLONY, SAVANNAH_LIONS])
            .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, counters)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = position(1);
    let colony = s.find_on_battlefield(P0, &BUZZARD_WASP_COLONY).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&bolt_it(&s, lions));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.stack.len(), 1, "the counters trigger");
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, colony), 1);

    let s = position(0);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&bolt_it(&s, lions));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.stack.is_empty(), "no counters, no trigger");
}

// ----- Callous Inspector -----------------------------------------------------

/// As it dies it deals 1 damage to its controller, who creates a Clue.
#[test]
fn callous_inspector_dies_into_a_clue() {
    let s = Scenario::new()
        .battlefield(P0, &[CALLOUS_INSPECTOR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let inspector = s.find_on_battlefield(P0, &CALLOUS_INSPECTOR).unwrap();
    assert!(s.has_keyword(inspector, Keyword::Menace));
    let s = settle(&bolt_it(&s, inspector));
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_some());
}

// ----- Canyon Crawler --------------------------------------------------------

/// Deathtouch; it enters and creates a Food.
#[test]
fn canyon_crawler_enters_with_a_food() {
    let s = Scenario::new()
        .hand(P0, &[CANYON_CRAWLER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = settle(&cast(&s, P0, &CANYON_CRAWLER, vec![], Payment::from_pool()));
    let crawler = s.find_on_battlefield(P0, &CANYON_CRAWLER).unwrap();
    assert!(s.has_keyword(crawler, Keyword::Deathtouch));
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// "Swampcycling {2}".
#[test]
fn canyon_crawler_swampcycles() {
    let s = Scenario::new()
        .hand(P0, &[CANYON_CRAWLER])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let crawler = s.find_in_hand(P0, &CANYON_CRAWLER).unwrap();
    let index = s
        .abilities_of(crawler)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, crawler, index, vec![], Payment::from_pool()).unwrap());
    let s = match s.pending {
        Some(_) => {
            let swamp = s
                .player(P0)
                .library
                .iter()
                .copied()
                .find(|id| s.object(*id).unwrap().card.name == "Swamp")
                .unwrap();
            choose(&s, P0, vec![swamp])
        }
        None => s,
    };
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &CANYON_CRAWLER).is_some());
}

// ----- Cat-Gator -------------------------------------------------------------

/// It enters and deals damage equal to the Swamps P0 controls to any
/// target; lifelink gains that much.
#[test]
fn cat_gator_deals_damage_per_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[CAT_GATOR])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &CAT_GATOR, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23, "lifelink");
}

// ----- Corrupt Court Official ------------------------------------------------

#[test]
fn corrupt_court_official_makes_an_opponent_discard() {
    let s = Scenario::new()
        .hand(P0, &[CORRUPT_COURT_OFFICIAL])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORRUPT_COURT_OFFICIAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

// ----- Dai Li Indoctrination -------------------------------------------------

/// First mode: P1 reveals, P0 picks a nonland permanent card to discard.
#[test]
fn dai_li_indoctrination_takes_a_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[DAI_LI_INDOCTRINATION])
        .hand(P1, &[BEAR_CUB, FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DAI_LI_INDOCTRINATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    assert_eq!(candidates, vec![bear], "no land, no instant");
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Second mode: earthbend 2.
#[test]
fn dai_li_indoctrination_earthbends() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[DAI_LI_INDOCTRINATION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DAI_LI_INDOCTRINATION,
        vec![Target::Object(swamp)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.power(swamp), Some(2));
    assert_eq!(plus_ones(&s, swamp), 2);
}

// ----- Day of Black Sun ------------------------------------------------------

/// X = 3: creatures with mana value 3 or less lose all abilities (the
/// indestructible Predator Ooze too) and are destroyed; the Serra Angel
/// (5) stays.
#[test]
fn day_of_black_sun_destroys_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PREDATOR_OOZE])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[DAY_OF_BLACK_SUN])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DAY_OF_BLACK_SUN,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &PREDATOR_OOZE).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying), "kept its abilities");
}

// ----- Deadly Precision ------------------------------------------------------

#[test]
fn deadly_precision_paying_four() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DEADLY_PRECISION])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADLY_PRECISION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn deadly_precision_sacrificing_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DEADLY_PRECISION])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADLY_PRECISION,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Epic Downfall ---------------------------------------------------------

#[test]
fn epic_downfall_exiles_mana_value_three_or_more() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[EPIC_DOWNFALL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EPIC_DOWNFALL,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 2"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EPIC_DOWNFALL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
}

// ----- Fatal Fissure ---------------------------------------------------------

/// When the chosen creature dies this turn, P0 earthbends 4.
#[test]
fn fatal_fissure_earthbends_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FATAL_FISSURE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FATAL_FISSURE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "nothing yet");
    let s = resolve_top(&bolt_it(&s, lions));
    let s = choose_targets(&s, P0, vec![Target::Object(swamp)]);
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, swamp), 4);
    assert_eq!(s.power(swamp), Some(4));
}

// ----- The Fire Nation Drill -------------------------------------------------

fn drill_enters() -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, SIEGE_WURM])
        .hand(P0, &[THE_FIRE_NATION_DRILL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_FIRE_NATION_DRILL,
        vec![],
        Payment::from_pool(),
    ));
    resolve_top(&s)
}

/// It enters, P0 taps it, and the reflexive trigger destroys a creature
/// with power 4 or less (the Siege Wurm, 5, can't be chosen).
#[test]
fn the_fire_nation_drill_taps_to_destroy() {
    let s = option(&drill_enters(), P0, 1);
    let drill = s.find_on_battlefield(P0, &THE_FIRE_NATION_DRILL).unwrap();
    assert!(s.object(drill).unwrap().tapped);
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(wurm)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Declining to tap it: no trigger.
#[test]
fn the_fire_nation_drill_may_stay_untapped() {
    let s = option(&drill_enters(), P0, 0);
    let drill = s.find_on_battlefield(P0, &THE_FIRE_NATION_DRILL).unwrap();
    assert!(!s.object(drill).unwrap().tapped);
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// {1}: permanents P1 controls lose hexproof and indestructible this turn.
#[test]
fn the_fire_nation_drill_strips_hexproof_and_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FIRE_NATION_DRILL])
        .battlefield(P1, &[GIGANTIC_BIG_BEAR, PREDATOR_OOZE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let drill = s.find_on_battlefield(P0, &THE_FIRE_NATION_DRILL).unwrap();
    let bear = s.find_on_battlefield(P1, &GIGANTIC_BIG_BEAR).unwrap();
    let ooze = s.find_on_battlefield(P1, &PREDATOR_OOZE).unwrap();
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    let index = ability_index(&s, drill, "lose hexproof");
    let s = resolve_top(&activate(&s, P0, drill, index, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(bear, Keyword::Hexproof));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(!s.has_keyword(ooze, Keyword::Indestructible));
}

// ----- Fire Nation Engineer --------------------------------------------------

/// Raid: at P0's end step, having attacked, a +1/+1 counter on another
/// creature or Vehicle P0 controls (here the Drill, a Vehicle that isn't a
/// creature).
#[test]
fn fire_nation_engineer_raid_counter() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .attacked_this_turn(true)
        .battlefield(P0, &[FIRE_NATION_ENGINEER, THE_FIRE_NATION_DRILL])
        .build();
    let engineer = s.find_on_battlefield(P0, &FIRE_NATION_ENGINEER).unwrap();
    let drill = s.find_on_battlefield(P0, &THE_FIRE_NATION_DRILL).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(engineer)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(drill)]));
    assert_eq!(plus_ones(&s, drill), 1);
}

#[test]
fn fire_nation_engineer_needs_an_attack() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[FIRE_NATION_ENGINEER, BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Fire Navy Trebuchet ---------------------------------------------------

/// Whenever P0 attacks: a Ballistic Boulder token enters tapped and
/// attacking, and is sacrificed at the next end step.
#[test]
fn fire_navy_trebuchet_hurls_a_boulder() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIRE_NAVY_TREBUCHET, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let boulder = s
        .find_on_battlefield_named(P0, "Ballistic Boulder")
        .unwrap();
    assert!(s.object(boulder).unwrap().tapped);
    assert!(s.has_keyword(boulder, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 16, "the Bear Cub and the Boulder");
    let s = settle(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Ballistic Boulder")
            .is_none()
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Foggy Swamp Hunters ---------------------------------------------------

/// Lifelink and menace only once P0 has drawn two cards this turn.
#[test]
fn foggy_swamp_hunters_need_two_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[FOGGY_SWAMP_HUNTERS])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[SWAMP, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let hunters = s.find_on_battlefield(P0, &FOGGY_SWAMP_HUNTERS).unwrap();
    assert!(!s.has_keyword(hunters, Keyword::Lifelink));
    assert!(!s.has_keyword(hunters, Keyword::Menace));
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert!(s.has_keyword(hunters, Keyword::Lifelink));
    assert!(s.has_keyword(hunters, Keyword::Menace));
}

// ----- Foggy Swamp Visions ---------------------------------------------------

/// Waterbend {2} (two creatures tapped): exile two creature cards from
/// graveyards, copy each as a token; the tokens are sacrificed at P0's next
/// end step.
#[test]
fn foggy_swamp_visions_copies_the_dead_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .graveyard(P1, &[SERRA_ANGEL])
        .hand(P0, &[FOGGY_SWAMP_VISIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let creatures: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = cast_x(
        &s,
        P0,
        &FOGGY_SWAMP_VISIONS,
        vec![Target::Object(lions), Target::Object(angel)],
        2,
        Payment {
            additional: vec![AdditionalCost::Waterbend(creatures.clone())],
            ..Payment::from_pool()
        },
    );
    assert!(creatures.iter().all(|id| s.object(*id).unwrap().tapped));
    let s = resolve_top(&s);
    exiled(&s, &SAVANNAH_LIONS);
    exiled(&s, &SERRA_ANGEL);
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(s.find_on_battlefield_named(P0, "Serra Angel").is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(tokens.iter().all(|t| s.object(*t).is_none()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Heartless Act ---------------------------------------------------------

/// First mode: destroy a creature with no counters; one with counters can't
/// be targeted.
#[test]
fn heartless_act_destroys_a_creature_without_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[HEARTLESS_ACT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &HEARTLESS_ACT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(angel)])
                .mode(0)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEARTLESS_ACT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Second mode: remove up to three counters.
#[test]
fn heartless_act_removes_three_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 4)
        .hand(P0, &[HEARTLESS_ACT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEARTLESS_ACT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::RemoveCounters { options, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a counter choice, got {:?}", s.pending);
    };
    let three = options
        .iter()
        .position(|o| o.iter().map(|(_, n)| n).sum::<u32>() == 3)
        .unwrap();
    assert!(
        options
            .iter()
            .all(|o| o.iter().map(|(_, n)| n).sum::<u32>() <= 3)
    );
    let s = option(&s, P0, three);
    assert_eq!(plus_ones(&s, angel), 1);
}

/// The Rise of Sozin: I destroys all creatures (as it's cast and enters).
#[test]
fn the_rise_of_sozin_destroys_all_creatures() {
    let s = Scenario::new()
        .hand(P0, &[THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN])
        .mana(P0, ManaType::Black, 6)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "chapter I");
    let s = resolve_top(&s);
    assert!(!s.permanents().any(|o| o.card.is_creature()));
}

/// The Rise of Sozin: II exiles up to four cards with the chosen name from
/// the opponent's graveyard, hand and library; III returns it transformed
/// into Fire Lord Sozin.
#[test]
fn the_rise_of_sozin_purges_a_name_then_transforms() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN])
        .graveyard(P1, &[BEAR_CUB, FOREST])
        .hand(P1, &[BEAR_CUB])
        .library(P1, &[BEAR_CUB, ISLAND])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = name(&s, P0, "Bear Cub");
    let bears: Vec<ObjectId> = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the search, got {other:?}"),
    };
    assert_eq!(bears.len(), 3);
    let s = choose(&s, P0, bears);
    let exiled_bears = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Bear Cub")
        .count();
    assert_eq!(exiled_bears, 3);

    // Chapter III, the next turn.
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN])
        .counters(
            P0,
            &THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN,
            CounterKind::lore(),
            1,
        )
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let sozin = s
        .find_on_battlefield(P0, &THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN)
        .unwrap();
    assert_eq!(face_name(&s, sozin), "Fire Lord Sozin");
    assert_eq!(s.power(sozin), Some(5));
}

/// Fire Lord Sozin: dealing combat damage to a player, pay {X} (here the
/// {R}{R}{R} its firebending made) to return creature cards with total
/// mana value X or less from that player's graveyard, not yours.
#[test]
fn fire_lord_sozin_steals_from_that_players_graveyard() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield_transformed(P0, &[THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .graveyard(P1, &[BEAR_CUB, SAVANNAH_LIONS, SIEGE_WURM])
        .build();
    let sozin = s
        .find_on_battlefield(P0, &THE_RISE_OF_SOZIN_FIRE_LORD_SOZIN)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[sozin], P1));
    assert_eq!(s.player(P0).mana_pool.total(), 3, "firebending 3");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let theirs = |c: &OracleId| s.find_in_graveyard(P1, c).unwrap();
    let mine = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let rejected = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(Target::Object).collect(),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(rejected(vec![mine]), "not your graveyard");
    assert!(rejected(vec![theirs(&SIEGE_WURM)]), "mana value 7 > 3");
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![
            Target::Object(theirs(&BEAR_CUB)),
            Target::Object(theirs(&SAVANNAH_LIONS)),
        ],
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// P0 casts Ruinous Waterbending ({1}{B}{B}, and {4} more if its waterbend
/// is paid, from the pool); P1 has two Bear Cubs, P0 a Siege Wurm.
fn ruinous(waterbend: bool) -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 5)
        .hand(P0, &[RUINOUS_WATERBENDING])
        .battlefield(P0, &[SIEGE_WURM])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let payment = Payment {
        additional: if waterbend {
            vec![AdditionalCost::OptionalCost]
        } else {
            vec![]
        },
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &RUINOUS_WATERBENDING, vec![], payment);
    let mut s = resolve_top(&s);
    // Each life-gain trigger resolves in turn.
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// All creatures get -2/-2; with the waterbend paid, each creature that
/// dies this turn gains P0 1 life (rule 603.7b: a delayed triggered ability
/// that triggers each time until the turn ends).
#[test]
fn ruinous_waterbending_with_its_waterbend_gains_life_per_death() {
    let s = ruinous(true);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    assert_eq!(s.power(wurm), Some(3), "5/5 gets -2/-2");
    assert_eq!(s.player(P0).life, 22, "two Bear Cubs died");
}

#[test]
fn ruinous_waterbending_without_its_waterbend_gains_nothing() {
    let s = ruinous(false);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).mana_pool.total(), 4, "the {{4}} wasn't paid");
}

/// The +1/+1 counters on `id`.
fn tla_black_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The permanents `player` controls named `name`.
fn tla_black_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Sacrifices P0's Clue tokens one by one ({2} each, from the pool),
/// drawing a card for each.
fn tla_black_crack_clues(s: &GameState) -> GameState {
    let mut s = s.clone();
    for clue in tla_black_named(&s, P0, "Clue Token") {
        let i = ability_index(&s, clue, "Draw a card");
        s = resolve_top(&activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap());
    }
    s
}

/// Hog-Monkey: at the beginning of combat on P0's turn, a creature P0
/// controls with a +1/+1 counter gains menace; one without can't be the
/// target.
#[test]
fn hog_monkey_gives_menace_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[HOG_MONKEY, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let hog = s.find_on_battlefield(P0, &HOG_MONKEY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(hog)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no +1/+1 counter"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Menace));
    assert!(!s.has_keyword(hog, Keyword::Menace));
}

/// Hog-Monkey's exhaust {5}: two +1/+1 counters, once.
#[test]
fn hog_monkey_exhausts_for_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HOG_MONKEY])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let hog = s.find_on_battlefield(P0, &HOG_MONKEY).unwrap();
    let i = ability_index(&s, hog, "Exhaust");
    let s = resolve_top(&activate(&s, P0, hog, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tla_black_counters(&s, hog), 2);
    assert_eq!(s.power(hog), Some(5));
    assert!(activate(&s, P0, hog, i, vec![], Payment::from_pool()).is_err());
}

/// Joo Dee: surveil 1, a token copy of Joo Dee, then P0 sacrifices an
/// artifact or creature (the Bear Cub here).
#[test]
fn joo_dee_copies_herself_then_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[JOO_DEE_ONE_OF_MANY, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 1)
        .build();
    let joo = s.find_on_battlefield(P0, &JOO_DEE_ONE_OF_MANY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, joo, "Surveil 1");
    let s = resolve_top(&activate(&s, P0, joo, i, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = choose(&s, P0, vec![bear]);
    assert_eq!(
        tla_black_named(&s, P0, "Joo Dee, One of Many").len(),
        2,
        "the copy"
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "the Island stayed on top");
}

/// June: can't be blocked once P0 has drawn two cards this turn;
/// otherwise she can.
fn june_can_be_blocked(draw_two: bool) -> bool {
    let s = Scenario::new()
        .battlefield(P0, &[JUNE_BOUNTY_HUNTER, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST, FOREST])
        .build();
    let june = s.find_on_battlefield(P0, &JUNE_BOUNTY_HUNTER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = if draw_two {
        resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands)))
    } else {
        s
    };
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[june], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: june,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

#[test]
fn june_cant_be_blocked_after_two_draws() {
    assert!(!june_can_be_blocked(true));
    assert!(june_can_be_blocked(false));
}

/// June: {1}, sacrifice another creature: a Clue, only during P0's turn.
#[test]
fn june_sacrifices_for_a_clue_during_her_turn() {
    let june_state = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[JUNE_BOUNTY_HUNTER, BEAR_CUB])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = june_state(P0);
    let june = s.find_on_battlefield(P0, &JUNE_BOUNTY_HUNTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, june, "Create a Clue");
    let sac = |target: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(target)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, june, i, vec![], sac(june)).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, june, i, vec![], sac(bear)).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(tla_black_named(&s, P0, "Clue Token").len(), 1);

    let s = june_state(P1);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(
        activate(&s, P0, june, i, vec![], sac(bear)).is_err(),
        "not during an opponent's turn"
    );
}

/// Koh: exiles a creature as it enters; paying 1 life chooses that card,
/// and Koh gains its activated abilities (Llanowar Elves' mana ability).
#[test]
fn koh_steals_the_face_of_what_it_exiled() {
    let s = Scenario::new()
        .hand(P0, &[KOH_THE_FACE_STEALER])
        .mana(P0, ManaType::Black, 6)
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KOH_THE_FACE_STEALER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elves)]));
    let exiled_elves = exiled(&s, &LLANOWAR_ELVES);
    let koh = s.find_on_battlefield(P0, &KOH_THE_FACE_STEALER).unwrap();
    let mana = Ability::tap_for_mana(ManaType::Green);
    assert!(!s.characteristics(koh).unwrap().abilities.contains(&mana));
    let i = ability_index(&s, koh, "Pay 1 life");
    let mut s = resolve_top(&activate(&s, P0, koh, i, vec![], Payment::default()).unwrap());
    if let Some(Decision::EffectChoice { .. }) = s.pending {
        s = choose(&s, P0, vec![exiled_elves]);
    }
    assert_eq!(s.player(P0).life, 19);
    assert!(s.characteristics(koh).unwrap().abilities.contains(&mana));
}

/// Koh: whenever another nontoken creature dies, P0 may exile it.
#[test]
fn koh_may_exile_a_creature_that_dies() {
    let bolt_the_bear = |exile: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[KOH_THE_FACE_STEALER])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        assert_eq!(s.stack.len(), 1, "Koh's trigger");
        option(&resolve_top(&s), P0, usize::from(exile))
    };
    let s = bolt_the_bear(true);
    assert_eq!(exiled(&s, &BEAR_CUB), s.exile[0]);
    let s = bolt_the_bear(false);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Lo and Li: search for a Lesson or Noble card (not a Bear); Noble
/// creatures P0 controls have lifelink.
#[test]
fn lo_and_li_tutor_a_lesson_or_noble() {
    let s = Scenario::new()
        .hand(P0, &[LO_AND_LI_TWIN_TUTORS])
        .mana(P0, ManaType::Black, 5)
        .library(P0, &[BEAR_CUB, AIRBENDING_LESSON, MAI_SCORNFUL_STRIKER])
        .battlefield(P0, &[MAI_SCORNFUL_STRIKER, BEAR_CUB])
        .build();
    let mai = s.find_on_battlefield(P0, &MAI_SCORNFUL_STRIKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LO_AND_LI_TWIN_TUTORS,
        vec![],
        Payment::from_pool(),
    )));
    let candidates: Vec<ObjectId> = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2, "the Lesson and the Noble");
    let lesson = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Airbending Lesson")
        .unwrap();
    let s = choose(&s, P0, vec![lesson]);
    assert!(s.find_in_hand(P0, &AIRBENDING_LESSON).is_some());
    assert!(s.has_keyword(mai, Keyword::Lifelink));
    assert!(!s.has_keyword(bear, Keyword::Lifelink));
}

/// Lo and Li: Lesson spells P0 controls have lifelink (Ozai's Cruelty's
/// 2 damage gains P0 2 life); Ozai's Cruelty makes the player discard two.
#[test]
fn lo_and_li_give_lesson_spells_lifelink() {
    let cruelty = |with_twins: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[OZAIS_CRUELTY])
            .hand(P1, &[FOREST, ISLAND, BEAR_CUB])
            .mana(P0, ManaType::Black, 3);
        if with_twins {
            sc = sc.battlefield(P0, &[LO_AND_LI_TWIN_TUTORS]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OZAIS_CRUELTY,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let hand = s.player(P1).hand.clone();
        choose(&s, P1, vec![hand[0], hand[1]])
    };
    let s = cruelty(true);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22, "lifelink");
    assert_eq!(s.player(P1).hand.len(), 1, "discarded two");
    let s = cruelty(false);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Mai: whoever casts a noncreature spell loses 2 life; creature spells
/// don't trigger her.
#[test]
fn mai_punishes_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MAI_SCORNFUL_STRIKER])
        .hand(P0, &[OPT, BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let mai = s.find_on_battlefield(P0, &MAI_SCORNFUL_STRIKER).unwrap();
    assert!(s.has_keyword(mai, Keyword::FirstStrike));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    let s = keep_all(&resolve_top(&s));
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a creature spell");

    // An opponent's spell: they lose the life.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MAI_SCORNFUL_STRIKER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
}

/// Merchant of Many Hats: {2}{B} returns it from the graveyard to hand.
#[test]
fn merchant_of_many_hats_returns_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[MERCHANT_OF_MANY_HATS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let merchant = s.find_in_graveyard(P0, &MERCHANT_OF_MANY_HATS).unwrap();
    let i = ability_index(&s, merchant, "Return this card");
    let s = resolve_top(&activate(&s, P0, merchant, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &MERCHANT_OF_MANY_HATS).is_some());
}

/// Northern Air Temple: entering, drain X for the Shrines P0 controls
/// (itself and Southern Air Temple: 2); another Shrine entering drains 1.
#[test]
fn northern_air_temple_drains_per_shrine() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUTHERN_AIR_TEMPLE])
        .hand(P0, &[NORTHERN_AIR_TEMPLE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &NORTHERN_AIR_TEMPLE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);

    let s = Scenario::new()
        .battlefield(P0, &[NORTHERN_AIR_TEMPLE])
        .hand(P0, &[SOUTHERN_AIR_TEMPLE])
        .mana(P0, ManaType::White, 4)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &SOUTHERN_AIR_TEMPLE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2, "both temples trigger");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Obsessive Pursuit: entering, P0 loses 1 life and makes a Clue; again
/// at the beginning of P0's upkeep.
#[test]
fn obsessive_pursuit_makes_clues() {
    let s = Scenario::new()
        .hand(P0, &[OBSESSIVE_PURSUIT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &OBSESSIVE_PURSUIT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(tla_black_named(&s, P0, "Clue Token").len(), 1);

    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .battlefield(P0, &[OBSESSIVE_PURSUIT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(tla_black_named(&s, P0, "Clue Token").len(), 1);
}

/// Obsessive Pursuit: whenever P0 attacks, X +1/+1 counters on target
/// attacking creature, X the permanents P0 sacrificed this turn; with X
/// three or more it also gains lifelink.
fn obsessive_pursuit_attack(clues: usize) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .battlefield(P0, &[OBSESSIVE_PURSUIT, BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Colorless, 2 * clues as u32);
    for _ in 0..clues {
        sc = sc.permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap());
    }
    let s = sc.build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = tla_black_crack_clues(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    (s, bear)
}

#[test]
fn obsessive_pursuit_grows_an_attacker_per_sacrifice() {
    let (s, bear) = obsessive_pursuit_attack(3);
    assert_eq!(tla_black_counters(&s, bear), 3);
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    let (s, bear) = obsessive_pursuit_attack(1);
    assert_eq!(tla_black_counters(&s, bear), 1);
    assert!(!s.has_keyword(bear, Keyword::Lifelink));
}

/// Phoenix Fleet Airship: at P0's end step, if P0 sacrificed a permanent
/// this turn, a token copy of it; none otherwise.
#[test]
fn phoenix_fleet_airship_copies_itself_after_a_sacrifice() {
    let end_step = |sacrifice: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[PHOENIX_FLEET_AIRSHIP])
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Colorless, 2);
        if sacrifice {
            sc = sc.permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap());
        }
        let s = tla_black_crack_clues(&sc.build());
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    let s = end_step(true);
    assert_eq!(tla_black_named(&s, P0, "Phoenix Fleet Airship").len(), 2);
    let s = end_step(false);
    assert_eq!(tla_black_named(&s, P0, "Phoenix Fleet Airship").len(), 1);
}

/// Phoenix Fleet Airship: an artifact creature (a 4/4 flier) only while
/// P0 controls eight of them.
#[test]
fn phoenix_fleet_airships_fly_as_a_fleet_of_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[PHOENIX_FLEET_AIRSHIP; 8])
        .build();
    let ship = s.find_on_battlefield(P0, &PHOENIX_FLEET_AIRSHIP).unwrap();
    assert!(s.is_creature(ship));
    assert!(
        s.characteristics(ship)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert_eq!(s.power(ship), Some(4));
    let s = Scenario::new()
        .battlefield(P0, &[PHOENIX_FLEET_AIRSHIP; 7])
        .build();
    let ship = s.find_on_battlefield(P0, &PHOENIX_FLEET_AIRSHIP).unwrap();
    assert!(!s.is_creature(ship));
}

/// Pirate Peddlers: a +1/+1 counter whenever P0 sacrifices another
/// permanent.
#[test]
fn pirate_peddlers_grow_on_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[PIRATE_PEDDLERS])
        .permanent(P0, cards::token(&cards::token_ids::CLUE).unwrap())
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let peddlers = s.find_on_battlefield(P0, &PIRATE_PEDDLERS).unwrap();
    assert!(s.has_keyword(peddlers, Keyword::Deathtouch));
    let clue = tla_black_named(&s, P0, "Clue Token")[0];
    let i = ability_index(&s, clue, "Draw a card");
    let s = activate(&s, P0, clue, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the Clue's ability and the trigger");
    let s = resolve_top(&s);
    assert_eq!(tla_black_counters(&s, peddlers), 1);
}

/// Raven Eagle: entering, it exiles a card from a graveyard, with a Clue
/// only for a creature card.
#[test]
fn raven_eagle_exiles_a_graveyard_card() {
    let eagle_exiles = |card: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[RAVEN_EAGLE])
            .graveyard(P1, std::slice::from_ref(&card))
            .mana(P0, ManaType::Black, 3)
            .build();
        let target = s.find_in_graveyard(P1, &card).unwrap();
        let s = resolve_top(&cast(&s, P0, &RAVEN_EAGLE, vec![], Payment::from_pool()));
        resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]))
    };
    let s = eagle_exiles(BEAR_CUB);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert_eq!(tla_black_named(&s, P0, "Clue Token").len(), 1);
    let s = eagle_exiles(FOREST);
    assert!(s.find_in_graveyard(P1, &FOREST).is_none());
    assert!(tla_black_named(&s, P0, "Clue Token").is_empty());
}

/// Raven Eagle: attacking, it exiles too; P0's second draw drains 1.
#[test]
fn raven_eagle_attacks_and_drains_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVEN_EAGLE, ISLAND, ISLAND, ISLAND])
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST, FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let eagle = s.find_on_battlefield(P0, &RAVEN_EAGLE).unwrap();
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[eagle], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert_eq!(tla_black_named(&s, P0, "Clue Token").len(), 1);
}

/// Sold Out: exiles the creature, with a Clue if it was dealt damage this
/// turn.
#[test]
fn sold_out_exiles_and_clues_a_damaged_creature() {
    let sold_out = |bolt_first: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[SIEGE_WURM])
            .hand(P0, &[LIGHTNING_BOLT, SOLD_OUT])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Black, 4)
            .build();
        let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
        let s = if bolt_first {
            resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Object(wurm)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        resolve_top(&cast(
            &s,
            P0,
            &SOLD_OUT,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        ))
    };
    let s = sold_out(true);
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_none());
    assert_eq!(exiled(&s, &SIEGE_WURM), s.exile[0]);
    assert_eq!(tla_black_named(&s, P0, "Clue Token").len(), 1);
    let s = sold_out(false);
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_none());
    assert!(tla_black_named(&s, P0, "Clue Token").is_empty());
}

/// Swampsnare Trap: {1} less aimed at a flier (castable with {1}{B} on
/// Serra Angel, not on a Bear Cub); enchanted creature gets -5/-3.
#[test]
fn swampsnare_trap_is_cheaper_on_a_flier() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[SWAMPSNARE_TRAP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SWAMPSNARE_TRAP,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "full price for a Bear Cub"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWAMPSNARE_TRAP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(-1), Some(1)));
}

/// Tundra Tank: entering, a creature P0 controls gains indestructible;
/// crewed, it attacks and firebends {R}.
#[test]
fn tundra_tank_protects_then_firebends() {
    let s = Scenario::new()
        .hand(P0, &[TUNDRA_TANK])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &TUNDRA_TANK, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Indestructible));

    let s = Scenario::new()
        .battlefield(P0, &[TUNDRA_TANK, BEAR_CUB])
        .build();
    let tank = s.find_on_battlefield(P0, &TUNDRA_TANK).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.is_creature(tank));
    let crew = s
        .abilities_of(tank)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.costs.contains(&Cost::Crew(1))))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tank,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(tank), Some(4));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[tank], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Wolfbat: on P0's second draw, paying {B} returns it from the
/// graveyard with a finality counter; declining leaves it there.
#[test]
fn wolfbat_returns_on_the_second_draw() {
    let second_draw = |pay_b: bool| {
        let s = Scenario::new()
            .graveyard(P0, &[WOLFBAT])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .hand(P0, &[QUICK_STUDY])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Black, 1)
            .build();
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands)));
        assert_eq!(s.stack.len(), 1, "Wolfbat's trigger");
        let s = resolve_top(&s);
        pay(&s, P0, pay_b.then(Payment::from_pool))
    };
    let s = second_draw(true);
    let bat = s.find_on_battlefield(P0, &WOLFBAT).unwrap();
    assert_eq!(s.object(bat).unwrap().counter(&CounterKind::finality()), 1);
    assert!(s.has_keyword(bat, Keyword::Flying));
    let s = second_draw(false);
    assert!(s.find_in_graveyard(P0, &WOLFBAT).is_some());
}

/// Zuko's Conviction: a creature card back to hand; kicked, onto the
/// battlefield tapped instead.
#[test]
fn zukos_conviction_returns_a_creature_card() {
    let conviction = |kick: bool| {
        let s = Scenario::new()
            .graveyard(P0, &[BEAR_CUB])
            .hand(P0, &[ZUKOS_CONVICTION])
            .mana(P0, ManaType::Black, 5)
            .build();
        let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
        let payment = if kick {
            Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            }
        } else {
            Payment::from_pool()
        };
        resolve_top(&cast(
            &s,
            P0,
            &ZUKOS_CONVICTION,
            vec![Target::Object(bear)],
            payment,
        ))
    };
    let s = conviction(false);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let s = conviction(true);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.object(bear).unwrap().tapped);
}
