//! Behaviour tests for the black Onslaught (ONS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Chain of Smog: the copy is free, and its controller may choose themself
/// again; with an empty hand the spell can still be copied.
#[test]
fn chain_of_smog_is_copied_for_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CHAIN_OF_SMOG])
        .mana(P0, ManaType::Black, 2)
        .hand(P1, &[FOREST, FOREST])
        .build();
    let s = cast(
        &s,
        P0,
        &CHAIN_OF_SMOG,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert!(option(&s, P1, 0).stack.is_empty());
    let s = choose_targets(&option(&s, P1, 1), P1, vec![Target::Player(P1)]);
    assert_eq!(s.stack[0].controller, P1);
    let s = option(&resolve_top(&s), P1, 0);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Aphetto Dredging: the type is chosen before the targets (ruling).
#[test]
fn aphetto_dredging_returns_cards_of_the_chosen_type() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[APHETTO_DREDGING])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_hand(P0, &APHETTO_DREDGING).unwrap();
    let cast = |targets: Vec<ObjectId>| {
        let targets = targets.into_iter().map(Target::Object).collect();
        let payment = Payment {
            additional: vec![AdditionalCost::CreatureType("Bear".to_string())],
            ..Payment::from_pool()
        };
        cast_from(&s, P0, card, targets, payment)
    };
    let cards = s.player(P0).graveyard.clone();
    assert!(cast(cards.clone()).is_err(), "a Giant among them");
    let s = resolve_top(&cast(cards[..2].to_vec()).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Cabal Slaver: any player's Goblin, and the damaged player discards.
#[test]
fn cabal_slaver_makes_the_damaged_player_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CABAL_SLAVER])
        .battlefield(P1, &[GOBLIN_PIKER])
        .hand(P0, &[SHOCK])
        .build();
    let piker = bf(&s, P1, &GOBLIN_PIKER);
    let s = attack(&to_declare_attackers(&s), P1, &[piker], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Death Match: the entering creature's controller chooses the target and
/// whether it shrinks.
#[test]
fn death_match_lets_the_creatures_controller_choose() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEATH_MATCH, HILL_GIANT])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P1, &GRIZZLY_BEARS, vec![]);
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(giant)]));
    assert!(
        option(&s, P1, 0)
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_some()
    );
    assert!(
        option(&s, P1, 1)
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_none()
    );
    // Your own creature: you choose.
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_MATCH])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(
        option(&s, P0, 1)
            .find_on_battlefield(P1, &HILL_GIANT)
            .is_none()
    );
}

/// Ebonblade Reaper: half of each life total, rounded up.
#[test]
fn ebonblade_reaper_halves_both_lives() {
    let s = Scenario::new()
        .life(P0, 15)
        .life(P1, 10)
        .battlefield(P0, &[EBONBLADE_REAPER])
        .build();
    let reaper = bf(&s, P0, &EBONBLADE_REAPER);
    let s = attack(&to_declare_attackers(&s), P0, &[reaper], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 7);
    assert_eq!(s.player(P1).life, 4);
}

/// Endemic Plague: the types the sacrificed creature had.
#[test]
fn endemic_plague_destroys_the_sacrificed_creatures_kin() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_PIKER])
        .battlefield(P1, &[ELVISH_WARRIOR, GLORY_SEEKER, EMBERMAGE_GOBLIN])
        .hand(P0, &[ENDEMIC_PLAGUE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let s = resolve_top(&cast(&s, P0, &ENDEMIC_PLAGUE, vec![], sacrificing(piker)));
    // A Goblin Warrior: the Elf Warrior and the Goblin Wizard share a type.
    assert!(s.find_on_battlefield(P1, &ELVISH_WARRIOR).is_none());
    assert!(s.find_on_battlefield(P1, &EMBERMAGE_GOBLIN).is_none());
    assert!(s.find_on_battlefield(P1, &GLORY_SEEKER).is_some());
}

/// Endemic Plague: the creature types are those the sacrificed creature had
/// on the battlefield (rule 608.2h).
#[test]
fn endemic_plague_looks_at_the_creature_as_it_was() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_PIKER, AMOEBOID_CHANGELING])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ENDEMIC_PLAGUE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let changeling = bf(&s, P0, &AMOEBOID_CHANGELING);
    let target = vec![Target::Object(piker)];
    let s = activate(&s, P0, changeling, 1, target, Payment::default()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&cast(&s, P0, &ENDEMIC_PLAGUE, vec![], sacrificing(piker)));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Entrails Feaster: a creature card from any graveyard for a counter, or
/// it's tapped.
#[test]
fn entrails_feaster_eats_or_taps() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ENTRAILS_FEASTER])
        .graveyard(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 3)
        .build();
    let feaster = bf(&s, P0, &ENTRAILS_FEASTER);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let hungry = choose(&s, P0, vec![]);
    assert!(hungry.object(feaster).unwrap().tapped);
    assert_eq!(pt(&hungry, feaster), (1, 1));
    let s = choose(&s, P0, vec![bears]);
    assert!(!s.object(feaster).unwrap().tapped);
    assert_eq!(pt(&s, feaster), (2, 2));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// False Cure: any player who gains life this turn loses twice as much.
#[test]
fn false_cure_punishes_life_gain() {
    let s = Scenario::new()
        .hand(P0, &[FALSE_CURE, HEALING_SALVE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play(&s, P0, &FALSE_CURE, vec![]);
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let gain = cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_stack(&gain);
    assert_eq!(s.player(P1).life, 17);
}

/// Gangrenous Goliath returns from the graveyard for three tapped Clerics.
#[test]
fn gangrenous_goliath_returns_for_three_clerics() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_MEDIC; 3])
        .graveyard(P0, &[GANGRENOUS_GOLIATH])
        .build();
    let clerics = s.permanents_controlled_by(P0);
    let s = activate_from_graveyard(&s, P0, &GANGRENOUS_GOLIATH, "Tap three", tapping(&clerics));
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &GANGRENOUS_GOLIATH).is_some());
}

/// Oversold Cemetery checks for four creature cards as it triggers.
#[test]
fn oversold_cemetery_needs_four_creature_cards() {
    for (n, returns) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[OVERSOLD_CEMETERY])
            .graveyard(P0, &vec![GRIZZLY_BEARS; n])
            .unknown_library(P0, 3)
            .build();
        let s = advance_until(&s, |s| s.pending.is_some() || s.turn.step == Step::Draw);
        assert_eq!(s.pending.is_some(), returns);
    }
}

/// Patriarch's Bidding: every card of either chosen type, from both
/// graveyards, each under its owner's control.
#[test]
fn patriarchs_bidding_returns_both_types_for_everyone() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, GOBLIN_PIKER])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[PATRIARCHS_BIDDING])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = play(&s, P0, &PATRIARCHS_BIDDING, vec![]);
    let s = name(&name(&s, P0, "Goblin"), P1, "Bear");
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Prowling Pangolin: any player may sacrifice two creatures.
#[test]
fn prowling_pangolin_is_sacrificed_for_two_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[PROWLING_PANGOLIN])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &PROWLING_PANGOLIN, vec![]));
    let two = s.permanents_controlled_by(P1);
    let kept = choose(&s, P1, vec![]);
    assert!(kept.find_on_battlefield(P0, &PROWLING_PANGOLIN).is_some());
    let s = choose(&s, P1, two);
    assert!(s.find_on_battlefield(P0, &PROWLING_PANGOLIN).is_none());
    assert!(s.permanents_controlled_by(P1).is_empty());
}

/// Rotlung Reanimator: its own death and another Cleric's.
#[test]
fn rotlung_reanimator_makes_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[ROTLUNG_REANIMATOR])
        .battlefield(P1, &[BATTLEFIELD_MEDIC, GRIZZLY_BEARS])
        .hand(P0, &[INFEST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_stack(&play(&s, P0, &INFEST, vec![]));
    assert_eq!(s.creatures_controlled_by(P0).len(), 2);
}

/// Shade's Breath: a black Shade that pumps itself.
#[test]
fn shades_breath_turns_your_creatures_into_shades() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHADES_BREATH])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &SHADES_BREATH, vec![]);
    let c = s.characteristics(bears).unwrap();
    assert_eq!(c.subtypes, ["Shade"]);
    assert_eq!(c.colors, [Color::Black]);
    let s = resolve_top(&use_ability(&s, P0, &GRIZZLY_BEARS, "gets +1/+1", vec![]).unwrap());
    assert_eq!(pt(&s, bears), (3, 3));
}

/// Soulless One: Zombies on the battlefield and Zombie cards in graveyards.
#[test]
fn soulless_one_counts_the_dead_too() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULLESS_ONE])
        .battlefield(P1, &[SCATHE_ZOMBIES])
        .graveyard(P1, &[SCATHE_ZOMBIES, GRIZZLY_BEARS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &SOULLESS_ONE)), (3, 3));
}

/// Strongarm Tactics: 4 life for whoever discarded no creature card, a
/// player with no hand among them.
#[test]
fn strongarm_tactics_spares_who_discards_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[STRONGARM_TACTICS, SHOCK])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play(&s, P0, &STRONGARM_TACTICS, vec![]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 20));
    let s = Scenario::new()
        .hand(P0, &[STRONGARM_TACTICS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = play(&s, P0, &STRONGARM_TACTICS, vec![]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 16));
}

/// Undead Gladiator: only in your upkeep.
#[test]
fn undead_gladiator_returns_only_in_your_upkeep() {
    let at = |step| {
        Scenario::new()
            .step(step)
            .graveyard(P0, &[UNDEAD_GLADIATOR])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let returns = |s: &GameState| {
        let card = s.find_in_graveyard(P0, &UNDEAD_GLADIATOR).unwrap();
        let shock = s.find_in_hand(P0, &SHOCK).unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(shock)],
            ..Payment::from_pool()
        };
        let i = ability_index(s, card, "Return this card");
        activate(s, P0, card, i, vec![], payment)
    };
    assert!(returns(&at(Step::PrecombatMain)).is_err());
    let s = resolve_top(&returns(&at(Step::Upkeep)).unwrap());
    assert!(s.find_in_hand(P0, &UNDEAD_GLADIATOR).is_some());
}

/// Walking Desecration: every creature of the type must attack, one that
/// arrives later too (rule 611.2c).
#[test]
fn walking_desecration_forces_a_type_to_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WALKING_DESECRATION])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = use_ability(&s, P0, &WALKING_DESECRATION, "attack this turn", vec![]).unwrap();
    let s = name(&resolve_top(&s), P0, "Bear");
    let s = to_declare_attackers(&s);
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

/// Withering Hex: a counter for each card cycled, by anyone.
#[test]
fn withering_hex_shrinks_with_each_cycling() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &WITHERING_HEX, P1, &HILL_GIANT)
        .hand(P0, &[DISCIPLE_OF_MALICE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_stack(&cycle(&s, P0, &DISCIPLE_OF_MALICE));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (2, 2));
}
