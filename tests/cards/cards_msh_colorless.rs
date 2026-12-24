//! Behaviour tests for the colorless Marvel Super Heroes (MSH) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The index of the object's first mana ability.
fn mana_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("a mana ability")
}

/// The index of the object's crew ability.
fn crew_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.text.as_deref().is_some_and(|t| t.starts_with("Crew"))))
        .unwrap_or_else(|| ability_index(s, id, "Crew"))
}

/// Resolves the whole stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn named(s: &GameState, id: ObjectId, counter: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(counter.into()))
}

#[test]
fn aim_synthoids_surveils_two_as_they_enter() {
    let s = Scenario::new()
        .hand(P0, &[A_I_M_SYNTHOIDS])
        .library(P0, &[ISLAND, PLAINS, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &A_I_M_SYNTHOIDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ),
        "expected a surveil, got {:?}",
        s.pending
    );
    let island = s.player(P0).library[0];
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    let synthoids = s.find_on_battlefield(P0, &A_I_M_SYNTHOIDS).unwrap();
    assert!(s.is_creature(synthoids));
}

/// Arc Reactor: improvise pays part of its cost, it enters tapped, and
/// taps for {C}{C}{C}.
#[test]
fn arc_reactor_is_improvised_enters_tapped_and_makes_three() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .hand(P0, &[ARC_REACTOR])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let spheres = s.find_all_on_battlefield(P0, &CHROMATIC_SPHERE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARC_REACTOR,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Improvise(spheres.clone())],
            ..Payment::default()
        },
    ));
    let reactor = s.find_on_battlefield(P0, &ARC_REACTOR).unwrap();
    assert!(s.object(reactor).unwrap().tapped, "enters tapped");
    assert!(spheres.iter().all(|id| s.object(*id).unwrap().tapped));

    let s = Scenario::new().battlefield(P0, &[ARC_REACTOR]).build();
    let reactor = s.find_on_battlefield(P0, &ARC_REACTOR).unwrap();
    let i = mana_index(&s, reactor);
    let s = activate(&s, P0, reactor, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

/// Captain America's Shield: +0/+8 and vigilance for the equipped
/// creature, which taps a creature of the defending player as it attacks;
/// the Shield itself is indestructible.
#[test]
fn captain_americas_shield_guards_and_taps_a_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CAPTAIN_AMERICAS_SHIELD, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let shield = s.find_on_battlefield(P0, &CAPTAIN_AMERICAS_SHIELD).unwrap();
    assert_eq!(s.toughness(bear), Some(10));
    assert_eq!(s.power(bear), Some(2));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(s.has_keyword(shield, Keyword::Indestructible));
    let s = attack(&s, P0, &[bear], P1);
    assert!(!s.object(bear).unwrap().tapped, "vigilance");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
}

/// Cosmic Cube with P0 attacking with a 2-power Bear Cub: the top six
/// cards are looked at; a spell of mana value 2 or less may be cast free.
fn cosmic_cube_attack() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COSMIC_CUBE, BEAR_CUB])
        .library(
            P0,
            &[
                CANCEL, ISLAND, OPT, FOREST, BEAR_CUB, PLAINS, MOUNTAIN, SWAMP,
            ],
        )
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    resolve_top(&s)
}

#[test]
fn cosmic_cube_casts_a_small_spell_from_the_top_six() {
    let s = cosmic_cube_attack();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let library = s.player(P0).library.clone();
    let opt = library[2];
    let bear_card = library[4];
    // Rule 601.3: only cards that could be cast as a spell with mana value
    // 2 or less: Opt and Bear Cub, not Cancel (3) or the lands.
    assert_eq!(candidates.len(), 2, "Opt and Bear Cub");
    assert!(candidates.contains(&opt) && candidates.contains(&bear_card));
    let s = choose(&s, P0, vec![opt]);
    let s = cast_from(&s, P0, opt, vec![], free()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 7);
    let top = s.object(library[0]).unwrap();
    assert_eq!(
        top.card.name, "Mountain",
        "the other five went to the bottom"
    );
    let top_spell = s.object(spell_at(&s, s.stack.len() - 1)).unwrap();
    assert_eq!(top_spell.card.name, "Opt");
}

/// Cosmic Cube: "cast a spell ... with mana value less than or equal to the
/// greatest power among attacking creatures you control": the spell's mana
/// value, not the card's (rules 601.3, 716.3). Bonecrusher Giant (3) can't
/// be cast with a 2-power attacker, but its Adventure Stomp (2) can.
#[test]
fn cosmic_cube_judges_the_spell_not_the_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COSMIC_CUBE, BEAR_CUB])
        .library(
            P0,
            &[
                BONECRUSHER_GIANT_STOMP,
                ISLAND,
                FOREST,
                PLAINS,
                MOUNTAIN,
                SWAMP,
                ISLAND,
            ],
        )
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let giant = s.player(P0).library[0];
    // The only candidate: offered to be cast at once.
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) if card == giant
        ),
        "{:?}",
        s.pending
    );
    assert!(
        cast_from(&s, P0, giant, vec![], free()).is_err(),
        "the creature spell's mana value is 3"
    );
    let s = cast_adventure(&s, P0, giant, vec![Target::Player(P1)], free()).unwrap();
    let top = s.object(spell_at(&s, s.stack.len() - 1)).unwrap();
    assert_eq!(top.card.name, "Stomp");
}

#[test]
fn cosmic_cube_puts_all_six_on_the_bottom_if_nothing_is_cast() {
    let s = cosmic_cube_attack();
    let s = choose(&s, P0, vec![]);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 8);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Mountain");
    assert_eq!(s.object(library[1]).unwrap().card.name, "Swamp");
}

#[test]
fn cosmic_cube_has_ward_two() {
    let s = Scenario::new().battlefield(P0, &[COSMIC_CUBE]).build();
    let cube = s.find_on_battlefield(P0, &COSMIC_CUBE).unwrap();
    assert!(
        s.abilities_of(cube)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|x| x.starts_with("Ward {2}")))),
        "ward {{2}}"
    );
}

/// Dependable Quinjet: taps for any color; crew 4 makes it a 3/3 flying
/// artifact creature.
#[test]
fn dependable_quinjet_makes_mana_and_is_crewed_by_four_power() {
    let s = Scenario::new()
        .battlefield(P0, &[DEPENDABLE_QUINJET, BEAR_CUB, SERRA_ANGEL])
        .build();
    let jet = s.find_on_battlefield(P0, &DEPENDABLE_QUINJET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let m = mana_index(&s, jet);
    let red = activate_for_mana(&s, P0, jet, m, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.total(), 1);

    assert!(!s.is_creature(jet));
    let crew = crew_index(&s, jet);
    let with = |ids: Vec<ObjectId>| {
        let mut payment = Payment::from_pool();
        payment.additional = vec![AdditionalCost::Tap(ids)];
        payment
    };
    assert!(
        activate(&s, P0, jet, crew, vec![], with(vec![bear])).is_err(),
        "power 2 is not enough"
    );
    let s = resolve_top(&activate(&s, P0, jet, crew, vec![], with(vec![angel])).unwrap());
    assert!(s.is_creature(jet));
    assert_eq!(s.power(jet), Some(3));
    assert!(s.has_keyword(jet, Keyword::Flying));
}

/// H.E.R.B.I.E.: draw, then may put a land from hand onto the battlefield
/// tapped.
#[test]
fn herbie_draws_then_puts_a_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[H_E_R_B_I_E_SCOUT_UNIT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &H_E_R_B_I_E_SCOUT_UNIT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).expect("drew the Forest");
    let put = choose(&s, P0, vec![forest]);
    let land = put.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(put.object(land).unwrap().tapped);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    let herbie = declined
        .find_on_battlefield(P0, &H_E_R_B_I_E_SCOUT_UNIT)
        .unwrap();
    assert!(declined.has_keyword(herbie, Keyword::Flying));
}

/// Iron Man Armor attaches itself to a creature you control as it enters:
/// +2/+1 and flying.
#[test]
fn iron_man_armor_suits_up_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[IRON_MAN_ARMOR])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &IRON_MAN_ARMOR, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let armor = s.find_on_battlefield(P0, &IRON_MAN_ARMOR).unwrap();
    assert_eq!(s.object(armor).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Iron Man Armor's {2}: it becomes a Construct Hero artifact creature,
/// +1/+1 for each artifact you control, keeping its other types; a second
/// activation while it's a creature does nothing.
#[test]
fn iron_man_armor_becomes_a_construct_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_ARMOR, CHROMATIC_SPHERE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let armor = s.find_on_battlefield(P0, &IRON_MAN_ARMOR).unwrap();
    let i = ability_index(&s, armor, "{2}: If this Equipment");
    let s = resolve_top(&activate(&s, P0, armor, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.is_creature(armor));
    assert_eq!(s.power(armor), Some(2), "two artifacts");
    assert_eq!(s.toughness(armor), Some(2));
    assert!(s.has_keyword(armor, Keyword::Flying));
    let c = s.characteristics(armor).unwrap();
    assert!(c.subtypes.iter().any(|t| t == "Construct"));
    assert!(c.subtypes.iter().any(|t| t == "Hero"));
    assert!(
        c.subtypes.iter().any(|t| t == "Equipment"),
        "keeps its types"
    );
    let again = resolve_top(&activate(&s, P0, armor, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(again.power(armor), Some(2));
    // It ends at end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.is_creature(armor));
}

#[test]
fn shield_helicarrier_brings_two_soldiers_and_needs_crew_six() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[S_H_I_E_L_D_HELICARRIER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &S_H_I_E_L_D_HELICARRIER,
        vec![],
        Payment::from_pool(),
    ));
    let soldiers = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Soldier Token")
        .count();
    assert_eq!(soldiers, 2);
    let carrier = s.find_on_battlefield(P0, &S_H_I_E_L_D_HELICARRIER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let crew = crew_index(&s, carrier);
    let with = |ids: Vec<ObjectId>| {
        let mut payment = Payment::from_pool();
        payment.additional = vec![AdditionalCost::Tap(ids)];
        payment
    };
    assert!(activate(&s, P0, carrier, crew, vec![], with(vec![angel])).is_err());
    let s = resolve_top(&activate(&s, P0, carrier, crew, vec![], with(vec![angel, bear])).unwrap());
    assert!(s.is_creature(carrier));
    assert_eq!(s.power(carrier), Some(4));
    assert_eq!(s.toughness(carrier), Some(5));
    assert!(s.has_keyword(carrier, Keyword::Flying));
}

/// Super-Adaptoid's power counts the legendary creatures you control.
#[test]
fn super_adaptoid_power_counts_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SUPER_ADAPTOID, BEAR_CUB, THOR_ODINSON])
        .battlefield(P1, &[THOR_ODINSON])
        .build();
    let adaptoid = s.find_on_battlefield(P0, &SUPER_ADAPTOID).unwrap();
    assert_eq!(s.power(adaptoid), Some(2), "itself and Thor");
    assert_eq!(s.toughness(adaptoid), Some(2));
}

/// Entering, it copies the keywords the target has and it doesn't as
/// keyword counters.
#[test]
fn super_adaptoid_adapts_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[VAMPIRE_NIGHTHAWK])
        .hand(P0, &[SUPER_ADAPTOID])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hawk = s.find_on_battlefield(P1, &VAMPIRE_NIGHTHAWK).unwrap();
    let s = resolve_top(&cast(&s, P0, &SUPER_ADAPTOID, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(hawk)]));
    let adaptoid = s.find_on_battlefield(P0, &SUPER_ADAPTOID).unwrap();
    for k in ["flying", "deathtouch", "lifelink"] {
        assert_eq!(named(&s, adaptoid, k), 1, "{k}");
    }
    assert_eq!(named(&s, adaptoid, "vigilance"), 0);
    assert!(s.has_keyword(adaptoid, Keyword::Flying));
    assert!(s.has_keyword(adaptoid, Keyword::Deathtouch));
}

/// Attacking, it skips a keyword it already has.
#[test]
fn super_adaptoid_adapts_as_it_attacks_skipping_keywords_it_has() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUPER_ADAPTOID])
        .counters(P0, &SUPER_ADAPTOID, CounterKind::Named("flying".into()), 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let adaptoid = s.find_on_battlefield(P0, &SUPER_ADAPTOID).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[adaptoid], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(named(&s, adaptoid, "flying"), 1, "already had flying");
    assert_eq!(named(&s, adaptoid, "vigilance"), 1);
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn permanents_named(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- The Ten Rings ----------------------------------------------------------

/// "Your maximum hand size is ten."
#[test]
fn the_ten_rings_sets_maximum_hand_size() {
    let s = Scenario::new().battlefield(P0, &[THE_TEN_RINGS]).build();
    assert_eq!(s.max_hand_size(P0), Some(10));
    assert_eq!(s.max_hand_size(P1), Some(7));
}

/// At your end step with fewer than ten cards, draw up to ten.
#[test]
fn the_ten_rings_refills_to_ten() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[THE_TEN_RINGS])
        .hand(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 10, "drew the difference, 3");
    assert_eq!(s.player(P0).library.len(), 2);
}

/// With ten cards in hand, nothing triggers.
#[test]
fn the_ten_rings_does_nothing_with_a_full_hand() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[THE_TEN_RINGS])
        .hand(P0, &[FOREST; 10])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 || !s.stack.is_empty());
    assert!(s.stack.is_empty(), "no trigger");
    assert_eq!(s.player(P0).hand.len(), 10);
}

// ----- Ultron, Artificial Malevolence -----------------------------------------

/// Paying {2}: a token copy of a noncreature artifact, which becomes a 2/2
/// Robot Villain creature in addition to its other types.
#[test]
fn ultron_copies_a_noncreature_artifact_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ULTRON_ARTIFICIAL_MALEVOLENCE])
        .hand(P0, &[VIBRANIUM_ENERGY_DAGGERS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIBRANIUM_ENERGY_DAGGERS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "Ultron triggers");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let daggers = permanents_named(&s, "Vibranium Energy Daggers");
    assert_eq!(daggers.len(), 2, "the card and its token copy");
    let token = *daggers
        .iter()
        .find(|&&id| s.object(id).unwrap().card.is_token)
        .expect("a token");
    let c = s.characteristics(token).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.types.contains(&CardType::Creature));
    for sub in ["Equipment", "Robot", "Villain"] {
        assert!(
            c.subtypes.iter().any(|t| t == sub),
            "{sub}: {:?}",
            c.subtypes
        );
    }
    assert_eq!(s.power(token), Some(2));
    assert_eq!(s.toughness(token), Some(2));
    assert!(s.has_keyword(token, Keyword::Indestructible), "a copy");
    assert!(
        s.stack.is_empty(),
        "the token entering doesn't trigger Ultron"
    );
}

/// A creature artifact's copy stays as it is; declining makes nothing.
#[test]
fn ultron_copies_an_artifact_creature_unchanged_or_not_at_all() {
    let s = Scenario::new()
        .battlefield(P0, &[ULTRON_ARTIFICIAL_MALEVOLENCE])
        .hand(P0, &[ULTRON_DRONE])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &ULTRON_DRONE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(permanents_named(&declined, "Ultron Drone").len(), 1);

    let s = pay(&s, P0, Some(Payment::from_pool()));
    let drones = permanents_named(&s, "Ultron Drone");
    assert_eq!(drones.len(), 2);
    for d in drones {
        assert_eq!(s.power(d), Some(2));
        assert_eq!(s.toughness(d), Some(3), "not made 2/2");
    }
}

/// Another player's artifact doesn't trigger it.
#[test]
fn ultron_ignores_opponents_artifacts() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ULTRON_ARTIFICIAL_MALEVOLENCE])
        .hand(P1, &[VIBRANIUM_ENERGY_DAGGERS])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &VIBRANIUM_ENERGY_DAGGERS,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "not an artifact you control");
}

// ----- Ultron Drone -----------------------------------------------------------

/// Power-up: two +1/+1 counters and a 2/2 Robot Villain token.
#[test]
fn ultron_drone_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[ULTRON_DRONE])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let drone = s.find_on_battlefield(P0, &ULTRON_DRONE).unwrap();
    let i = ability_index(&s, drone, "Power-up");
    let s = resolve_top(&activate(&s, P0, drone, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&s, drone), 2);
    assert_eq!(s.power(drone), Some(4));
    let robot = permanents_named(&s, "Robot Villain Token");
    assert_eq!(robot.len(), 1, "a Robot Villain token");
    assert_eq!(s.power(robot[0]), Some(2));
    let c = s.characteristics(robot[0]).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
}

// ----- Vibranium Energy Daggers -----------------------------------------------

/// Indestructible; equipped creature gets +2/+2.
#[test]
fn vibranium_energy_daggers_equip_for_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[VIBRANIUM_ENERGY_DAGGERS, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let daggers = s
        .find_on_battlefield(P0, &VIBRANIUM_ENERGY_DAGGERS)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(daggers, Keyword::Indestructible));
    let equip = s
        .abilities_of(daggers)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_) | Ability::Equip { .. }))
        .expect("an equip ability");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            daggers,
            equip,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
}

// ----- The Vision -------------------------------------------------------------

/// Each noncreature spell: a mode not chosen yet this turn.
#[test]
fn the_vision_chooses_a_new_mode_each_spell() {
    let available = |s: &GameState| match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected a mode choice, got {other:?}"),
    };
    let s = Scenario::new()
        .battlefield(P0, &[THE_VISION])
        .hand(
            P0,
            &[
                VIBRANIUM_ENERGY_DAGGERS,
                VIBRANIUM_ENERGY_DAGGERS,
                VIBRANIUM_ENERGY_DAGGERS,
                ULTRON_DRONE,
            ],
        )
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let vision = s.find_on_battlefield(P0, &THE_VISION).unwrap();
    assert!(s.has_keyword(vision, Keyword::Flying));
    assert!(s.has_keyword(vision, Keyword::Vigilance));

    let cast_daggers = |s: &GameState| {
        cast(
            s,
            P0,
            &VIBRANIUM_ENERGY_DAGGERS,
            vec![],
            Payment::from_pool(),
        )
    };
    let s = cast_daggers(&s);
    assert_eq!(available(&s), vec![0, 1, 2]);
    let s = resolve_top(&resolve_top(&option(&s, P0, 0)));
    assert!(s.has_keyword(vision, Keyword::DoubleStrike));

    let s = cast_daggers(&s);
    assert_eq!(available(&s), vec![1, 2], "Solar Beam was chosen");
    let s = resolve_top(&resolve_top(&option(&s, P0, 1)));
    assert!(s.has_keyword(vision, Keyword::Indestructible));

    let s = cast_daggers(&s);
    assert_eq!(available(&s), vec![2]);
    let s = resolve_top(&option(&s, P0, 2));
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "Technopathy draws");

    // A creature spell doesn't trigger it.
    let s = resolve_top(&s);
    let s = cast(&s, P0, &ULTRON_DRONE, vec![], Payment::from_pool());
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

// ----- Viv Vision, Teen Synthezoid --------------------------------------------

/// Attacking with power 4 or greater draws a card.
#[test]
fn viv_vision_draws_when_attacking_with_power_four() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VIV_VISION_TEEN_SYNTHEZOID])
        .counters(
            P0,
            &VIV_VISION_TEEN_SYNTHEZOID,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .library(P0, &[FOREST])
        .build();
    let viv = s
        .find_on_battlefield(P0, &VIV_VISION_TEEN_SYNTHEZOID)
        .unwrap();
    assert!(s.has_keyword(viv, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[viv], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// With power 2, no card.
#[test]
fn viv_vision_draws_nothing_when_small() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VIV_VISION_TEEN_SYNTHEZOID])
        .library(P0, &[FOREST])
        .build();
    let viv = s
        .find_on_battlefield(P0, &VIV_VISION_TEEN_SYNTHEZOID)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[viv], P1));
    assert!(s.player(P0).hand.is_empty());
}

/// Power-up {7}: two +1/+1 counters.
#[test]
fn viv_vision_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[VIV_VISION_TEEN_SYNTHEZOID])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let viv = s
        .find_on_battlefield(P0, &VIV_VISION_TEEN_SYNTHEZOID)
        .unwrap();
    let i = ability_index(&s, viv, "Power-up");
    let s = resolve_top(&activate(&s, P0, viv, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus(&s, viv), 2);
    assert_eq!(s.power(viv), Some(4));
}
