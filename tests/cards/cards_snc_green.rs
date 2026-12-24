//! Streets of New Capenna, green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Paid with these sources, for the blitz cost (rule 702.152a).
fn blitz(sources: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Blitz),
        ..Payment::tap(sources)
    }
}

/// Caldaia Strongarm: entering, two +1/+1 counters on target creature;
/// blitz {3}{G}.
#[test]
fn caldaia_strongarm_puts_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[CALDAIA_STRONGARM])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &CALDAIA_STRONGARM, vec![], blitz(&forests)));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    let strongarm = s.find_on_battlefield(P0, &CALDAIA_STRONGARM).unwrap();
    assert!(s.has_keyword(strongarm, Keyword::Haste));
}

/// Riveteers Decoy: it must be blocked if able.
#[test]
fn riveteers_decoy_must_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVETEERS_DECOY])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P1, 5)
        .build();
    let decoy = s.find_on_battlefield(P0, &RIVETEERS_DECOY).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[decoy], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "the Bear Cub must block it");
    let s = block(&s, P1, bear, decoy);
    assert!(!s.object(bear).unwrap().blocking.is_empty());
}

/// Workshop Warchief: trample, 3 life on entering, a 4/4 Rhino Warrior on
/// dying; blitzed, the end step sacrifice also draws a card.
#[test]
fn workshop_warchief_gains_life_and_leaves_a_rhino() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[WORKSHOP_WARCHIEF])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(&s, P0, &WORKSHOP_WARCHIEF, vec![], blitz(&forests));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23);
    let chief = s.find_on_battlefield(P0, &WORKSHOP_WARCHIEF).unwrap();
    assert!(s.has_keyword(chief, Keyword::Trample));
    assert!(s.has_keyword(chief, Keyword::Haste));
    let s = through_end_step(&s);
    let rhino = s
        .find_on_battlefield_named(P0, "Rhino Warrior Token")
        .expect("a Rhino Warrior");
    assert_eq!((s.power(rhino), s.toughness(rhino)), (Some(4), Some(4)));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Evolving Door: sacrificing a monocolored creature finds a two-colored
/// creature card, exiled; it may be cast then, paying its costs, or left in
/// exile.
#[test]
fn evolving_door_finds_a_creature_one_color_more_and_may_cast_it() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLVING_DOOR, BEAR_CUB])
        .library(P0, &[AEROMUNCULUS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let door = s.find_on_battlefield(P0, &EVOLVING_DOOR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        door,
        ability_index(&s, door, "Count the colors"),
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(cub)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let aero = find_in_library(&s, P0, &AEROMUNCULUS).unwrap();
    let s = choose(&s, P0, vec![aero]);
    let card = exiled(&s, &AEROMUNCULUS);
    // Declining leaves it in exile.
    let declined = option(&s, P0, 0);
    assert_eq!(exiled(&declined, &AEROMUNCULUS), card);
    // Cast, paying its mana cost.
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &AEROMUNCULUS).is_some());
}

/// Casts a Bear Cub from hand by tapping two untapped Forests, resolving
/// only the creature spell (an alliance trigger waits on the stack or for
/// targets).
fn cast_cub(s: &GameState) -> GameState {
    let forests: Vec<ObjectId> = s
        .find_all_on_battlefield(P0, &FOREST)
        .into_iter()
        .filter(|f| !s.object(*f).unwrap().tapped)
        .take(2)
        .collect();
    resolve_top(&cast(s, P0, &BEAR_CUB, vec![], Payment::tap(&forests)))
}

/// Attended Socialite: another creature entering gives it +1/+1; its own
/// entering doesn't.
#[test]
fn attended_socialite_grows_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .battlefield(P0, &[ATTENDED_SOCIALITE])
        .hand(P0, &[BEAR_CUB])
        .build();
    let socialite = s.find_on_battlefield(P0, &ATTENDED_SOCIALITE).unwrap();
    let s = resolve_top(&cast_cub(&s));
    assert_eq!(
        (s.power(socialite), s.toughness(socialite)),
        (Some(3), Some(2))
    );

    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[ATTENDED_SOCIALITE])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ATTENDED_SOCIALITE,
        vec![],
        Payment::tap(&forests),
    ));
    let socialite = s.find_on_battlefield(P0, &ATTENDED_SOCIALITE).unwrap();
    assert!(s.stack.is_empty(), "no trigger for itself");
    assert_eq!(s.power(socialite), Some(2));
}

/// Social Climber: another creature entering gains 1 life.
#[test]
fn social_climber_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .battlefield(P0, &[SOCIAL_CLIMBER])
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast_cub(&s));
    assert_eq!(s.player(P0).life, 21);
}

/// Elegant Entourage: the alliance trigger targets a creature other than
/// the Entourage itself.
#[test]
fn elegant_entourage_pumps_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .battlefield(P0, &[ELEGANT_ENTOURAGE, GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .build();
    let entourage = s.find_on_battlefield(P0, &ELEGANT_ENTOURAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_cub(&s);
    // The Entourage itself is no legal target.
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(entourage)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(s.power(entourage), Some(4));
}

/// Gala Greeters: each trigger picks a mode not yet chosen this turn.
#[test]
fn gala_greeters_chooses_each_mode_once_per_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[GALA_GREETERS])
        .hand(P0, &[BEAR_CUB; 2])
        .build();
    let greeters = s.find_on_battlefield(P0, &GALA_GREETERS).unwrap();
    // First mode: a +1/+1 counter.
    let s = cast_cub(&s);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(greeters)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // The counter mode isn't offered again (options 1 or 2 only): the tapped
    // Treasure.
    let s = cast_cub(&s);
    let refused = apply(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 0,
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(greeters)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let treasure = s
        .find_on_battlefield_named(P0, "Treasure Token")
        .expect("a Treasure");
    assert!(s.object(treasure).unwrap().tapped);
}

/// Gala Greeters: the life mode.
#[test]
fn gala_greeters_can_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .battlefield(P0, &[GALA_GREETERS])
        .hand(P0, &[BEAR_CUB])
        .build();
    let s = cast_cub(&s);
    let s = option(&s, P0, 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// A Treasure token.
fn treasure_token() -> CardDefinition {
    cards::token(&cards::token_ids::TREASURE).unwrap()
}

/// The index of `source`'s first mana ability.
fn mana_ability_index(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("a mana ability")
}

/// Bootleggers' Stash: your lands (only) have "{T}: Create a Treasure
/// token."
#[test]
fn bootleggers_stash_lets_your_lands_make_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[BOOTLEGGERS_STASH, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let ability = ability_index(&s, forest, "Create a Treasure");
    let s = resolve_top(&activate(&s, P0, forest, ability, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert!(s.object(forest).unwrap().tapped);
    // The opponent's land has no such ability.
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        !s.abilities_of(theirs)
            .iter()
            .any(|a| matches!(a, Ability::Activated(a) if a.text.is_some()))
    );
}

/// Bouncer's Beatdown: damage equal to your greatest power, exiling the
/// creature if it would die; {2} less when it targets a black permanent.
#[test]
fn bouncers_beatdown_deals_greatest_power_and_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P0, &[BEAR_CUB, WORKSHOP_WARCHIEF])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BOUNCERS_BEATDOWN])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // A green target gets no discount.
    assert!(
        try_cast(
            &s,
            P0,
            &BOUNCERS_BEATDOWN,
            vec![Target::Object(bears)],
            Payment::tap(&forests[..1]),
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUNCERS_BEATDOWN,
        vec![Target::Object(bears)],
        Payment::tap(&forests),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).is_some_and(|o| o.owner == P1)),
        "exiled instead of dying"
    );
    assert!(s.player(P1).graveyard.is_empty());
}

#[test]
fn bouncers_beatdown_costs_two_less_against_a_black_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[WALKING_CORPSE])
        .hand(P0, &[BOUNCERS_BEATDOWN])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let corpse = s.find_on_battlefield(P1, &WALKING_CORPSE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUNCERS_BEATDOWN,
        vec![Target::Object(corpse)],
        Payment::tap(&[forest]),
    ));
    assert!(s.find_on_battlefield(P1, &WALKING_CORPSE).is_none());
}

/// Cabaretti Initiate: {2}{R/W} gives it double strike until end of turn,
/// with either hybrid color.
#[test]
fn cabaretti_initiate_gains_double_strike() {
    for color in [ManaType::Red, ManaType::White] {
        let s = Scenario::new()
            .battlefield(P0, &[CABARETTI_INITIATE])
            .mana(P0, ManaType::Colorless, 2)
            .mana(P0, color, 1)
            .build();
        let initiate = s.find_on_battlefield(P0, &CABARETTI_INITIATE).unwrap();
        assert!(!s.has_keyword(initiate, Keyword::DoubleStrike));
        let ability = ability_index(&s, initiate, "double strike");
        let s = resolve_top(
            &activate(&s, P0, initiate, ability, vec![], Payment::from_pool()).unwrap(),
        );
        assert!(s.has_keyword(initiate, Keyword::DoubleStrike));
    }
    // Green mana can't pay the hybrid part.
    let s = Scenario::new()
        .battlefield(P0, &[CABARETTI_INITIATE])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let initiate = s.find_on_battlefield(P0, &CABARETTI_INITIATE).unwrap();
    let ability = ability_index(&s, initiate, "double strike");
    assert!(activate(&s, P0, initiate, ability, vec![], Payment::from_pool()).is_err());
}

/// Capenna Express: sacrificing a Treasure makes it an artifact creature
/// until end of turn; it can't be activated without a Treasure.
#[test]
fn capenna_express_becomes_a_creature_for_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPENNA_EXPRESS])
        .permanent(P0, treasure_token())
        .build();
    let express = s.find_on_battlefield(P0, &CAPENNA_EXPRESS).unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let ability = ability_index(&s, express, "Sacrifice a Treasure");
    assert!(!s.is_creature(express));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            express,
            ability,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(treasure)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.is_creature(express));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_none());
    // With no Treasure left, it can't be activated again.
    assert!(activate(&s, P0, express, ability, vec![], Payment::default()).is_err());
}

/// Civic Gardener: attacking untaps a target creature or land (not any
/// other permanent).
#[test]
fn civic_gardener_untaps_a_land_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CIVIC_GARDENER])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield_tapped(P0, &[BOOTLEGGERS_STASH])
        .build();
    let gardener = s.find_on_battlefield(P0, &CIVIC_GARDENER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let stash = s.find_on_battlefield(P0, &BOOTLEGGERS_STASH).unwrap();
    let s = attack(&s, P0, &[gardener], P1);
    // A tapped non-land, non-creature permanent is no target.
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(stash)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert!(!s.object(forest).unwrap().tapped);
    assert!(s.object(stash).unwrap().tapped);
}

/// Civic Gardener can untap a creature too (itself, attacking).
#[test]
fn civic_gardener_can_untap_a_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CIVIC_GARDENER, GRIZZLY_BEARS])
        .build();
    let gardener = s.find_on_battlefield(P0, &CIVIC_GARDENER).unwrap();
    let s = attack(&s, P0, &[gardener], P1);
    assert!(s.object(gardener).unwrap().tapped);
    let s = choose_targets(&s, P0, vec![Target::Object(gardener)]);
    let s = resolve_top(&s);
    assert!(!s.object(gardener).unwrap().tapped);
}

/// Cleanup Crew: each of its four modes.
#[test]
fn cleanup_crew_destroys_an_artifact() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .hand(P0, &[CLEANUP_CREW])
        .battlefield(P1, &[BOOTLEGGERS_STASH, MOST_WANTED])
        .build();
    let stash = s.find_on_battlefield(P1, &BOOTLEGGERS_STASH).unwrap();
    let s = resolve_top(&cast(&s, P0, &CLEANUP_CREW, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(stash)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BOOTLEGGERS_STASH).is_none());
}

#[test]
fn cleanup_crew_destroys_an_enchantment() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .hand(P0, &[CLEANUP_CREW])
        .battlefield(P1, &[BOOTLEGGERS_STASH, FIGHT_RIGGING])
        .build();
    let rigging = s.find_on_battlefield(P1, &FIGHT_RIGGING).unwrap();
    let s = resolve_top(&cast(&s, P0, &CLEANUP_CREW, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(rigging)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &FIGHT_RIGGING).is_none());
    assert!(s.find_on_battlefield(P1, &BOOTLEGGERS_STASH).is_some());
}

#[test]
fn cleanup_crew_exiles_a_card_from_a_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .hand(P0, &[CLEANUP_CREW])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.player(P1).graveyard[0];
    let s = resolve_top(&cast(&s, P0, &CLEANUP_CREW, vec![], Payment::from_pool()));
    let s = option(&s, P0, 2);
    let s = choose_targets(&s, P0, vec![Target::Object(card)]);
    let s = resolve_top(&s);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(exiled(&s, &GRIZZLY_BEARS), exiled(&s, &GRIZZLY_BEARS));
}

#[test]
fn cleanup_crew_gains_four_life() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .hand(P0, &[CLEANUP_CREW])
        .build();
    let s = resolve_top(&cast(&s, P0, &CLEANUP_CREW, vec![], Payment::from_pool()));
    let s = option(&s, P0, 3);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Courier's Briefcase: a Citizen on entering; it is a Treasure
/// (sacrifice for mana); with all five colors it draws three cards.
#[test]
fn couriers_briefcase_makes_a_citizen() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[COURIERS_BRIEFCASE])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &COURIERS_BRIEFCASE,
        vec![],
        Payment::from_pool(),
    )));
    let citizen = s.find_on_battlefield_named(P0, "Citizen Token").unwrap();
    assert_eq!((s.power(citizen), s.toughness(citizen)), (Some(1), Some(1)));
    let briefcase = s.find_on_battlefield(P0, &COURIERS_BRIEFCASE).unwrap();
    assert!(
        s.characteristics(briefcase)
            .unwrap()
            .has_subtype("Treasure")
    );
}

#[test]
fn couriers_briefcase_sacrifices_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[COURIERS_BRIEFCASE])
        .build();
    let briefcase = s.find_on_battlefield(P0, &COURIERS_BRIEFCASE).unwrap();
    let ability = mana_ability_index(&s, briefcase);
    let s = activate_for_mana(
        &s,
        P0,
        briefcase,
        ability,
        Payment::default(),
        ManaType::Blue,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &COURIERS_BRIEFCASE).is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn couriers_briefcase_draws_three_for_five_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[COURIERS_BRIEFCASE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .library(P0, &[FOREST; 4])
        .build();
    let briefcase = s.find_on_battlefield(P0, &COURIERS_BRIEFCASE).unwrap();
    let ability = ability_index(&s, briefcase, "Draw three cards");
    let s =
        resolve_top(&activate(&s, P0, briefcase, ability, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_on_battlefield(P0, &COURIERS_BRIEFCASE).is_none());
}

/// Glittermonger: {T}: Create a Treasure token.
#[test]
fn glittermonger_makes_a_treasure() {
    let s = Scenario::new().battlefield(P0, &[GLITTERMONGER]).build();
    let monger = s.find_on_battlefield(P0, &GLITTERMONGER).unwrap();
    let ability = ability_index(&s, monger, "Create a Treasure");
    let s = resolve_top(&activate(&s, P0, monger, ability, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert!(s.object(monger).unwrap().tapped);
    // Tapped, it can't do it again.
    assert!(activate(&s, P0, monger, ability, vec![], Payment::default()).is_err());
}

/// Jewel Thief: vigilance, trample, a Treasure on entering.
#[test]
fn jewel_thief_makes_a_treasure() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[JEWEL_THIEF])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &JEWEL_THIEF,
        vec![],
        Payment::from_pool(),
    )));
    let thief = s.find_on_battlefield(P0, &JEWEL_THIEF).unwrap();
    assert!(s.has_keyword(thief, Keyword::Vigilance));
    assert!(s.has_keyword(thief, Keyword::Trample));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// High-Rise Sawjack: reach; +2/+0 when it blocks a creature with flying,
/// not when it blocks another creature.
#[test]
fn high_rise_sawjack_grows_blocking_a_flyer() {
    let setup = |attacker: OracleId| {
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HIGH_RISE_SAWJACK])
            .battlefield(P1, &[attacker])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup(SERRA_ANGEL);
    let sawjack = s.find_on_battlefield(P0, &HIGH_RISE_SAWJACK).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(sawjack, Keyword::Reach));
    let s = attack(&s, P1, &[angel], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, sawjack, angel);
    let s = resolve_top(&s);
    assert_eq!(s.power(sawjack), Some(4));

    let s = setup(GRIZZLY_BEARS);
    let sawjack = s.find_on_battlefield(P0, &HIGH_RISE_SAWJACK).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, sawjack, bears);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(sawjack), Some(2));
}

/// Freelance Muscle: when it attacks, +X/+X for the greatest power and/or
/// toughness among other creatures you control.
#[test]
fn freelance_muscle_uses_the_larger_of_power_and_toughness() {
    // Greatest power 5 (Workshop Warchief 5/3).
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FREELANCE_MUSCLE, WORKSHOP_WARCHIEF])
        .build();
    let muscle = s.find_on_battlefield(P0, &FREELANCE_MUSCLE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[muscle], P1));
    assert_eq!((s.power(muscle), s.toughness(muscle)), (Some(9), Some(9)));
    // Greatest toughness 4 (Glittermonger 1/4).
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FREELANCE_MUSCLE, GLITTERMONGER])
        .build();
    let muscle = s.find_on_battlefield(P0, &FREELANCE_MUSCLE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[muscle], P1));
    assert_eq!((s.power(muscle), s.toughness(muscle)), (Some(8), Some(8)));
}

/// Freelance Muscle also triggers when it blocks, and doesn't count itself
/// or the opponent's creatures.
#[test]
fn freelance_muscle_grows_when_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FREELANCE_MUSCLE, BEAR_CUB])
        .battlefield(P1, &[WORKSHOP_WARCHIEF])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let muscle = s.find_on_battlefield(P0, &FREELANCE_MUSCLE).unwrap();
    let warchief = s.find_on_battlefield(P1, &WORKSHOP_WARCHIEF).unwrap();
    let s = attack(&s, P1, &[warchief], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, muscle, warchief);
    let s = resolve_top(&s);
    // The Bear Cub's 2 power, not the attacker's 5 or its own 4.
    assert_eq!((s.power(muscle), s.toughness(muscle)), (Some(6), Some(6)));
}

/// For the Family: +2/+2, or +4/+4 (not +6/+6) with four or more creatures.
#[test]
fn for_the_family_pumps_more_with_four_creatures() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[BEAR_CUB; 3])
        .hand(P0, &[FOR_THE_FAMILY])
        .build();
    let cub = s.find_all_on_battlefield(P0, &BEAR_CUB)[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOR_THE_FAMILY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));

    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[BEAR_CUB; 4])
        .hand(P0, &[FOR_THE_FAMILY])
        .build();
    let cub = s.find_all_on_battlefield(P0, &BEAR_CUB)[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOR_THE_FAMILY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(6), Some(6)));
}

/// Luxurious Libation: +X/+X and a Citizen.
#[test]
fn luxurious_libation_pumps_and_makes_a_citizen() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LUXURIOUS_LIBATION])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &LUXURIOUS_LIBATION,
        vec![Target::Object(cub)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.find_on_battlefield_named(P0, "Citizen Token").is_some());
}

/// Most Wanted: flash, +2/+1, and two Treasures when the creature dies.
#[test]
fn most_wanted_gives_treasures_when_the_creature_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MOST_WANTED, MURDER])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOST_WANTED,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(3)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
            .count(),
        2
    );
}

/// Prizefight: the fight, then a Treasure; both creatures must be legal.
#[test]
fn prizefight_fights_and_makes_a_treasure() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PRIZEFIGHT])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Both targets on your own side is refused.
    assert!(
        try_cast(
            &s,
            P0,
            &PRIZEFIGHT,
            vec![Target::Object(cub), Target::Object(cub)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIZEFIGHT,
        vec![Target::Object(cub), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Rhox Pummeler: it enters with a shield counter; it has trample only
/// while it has one.
#[test]
fn rhox_pummeler_has_trample_with_a_shield_counter() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .hand(P0, &[RHOX_PUMMELER])
        .build();
    let s = resolve_top(&cast(&s, P0, &RHOX_PUMMELER, vec![], Payment::from_pool()));
    let rhox = s.find_on_battlefield(P0, &RHOX_PUMMELER).unwrap();
    assert_eq!(s.object(rhox).unwrap().counter(&CounterKind::shield()), 1);
    assert!(s.has_keyword(rhox, Keyword::Trample));

    let s = Scenario::new().battlefield(P0, &[RHOX_PUMMELER]).build();
    let rhox = s.find_on_battlefield(P0, &RHOX_PUMMELER).unwrap();
    assert!(!s.has_keyword(rhox, Keyword::Trample));
}

/// Take to the Streets: +2/+2 for your creatures, Citizens an additional
/// +1/+1 and vigilance; the opponent's creatures are untouched.
#[test]
fn take_to_the_streets_pumps_citizens_more() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .battlefield(P0, &[BEAR_CUB, CIVIC_GARDENER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TAKE_TO_THE_STREETS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let gardener = s.find_on_battlefield(P0, &CIVIC_GARDENER).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAKE_TO_THE_STREETS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(!s.has_keyword(cub, Keyword::Vigilance));
    assert_eq!(
        (s.power(gardener), s.toughness(gardener)),
        (Some(5), Some(5))
    );
    assert!(s.has_keyword(gardener, Keyword::Vigilance));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
}

/// Titan of Industry: reach, trample; choose two modes (one at a time, in
/// printed order).
#[test]
fn titan_of_industry_gains_life_and_makes_a_rhino() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .hand(P0, &[TITAN_OF_INDUSTRY])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TITAN_OF_INDUSTRY,
        vec![],
        Payment::from_pool(),
    ));
    let titan = s.find_on_battlefield(P0, &TITAN_OF_INDUSTRY).unwrap();
    assert!(s.has_keyword(titan, Keyword::Reach));
    assert!(s.has_keyword(titan, Keyword::Trample));
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 2);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 25);
    let rhino = s
        .find_on_battlefield_named(P0, "Rhino Warrior Token")
        .unwrap();
    assert_eq!((s.power(rhino), s.toughness(rhino)), (Some(4), Some(4)));
}

#[test]
fn titan_of_industry_destroys_and_shields() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .hand(P0, &[TITAN_OF_INDUSTRY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BOOTLEGGERS_STASH])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wanted = s.find_on_battlefield(P1, &BOOTLEGGERS_STASH).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TITAN_OF_INDUSTRY,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 3);
    let s = choose_targets(&s, P0, vec![Target::Object(wanted)]);
    // The last mode puts a shield counter on a creature you control (the
    // Titan or the Bear Cub: asked).
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_on_battlefield(P1, &BOOTLEGGERS_STASH).is_none());
    assert_eq!(s.object(cub).unwrap().counter(&CounterKind::shield()), 1);
}

/// Topiary Stomper: fetches a basic land tapped; it can't attack (or block)
/// without seven lands.
#[test]
fn topiary_stomper_searches_for_a_basic_land() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[TOPIARY_STOMPER])
        .library(P0, &[PLAINS, FOREST])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TOPIARY_STOMPER,
        vec![],
        Payment::from_pool(),
    )));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).expect("a Forest");
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn topiary_stomper_attacks_and_blocks_only_with_seven_lands() {
    let attack_with = |lands: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TOPIARY_STOMPER])
            .battlefield(P0, &vec![FOREST; lands])
            .build();
        let stomper = s.find_on_battlefield(P0, &TOPIARY_STOMPER).unwrap();
        try_attack_enlisting(&s, P0, &[stomper], &[], P1)
    };
    assert!(attack_with(6).is_err());
    assert!(attack_with(7).is_ok());
    let block_with = |lands: usize| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TOPIARY_STOMPER])
            .battlefield(P0, &vec![FOREST; lands])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let stomper = s.find_on_battlefield(P0, &TOPIARY_STOMPER).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P1, &[bears], P0);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: stomper,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block_with(6).is_err());
    assert!(block_with(7).is_ok());
}

/// Voice of the Vermin: enters with a shield counter; when it attacks, a
/// creature you control becomes 4/4 until end of turn.
#[test]
fn voice_of_the_vermin_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[VOICE_OF_THE_VERMIN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOICE_OF_THE_VERMIN,
        vec![],
        Payment::from_pool(),
    ));
    let voice = s.find_on_battlefield(P0, &VOICE_OF_THE_VERMIN).unwrap();
    assert_eq!(s.object(voice).unwrap().counter(&CounterKind::shield()), 1);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VOICE_OF_THE_VERMIN, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let voice = s.find_on_battlefield(P0, &VOICE_OF_THE_VERMIN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[voice], P1);
    // Only your own creatures are legal.
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(theirs)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
}

/// Warm Welcome: reveal a creature card from the top five into your hand,
/// the rest on the bottom, and a Citizen; the creature is optional.
#[test]
fn warm_welcome_takes_a_creature_and_makes_a_citizen() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Green, 3)
            .hand(P0, &[WARM_WELCOME])
            .library(P0, &[FOREST, FOREST, BEAR_CUB, FOREST, FOREST, PLAINS])
            .build()
    };
    let s = setup();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &WARM_WELCOME, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield_named(P0, "Citizen Token").is_some());
    assert_eq!(s.player(P0).library.len(), 5);
    // The other four of the top five went to the bottom, below the Plains.
    assert_eq!(
        s.object(*s.player(P0).library.first().unwrap())
            .unwrap()
            .card
            .name,
        "Plains"
    );

    // Declining takes nothing.
    let s = setup();
    let s = resolve_top(&cast(&s, P0, &WARM_WELCOME, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield_named(P0, "Citizen Token").is_some());
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Vivien on the Hunt, +2: you may sacrifice a creature; if you do, fetch a
/// creature with mana value one greater.
#[test]
fn vivien_on_the_hunt_sacrifices_up_for_a_bigger_creature() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[VIVIEN_ON_THE_HUNT, BEAR_CUB])
            .library(P0, &[JEWEL_THIEF, BEAR_CUB, WORKSHOP_WARCHIEF])
            .build()
    };
    let s = setup();
    let vivien = s.find_on_battlefield(P0, &VIVIEN_ON_THE_HUNT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let ability = ability_index(&s, vivien, "+2:");
    let s = resolve_top(&activate(&s, P0, vivien, ability, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![cub]);
    // Only the mana value 3 creature (Jewel Thief) is a candidate.
    let thief = find_in_library(&s, P0, &JEWEL_THIEF).unwrap();
    let s = choose(&s, P0, vec![thief]);
    assert!(s.find_on_battlefield(P0, &JEWEL_THIEF).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(
        s.object(s.find_on_battlefield(P0, &VIVIEN_ON_THE_HUNT).unwrap())
            .unwrap()
            .counter(&CounterKind::Loyalty),
        6
    );

    // Declining the sacrifice fetches nothing.
    let s = setup();
    let vivien = s.find_on_battlefield(P0, &VIVIEN_ON_THE_HUNT).unwrap();
    let ability = ability_index(&s, vivien, "+2:");
    let s = resolve_top(&activate(&s, P0, vivien, ability, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &JEWEL_THIEF).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Vivien on the Hunt, +1: mill five, then any number of the milled
/// creature cards go to your hand.
#[test]
fn vivien_on_the_hunt_mills_and_takes_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_ON_THE_HUNT])
        .library(
            P0,
            &[
                JEWEL_THIEF,
                FOREST,
                SOCIAL_CLIMBER,
                FOREST,
                WORKSHOP_WARCHIEF,
                BEAR_CUB,
            ],
        )
        .build();
    let vivien = s.find_on_battlefield(P0, &VIVIEN_ON_THE_HUNT).unwrap();
    let ability = ability_index(&s, vivien, "+1:");
    let s = resolve_top(&activate(&s, P0, vivien, ability, vec![], Payment::default()).unwrap());
    let thief = s.find_in_graveyard(P0, &JEWEL_THIEF).unwrap();
    let warchief = s.find_in_graveyard(P0, &WORKSHOP_WARCHIEF).unwrap();
    let s = choose(&s, P0, vec![thief, warchief]);
    assert!(s.find_in_hand(P0, &JEWEL_THIEF).is_some());
    assert!(s.find_in_hand(P0, &WORKSHOP_WARCHIEF).is_some());
    // Not chosen, and the lands stay milled; the sixth card wasn't milled.
    assert!(s.find_in_graveyard(P0, &SOCIAL_CLIMBER).is_some());
    assert!(find_in_library(&s, P0, &BEAR_CUB).is_some());
}

/// Vivien on the Hunt, −1: a 4/4 Rhino Warrior.
#[test]
fn vivien_on_the_hunt_makes_a_rhino() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_ON_THE_HUNT])
        .build();
    let vivien = s.find_on_battlefield(P0, &VIVIEN_ON_THE_HUNT).unwrap();
    let ability = ability_index(&s, vivien, "−1:");
    let s = resolve_top(&activate(&s, P0, vivien, ability, vec![], Payment::default()).unwrap());
    let rhino = s
        .find_on_battlefield_named(P0, "Rhino Warrior Token")
        .unwrap();
    assert_eq!((s.power(rhino), s.toughness(rhino)), (Some(4), Some(4)));
}

/// Fight Rigging: hideaway 5; at the beginning of combat a +1/+1 counter on
/// a creature you control, then with power 7 or greater you may play the
/// exiled card for free.
#[test]
fn fight_rigging_plays_the_hidden_card_with_a_big_creature() {
    let setup = |big: bool| {
        let creature = if big { TITAN_OF_INDUSTRY } else { BEAR_CUB };
        Scenario::new()
            .mana(P0, ManaType::Green, 3)
            .battlefield(P0, &[creature])
            .hand(P0, &[FIGHT_RIGGING])
            .library(
                P0,
                &[
                    PLAINS,
                    FOREST,
                    FOREST,
                    FOREST,
                    GRIZZLY_BEARS,
                    FOREST,
                    FOREST,
                ],
            )
            .unknown_library(P1, 5)
            .build()
    };
    let to_combat = |s: &GameState| {
        let rigging_card = s.find_on_battlefield(P0, &FIGHT_RIGGING).unwrap();
        let _ = rigging_card;
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        })
    };
    for big in [true, false] {
        let s = setup(big);
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &FIGHT_RIGGING,
            vec![],
            Payment::from_pool(),
        )));
        let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
        let s = choose(&s, P0, vec![bears]);
        assert!(s.player(P0).library.len() == 6);
        let creature = s
            .permanents()
            .find(|o| o.controller == P0 && o.card.is_creature())
            .map(|o| o.id)
            .unwrap();
        let s = to_combat(&s);
        let s = choose_targets(&s, P0, vec![Target::Object(creature)]);
        let s = resolve_top(&s);
        assert_eq!(
            s.object(creature)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            1
        );
        if big {
            // The exiled card may be played: cast it free (or decline).
            let card = exiled(&s, &GRIZZLY_BEARS);
            let declined = option(&s, P0, 0);
            assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
            assert_eq!(exiled(&declined, &GRIZZLY_BEARS), card);
            let s = cast_from(
                &s,
                P0,
                card,
                vec![],
                Payment {
                    alternative: Some(AlternativeCost::WithoutPayingManaCost),
                    ..Payment::default()
                },
            )
            .unwrap();
            let s = resolve_top(&s);
            assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
        } else {
            assert!(
                !matches!(s.pending, Some(Decision::EffectChoice { .. })),
                "no offer without a creature with power 7 or greater"
            );
            assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
        }
    }
}
// END
