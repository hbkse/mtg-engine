//! Behaviour tests for the black Theros (THS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Baleful Eidolon -----

#[test]
fn baleful_eidolon_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&BALEFUL_EIDOLON, "{4}{B}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
}

#[test]
fn baleful_eidolon_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&BALEFUL_EIDOLON, "{1}{B}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
}

// ----- Cavern Lampad -----

#[test]
fn cavern_lampad_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&CAVERN_LAMPAD, "{5}{B}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 2));
    assert!(s.has_keyword(bear, Keyword::Intimidate));
}

#[test]
fn cavern_lampad_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&CAVERN_LAMPAD, "{3}{B}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(2));
    assert!(s.has_keyword(id, Keyword::Intimidate));
}

// ----- Erebos's Emissary -----

#[test]
fn ereboss_emissary_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&EREBOSS_EMISSARY, "{5}{B}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 3));
    assert_eq!(s.toughness(bear), Some(2 + 3));
}

#[test]
fn ereboss_emissary_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&EREBOSS_EMISSARY, "{3}{B}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(3));
}

// Nighthowler: it and the enchanted creature each get +X/+X, X the creature
// cards in all graveyards.
#[test]
fn nighthowler_bestowed_counts_creature_cards_in_all_graveyards() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .graveyard(P0, &[BEAR_CUB])
            .graveyard(P1, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[NIGHTHOWLER]),
        P0,
        "{2}{B}{B}",
    )
    .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &NIGHTHOWLER, bear);
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(5));
}

#[test]
fn nighthowler_as_a_creature_is_as_big_as_the_graveyards() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
            .hand(P0, &[NIGHTHOWLER]),
        P0,
        "{1}{B}{B}",
    )
    .build();
    let s = resolve_stack(&cast(&s, P0, &NIGHTHOWLER, vec![], Payment::from_pool()));
    let n = s.find_on_battlefield(P0, &NIGHTHOWLER).unwrap();
    assert_eq!(s.power(n), Some(3));
    assert_eq!(s.toughness(n), Some(3));
}

// Erebos's Emissary: discard a creature card: +2/+2, or the enchanted
// creature's if it's an Aura.
#[test]
fn erebos_emissary_pumps_the_enchanted_creature_when_bestowed() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[EREBOSS_EMISSARY, BEAR_CUB]),
        P0,
        "{5}{B}",
    )
    .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &EREBOSS_EMISSARY, bear);
    let aura = s.find_on_battlefield(P0, &EREBOSS_EMISSARY).unwrap();
    let spare = s.player(P0).hand[0];
    let i = ability_index(&s, aura, "Discard");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(spare)],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&activate(&s, P0, aura, i, vec![], pay).unwrap());
    assert_eq!(s.power(bear), Some(7));
    assert_eq!(s.toughness(bear), Some(7));
}

#[test]
fn erebos_emissary_pumps_itself_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EREBOSS_EMISSARY])
        .hand(P0, &[BEAR_CUB])
        .build();
    let e = s.find_on_battlefield(P0, &EREBOSS_EMISSARY).unwrap();
    let spare = s.player(P0).hand[0];
    let i = ability_index(&s, e, "Discard");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(spare)],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&activate(&s, P0, e, i, vec![], pay).unwrap());
    assert_eq!(s.power(e), Some(5));
}

#[test]
fn erebos_emissary_needs_a_creature_card_to_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[EREBOSS_EMISSARY])
        .hand(P0, &[SWAMP])
        .build();
    let e = s.find_on_battlefield(P0, &EREBOSS_EMISSARY).unwrap();
    let land = s.player(P0).hand[0];
    let i = ability_index(&s, e, "Discard");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(land)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, e, i, vec![], pay).is_err());
}

// Baleful Eidolon: deathtouch for it and the enchanted creature.
#[test]
fn baleful_eidolon_bestowed_creature_kills_with_deathtouch() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[BALEFUL_EIDOLON]),
        P0,
        "{4}{B}",
    )
    .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_bestowed(&s, P0, &BALEFUL_EIDOLON, bear);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, giant, bear);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

// ===== Helpers for the non-bestow black cards =====

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Resolves the stack, stopping at the first decision.
fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

/// Answers a trigger's target prompt.
fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

// ----- Abhorrent Overlord -----

#[test]
fn abhorrent_overlord_makes_harpies_equal_to_devotion_to_black() {
    // The Overlord's {B}{B} plus Felhide Minotaur's {B}.
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FELHIDE_MINOTAUR])
            .hand(P0, &[ABHORRENT_OVERLORD]),
        P0,
        "{5}{B}{B}",
    )
    .build();
    let s = settle(&cast_pool(&s, &ABHORRENT_OVERLORD, vec![]));
    assert_eq!(count_named(&s, P0, "Harpy Token"), 3);
    let h = s
        .permanents()
        .find(|o| o.card.name == "Harpy Token")
        .unwrap()
        .id;
    assert!(s.has_keyword(h, Keyword::Flying));
}

#[test]
fn abhorrent_overlord_sacrifices_a_creature_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[ABHORRENT_OVERLORD, FELHIDE_MINOTAUR])
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = settle(&s);
    // A choice between two creatures.
    let s = match &s.pending {
        Some(Decision::EffectChoice { .. }) => {
            let m = bf(&s, P0, &FELHIDE_MINOTAUR);
            choose(&s, P0, vec![m])
        }
        other => panic!("expected a sacrifice choice, got {other:?}"),
    };
    assert!(s.find_on_battlefield(P0, &FELHIDE_MINOTAUR).is_none());
    assert!(s.find_on_battlefield(P0, &ABHORRENT_OVERLORD).is_some());
}

// ----- Agent of the Fates -----

#[test]
fn agent_of_the_fates_heroic_makes_each_opponent_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_THE_FATES])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BOON_OF_EREBOS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let a = bf(&s, P0, &AGENT_OF_THE_FATES);
    let s = settle(&cast_pool(&s, &BOON_OF_EREBOS, vec![obj(a)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.has_keyword(a, Keyword::Deathtouch));
}

#[test]
fn agent_of_the_fates_ignores_spells_targeting_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AGENT_OF_THE_FATES, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BOON_OF_EREBOS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let s = settle(&cast_pool(&s, &BOON_OF_EREBOS, vec![obj(mine)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Asphodel Wanderer -----

#[test]
fn asphodel_wanderer_regenerates() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[ASPHODEL_WANDERER])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1),
        P0,
        "{2}{B}",
    )
    .build();
    let w = bf(&s, P0, &ASPHODEL_WANDERER);
    let i = ability_index(&s, w, "Regenerate");
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(w)], Payment::from_pool()).unwrap());
    let w = bf(&s, P0, &ASPHODEL_WANDERER);
    assert!(s.object(w).unwrap().tapped, "regenerated: tapped");
}

#[test]
fn asphodel_wanderer_dies_without_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[ASPHODEL_WANDERER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let w = bf(&s, P0, &ASPHODEL_WANDERER);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(w)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &ASPHODEL_WANDERER).is_none());
}

// ----- Blood-Toll Harpy -----

#[test]
fn blood_toll_harpy_makes_each_player_lose_1_life() {
    let (s, id) = cast_creature(&BLOOD_TOLL_HARPY, "{2}{B}");
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!(life(&s, P0), 19);
    assert_eq!(life(&s, P1), 19);
}

// ----- Boon of Erebos -----

#[test]
fn boon_of_erebos_pumps_regenerates_and_costs_2_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BOON_OF_EREBOS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &BOON_OF_EREBOS, vec![obj(b)]));
    assert_eq!(s.power(b), Some(4));
    assert_eq!(life(&s, P0), 18);
    // The regeneration shield saves it from lethal damage.
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(b)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn boon_of_erebos_costs_no_life_when_its_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BOON_OF_EREBOS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &BOON_OF_EREBOS, vec![obj(b)]);
    // Respond: P1 kills their own creature with the Bolt.
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast_from(&s, P1, bolt, vec![obj(b)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert_eq!(life(&s, P0), 20, "the spell was countered on resolution");
}

// ----- Cutthroat Maneuver -----

#[test]
fn cutthroat_maneuver_pumps_two_creatures_and_gives_lifelink() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, ALPINE_GRIZZLY])
            .hand(P0, &[CUTTHROAT_MANEUVER]),
        P0,
        "{3}{B}",
    )
    .build();
    let a = bf(&s, P0, &BEAR_CUB);
    let b = bf(&s, P0, &ALPINE_GRIZZLY);
    let s = settle(&cast_pool(&s, &CUTTHROAT_MANEUVER, vec![obj(a), obj(b)]));
    assert_eq!(s.power(a), Some(3));
    assert_eq!(s.toughness(b), Some(3));
    assert!(s.has_keyword(a, Keyword::Lifelink));
    assert!(s.has_keyword(b, Keyword::Lifelink));
}

#[test]
fn cutthroat_maneuver_takes_up_to_two_targets() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, ALPINE_GRIZZLY, HILL_GIANT])
            .hand(P0, &[CUTTHROAT_MANEUVER]),
        P0,
        "{3}{B}",
    )
    .build();
    let ids: Vec<_> = s.permanents().map(|o| obj(o.id)).collect();
    assert!(try_cast(&s, P0, &CUTTHROAT_MANEUVER, ids, Payment::from_pool()).is_err());
    let one = vec![ids_first(&s)];
    let s = settle(&cast_pool(&s, &CUTTHROAT_MANEUVER, one));
    assert_eq!(
        count_named(&s, P0, "Bear Cub") + count_named(&s, P0, "Alpine Grizzly"),
        2
    );
}

fn ids_first(s: &GameState) -> Target {
    obj(s.permanents().next().unwrap().id)
}

// ----- Dark Betrayal -----

#[test]
fn dark_betrayal_destroys_only_black_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[FELHIDE_MINOTAUR, BEAR_CUB])
        .hand(P0, &[DARK_BETRAYAL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let green = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &DARK_BETRAYAL,
            vec![obj(green)],
            Payment::from_pool()
        )
        .is_err()
    );
    let m = bf(&s, P1, &FELHIDE_MINOTAUR);
    let s = settle(&cast_pool(&s, &DARK_BETRAYAL, vec![obj(m)]));
    assert!(s.find_on_battlefield(P1, &FELHIDE_MINOTAUR).is_none());
}

// ----- Disciple of Phenax -----

#[test]
fn disciple_of_phenax_makes_the_player_reveal_devotion_cards() {
    // Devotion: the Disciple's {B}{B} only = 2.
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[DISCIPLE_OF_PHENAX])
            .hand(P1, &[BEAR_CUB, HILL_GIANT, ALPINE_GRIZZLY]),
        P0,
        "{2}{B}{B}",
    )
    .build();
    let s = cast_pool(&s, &DISCIPLE_OF_PHENAX, vec![]);
    let s = resolve_top(&s);
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // Player 1 picks two cards to reveal.
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })),
        "{:?}",
        s.pending
    );
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0], hand[1]]);
    // P0 picks one of the revealed cards to be discarded.
    let s = choose(&s, P0, vec![hand[1]]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.player(P1).hand.contains(&hand[0]));
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

// ----- Erebos, God of the Dead -----

#[test]
fn erebos_is_not_a_creature_below_five_devotion() {
    let s = Scenario::new()
        .battlefield(P0, &[EREBOS_GOD_OF_THE_DEAD])
        .build();
    let e = bf(&s, P0, &EREBOS_GOD_OF_THE_DEAD);
    assert!(!s.is_creature(e));
    assert!(s.has_keyword(e, Keyword::Indestructible));
}

#[test]
fn erebos_is_a_creature_at_devotion_five() {
    // Erebos {B} + Insatiable Harpy {B}{B} + Felhide {B} + Agent {B}{B}.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EREBOS_GOD_OF_THE_DEAD, INSATIABLE_HARPY, AGENT_OF_THE_FATES],
        )
        .build();
    let e = bf(&s, P0, &EREBOS_GOD_OF_THE_DEAD);
    assert!(s.is_creature(e));
    assert_eq!(s.power(e), Some(5));
}

#[test]
fn erebos_draws_for_mana_and_life() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[EREBOS_GOD_OF_THE_DEAD])
            .library(P0, &[PLAINS, PLAINS]),
        P0,
        "{1}{B}",
    )
    .build();
    let e = bf(&s, P0, &EREBOS_GOD_OF_THE_DEAD);
    let i = ability_index(&s, e, "Draw a card");
    let pay = Payment {
        additional: vec![],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, e, i, vec![], pay).unwrap());
    assert_eq!(life(&s, P0), 18);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn erebos_stops_opponents_gaining_life() {
    let s = Scenario::new()
        .battlefield(P0, &[EREBOS_GOD_OF_THE_DEAD, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[PHARIKAS_CURE])
        .active_player(P1)
        .mana(P1, ManaType::Black, 2)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P1,
        &PHARIKAS_CURE,
        vec![obj(mine)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(
        life(&s, P1),
        20,
        "an opponent of Erebos's controller gains no life"
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

#[test]
fn erebos_lets_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[EREBOS_GOD_OF_THE_DEAD])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PHARIKAS_CURE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &PHARIKAS_CURE, vec![obj(theirs)]));
    assert_eq!(life(&s, P0), 22);
}

// ----- Felhide Minotaur -----

#[test]
fn felhide_minotaur_is_a_2_3() {
    let (s, id) = cast_creature(&FELHIDE_MINOTAUR, "{2}{B}");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
}

// ----- Fleshmad Steed -----

#[test]
fn fleshmad_steed_taps_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FLESHMAD_STEED])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let steed = bf(&s, P0, &FLESHMAD_STEED);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(!s.object(steed).unwrap().tapped);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(s.object(steed).unwrap().tapped);
}

#[test]
fn fleshmad_steed_taps_when_it_is_not_the_one_dying_only() {
    // Its own death doesn't matter ("another"); a token nothing to check:
    // the Steed alone dying leaves no tapped Steed.
    let s = Scenario::new()
        .battlefield(P0, &[FLESHMAD_STEED, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let steed = bf(&s, P0, &FLESHMAD_STEED);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(steed)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FLESHMAD_STEED).is_none());
    assert!(s.pending.is_none());
}

// ----- Hythonia the Cruel -----

#[test]
fn hythonia_monstrosity_destroys_all_non_gorgons() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[HYTHONIA_THE_CRUEL, BEAR_CUB, KEEPSAKE_GORGON])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
        "{6}{B}{B}",
    )
    .build();
    let h = bf(&s, P0, &HYTHONIA_THE_CRUEL);
    let i = ability_index(&s, h, "Monstrosity");
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(h), Some(7));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &KEEPSAKE_GORGON).is_some());
    assert!(s.find_on_battlefield(P0, &HYTHONIA_THE_CRUEL).is_some());
}

#[test]
fn hythonia_monstrosity_only_works_once() {
    let s = pool_for(
        pool_for(
            Scenario::new()
                .battlefield(P0, &[HYTHONIA_THE_CRUEL])
                .battlefield(P1, &[BEAR_CUB]),
            P0,
            "{6}{B}{B}",
        ),
        P0,
        "{6}{B}{B}",
    )
    .build();
    let h = bf(&s, P0, &HYTHONIA_THE_CRUEL);
    let i = ability_index(&s, h, "Monstrosity");
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.power(h), Some(7));
    // Already monstrous: no more counters, no second trigger.
    let s = settle(&activate(&s, P0, h, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(h), Some(7));
}

fn try_targets(s: &GameState, t: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: t,
        },
        &ApplyFlags::NONE,
    )
}

fn p1p1(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ----- Insatiable Harpy -----

#[test]
fn insatiable_harpy_flies_and_has_lifelink() {
    let (s, id) = cast_creature(&INSATIABLE_HARPY, "{2}{B}{B}");
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

// ----- Keepsake Gorgon -----

#[test]
fn keepsake_gorgon_monstrosity_destroys_a_non_gorgon_opponent_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[KEEPSAKE_GORGON])
            .battlefield(P1, &[BEAR_CUB, HYTHONIA_THE_CRUEL]),
        P0,
        "{5}{B}{B}",
    )
    .build();
    let g = bf(&s, P0, &KEEPSAKE_GORGON);
    let i = ability_index(&s, g, "Monstrosity");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(p1p1(&s, g), 1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A Gorgon is not a legal target.
    let hy = bf(&s, P1, &HYTHONIA_THE_CRUEL);
    assert!(try_targets(&s, vec![obj(hy)]).is_err());
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&targets(&s, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HYTHONIA_THE_CRUEL).is_some());
}

// ----- Lash of the Whip -----

#[test]
fn lash_of_the_whip_gives_minus_four() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB, HYTHONIA_THE_CRUEL])
            .hand(P0, &[LASH_OF_THE_WHIP]),
        P0,
        "{4}{B}",
    )
    .build();
    let hy = bf(&s, P1, &HYTHONIA_THE_CRUEL);
    let s = settle(&cast_pool(&s, &LASH_OF_THE_WHIP, vec![obj(hy)]));
    assert_eq!((s.power(hy), s.toughness(hy)), (Some(0), Some(2)));
}

// ----- Loathsome Catoblepas -----

#[test]
fn loathsome_catoblepas_must_be_blocked_after_its_ability() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[LOATHSOME_CATOBLEPAS])
            .battlefield(P1, &[BEAR_CUB]),
        P0,
        "{2}{G}",
    )
    .build();
    let c = bf(&s, P0, &LOATHSOME_CATOBLEPAS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, c, "must be blocked");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[c], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bear, c)]).is_ok());
}

#[test]
fn loathsome_catoblepas_need_not_be_blocked_without_its_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[LOATHSOME_CATOBLEPAS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let c = bf(&s, P0, &LOATHSOME_CATOBLEPAS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[c], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_ok());
}

#[test]
fn loathsome_catoblepas_dies_and_shrinks_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LOATHSOME_CATOBLEPAS, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &LOATHSOME_CATOBLEPAS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let mine = bf(&s, P0, &BEAR_CUB);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![obj(c)], Payment::from_pool()).unwrap());
    // Only an opponent's creature is a legal target.
    assert!(try_targets(&s, vec![obj(mine)]).is_err());
    let s = settle(&targets(&s, vec![obj(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

// ----- March of the Returned -----

#[test]
fn march_of_the_returned_returns_up_to_two_creature_cards() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[BEAR_CUB, HILL_GIANT, SWAMP])
            .hand(P0, &[MARCH_OF_THE_RETURNED]),
        P0,
        "{3}{B}",
    )
    .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    // A land isn't a legal target, nor is a third target.
    assert!(
        try_cast(
            &s,
            P0,
            &MARCH_OF_THE_RETURNED,
            vec![obj(swamp)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(
        &s,
        &MARCH_OF_THE_RETURNED,
        vec![obj(bear), obj(giant)],
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(in_graveyard(&s, P0, &SWAMP));
}

#[test]
fn march_of_the_returned_may_return_just_one() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[BEAR_CUB, HILL_GIANT])
            .hand(P0, &[MARCH_OF_THE_RETURNED]),
        P0,
        "{3}{B}",
    )
    .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast_pool(&s, &MARCH_OF_THE_RETURNED, vec![obj(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(in_graveyard(&s, P0, &HILL_GIANT));
}

// ----- Mogis's Marauder -----

#[test]
fn mogiss_marauder_gives_intimidate_and_haste_to_up_to_x_creatures() {
    // Devotion: the Marauder's {B} plus Felhide Minotaur's {B} = 2.
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[FELHIDE_MINOTAUR, BEAR_CUB, ALPINE_GRIZZLY])
            .hand(P0, &[MOGISS_MARAUDER]),
        P0,
        "{2}{B}",
    )
    .build();
    let a = bf(&s, P0, &BEAR_CUB);
    let b = bf(&s, P0, &ALPINE_GRIZZLY);
    let c = bf(&s, P0, &FELHIDE_MINOTAUR);
    let s = resolve_top(&cast_pool(&s, &MOGISS_MARAUDER, vec![]));
    // Three targets is more than X = 2.
    assert!(try_targets(&s, vec![obj(a), obj(b), obj(c)]).is_err());
    let s = settle(&targets(&s, vec![obj(a), obj(b)]));
    for id in [a, b] {
        assert!(s.has_keyword(id, Keyword::Intimidate));
        assert!(s.has_keyword(id, Keyword::Haste));
    }
    assert!(!s.has_keyword(c, Keyword::Intimidate));
}

// ----- Ordeal of Erebos -----

#[test]
fn ordeal_of_erebos_third_counter_sacrifices_it_and_discards_two() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ORDEAL_OF_EREBOS, P0, &BEAR_CUB)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P1, &[BEAR_CUB, HILL_GIANT, PLAINS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&s);
    assert_eq!(p1p1(&s, bear), 3);
    assert!(in_graveyard(&s, P0, &ORDEAL_OF_EREBOS));
    let s = targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0], hand[1]]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

#[test]
fn ordeal_of_erebos_stays_below_three_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ORDEAL_OF_EREBOS, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&s);
    assert_eq!(p1p1(&s, bear), 1);
    assert!(s.find_on_battlefield(P0, &ORDEAL_OF_EREBOS).is_some());
    assert!(s.stack.is_empty());
}

// ----- Pharika's Cure -----

#[test]
fn pharikas_cure_damages_a_creature_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PHARIKAS_CURE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &PHARIKAS_CURE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(&s, &PHARIKAS_CURE, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(life(&s, P0), 22);
}

// ----- Rescue from the Underworld -----

fn rescue_position() -> GameState {
    pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .graveyard(P0, &[HILL_GIANT])
            .hand(P0, &[RESCUE_FROM_THE_UNDERWORLD])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{4}{B}",
    )
    .build()
}

fn to_my_next_upkeep(s: &GameState) -> GameState {
    let start = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > start
            && s.turn.step == Step::Upkeep
            && s.turn.active_player == P0
            && !s.stack.is_empty()
    })
}

#[test]
fn rescue_from_the_underworld_returns_both_creatures_next_upkeep() {
    let s = rescue_position();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &RESCUE_FROM_THE_UNDERWORLD).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![obj(giant)], pay).unwrap();
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_none(),
        "sacrificed as a cost"
    );
    let s = settle(&s);
    // The spell is exiled as it resolves; nothing has returned yet.
    assert!(!in_graveyard(&s, P0, &RESCUE_FROM_THE_UNDERWORLD));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let s = to_my_next_upkeep(&s);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn rescue_from_the_underworld_needs_a_creature_to_sacrifice() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[HILL_GIANT])
            .hand(P0, &[RESCUE_FROM_THE_UNDERWORLD]),
        P0,
        "{4}{B}",
    )
    .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RESCUE_FROM_THE_UNDERWORLD,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Returned Phalanx -----

#[test]
fn returned_phalanx_can_attack_only_after_its_ability() {
    let s = pool_for(
        Scenario::new().battlefield(P0, &[RETURNED_PHALANX]),
        P0,
        "{1}{U}",
    )
    .build();
    let p = bf(&s, P0, &RETURNED_PHALANX);
    let i = ability_index(&s, p, "attack this turn");
    let attackers =
        to_declare_attackers(&Scenario::new().battlefield(P0, &[RETURNED_PHALANX]).build());
    assert!(try_declare_attack(&attackers, P0, &[p_of(&attackers)], P1).is_err());
    let s = settle(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    // Back to the declare-attackers decision with the ability resolved.
    assert!(s.has_keyword(p, Keyword::Defender));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[p], P1).is_ok());
}

fn p_of(s: &GameState) -> ObjectId {
    bf(s, P0, &RETURNED_PHALANX)
}

// ----- Scourgemark -----

#[test]
fn scourgemark_draws_a_card_and_gives_plus_one_power() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[SCOURGEMARK])
            .library(P0, &[PLAINS, PLAINS]),
        P0,
        "{1}{B}",
    )
    .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SCOURGEMARK, vec![obj(bear)]));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
}

// ----- Sip of Hemlock -----

#[test]
fn sip_of_hemlock_destroys_and_costs_two_life() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[SIP_OF_HEMLOCK]),
        P0,
        "{4}{B}{B}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &SIP_OF_HEMLOCK, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn sip_of_hemlock_still_costs_life_when_the_creature_regenerates() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[SIP_OF_HEMLOCK])
            .hand(P1, &[BOON_OF_EREBOS])
            .mana(P1, ManaType::Black, 1),
        P0,
        "{4}{B}{B}",
    )
    .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &SIP_OF_HEMLOCK, vec![obj(bear)]);
    let s = act(&s, GameAction::pass(P0));
    let boon = s.find_in_hand(P1, &BOON_OF_EREBOS).unwrap();
    let s = cast_from(&s, P1, boon, vec![obj(bear)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "regenerated"
    );
    assert_eq!(life(&s, P1), 20 - 2 - 2);
}

// ----- Thoughtseize -----

#[test]
fn thoughtseize_discards_a_nonland_card_and_costs_two_life() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHTSEIZE])
        .hand(P1, &[PLAINS, BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast_pool(&s, &THOUGHTSEIZE, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // The land isn't a choice; pick the Bear.
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.find_in_hand(P1, &PLAINS).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(life(&s, P0), 18);
}

#[test]
fn thoughtseize_costs_life_even_with_no_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHTSEIZE])
        .hand(P1, &[PLAINS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast_pool(&s, &THOUGHTSEIZE, vec![Target::Player(P1)]));
    assert!(s.find_in_hand(P1, &PLAINS).is_some());
    assert_eq!(life(&s, P0), 18);
}

// ----- Tormented Hero -----

#[test]
fn tormented_hero_enters_tapped() {
    let (s, id) = cast_creature(&TORMENTED_HERO, "{B}");
    assert!(s.object(id).unwrap().tapped);
}

#[test]
fn tormented_hero_heroic_drains_one() {
    let s = Scenario::new()
        .battlefield(P0, &[TORMENTED_HERO])
        .hand(P0, &[BOON_OF_EREBOS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let h = bf(&s, P0, &TORMENTED_HERO);
    let s = settle(&cast_pool(&s, &BOON_OF_EREBOS, vec![obj(h)]));
    assert_eq!(life(&s, P1), 19);
    // Boon costs 2 life; the drain gains 1.
    assert_eq!(life(&s, P0), 20 - 2 + 1);
}

// ----- Viper's Kiss -----

#[test]
fn vipers_kiss_shrinks_and_stops_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P1, &[KEEPSAKE_GORGON])
        .hand(P0, &[VIPERS_KISS])
        .active_player(P0)
        .mana(P0, ManaType::Black, 1)
        .build();
    let g = bf(&s, P1, &KEEPSAKE_GORGON);
    let s = settle(&cast_pool(&s, &VIPERS_KISS, vec![obj(g)]));
    assert_eq!((s.power(g), s.toughness(g)), (Some(1), Some(4)));
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[KEEPSAKE_GORGON])
            .attached(P0, &VIPERS_KISS, P1, &KEEPSAKE_GORGON)
            .active_player(P1),
        P1,
        "{5}{B}{B}",
    )
    .build();
    let g = bf(&s, P1, &KEEPSAKE_GORGON);
    let i = ability_index(&s, g, "Monstrosity");
    assert!(activate(&s, P1, g, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn vipers_kiss_can_only_enchant_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[VIPERS_KISS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let land = bf(&s, P1, &SWAMP);
    assert!(try_cast(&s, P0, &VIPERS_KISS, vec![obj(land)], Payment::from_pool()).is_err());
}

// ----- Whip of Erebos -----

#[test]
fn whip_of_erebos_gives_lifelink_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIP_OF_EREBOS, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(mine, Keyword::Lifelink));
    assert!(!s.has_keyword(theirs, Keyword::Lifelink));
}

#[test]
fn whip_of_erebos_reanimates_with_haste_and_exiles_it_at_end_of_turn() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[WHIP_OF_EREBOS])
            .graveyard(P0, &[BEAR_CUB]),
        P0,
        "{2}{B}{B}",
    )
    .build();
    let w = bf(&s, P0, &WHIP_OF_EREBOS);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, w, "Return target");
    let s = settle(&activate(&s, P0, w, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    let b = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(b, Keyword::Haste));
    assert!(s.has_keyword(b, Keyword::Lifelink));
    let s = through_end_step(&s);
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::Cleanup || s.stack.is_empty()
    }));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(
        !in_graveyard(&s, P0, &BEAR_CUB),
        "exiled, not in the graveyard"
    );
    assert!(!exiled_owned_by(&s, P0).is_empty());
}

#[test]
fn whip_of_erebos_exiles_the_creature_instead_of_it_dying() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[WHIP_OF_EREBOS])
            .graveyard(P0, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1),
        P0,
        "{2}{B}{B}",
    )
    .build();
    let w = bf(&s, P0, &WHIP_OF_EREBOS);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, w, "Return target");
    let s = settle(&activate(&s, P0, w, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    let b = bf(&s, P0, &BEAR_CUB);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(b)], Payment::from_pool()).unwrap());
    assert!(!in_graveyard(&s, P0, &BEAR_CUB));
    assert!(!exiled_owned_by(&s, P0).is_empty());
}

#[test]
fn whip_of_erebos_is_sorcery_speed() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[WHIP_OF_EREBOS])
            .graveyard(P0, &[BEAR_CUB])
            .active_player(P1),
        P0,
        "{2}{B}{B}",
    )
    .build();
    let w = bf(&s, P0, &WHIP_OF_EREBOS);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, w, "Return target");
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, w, i, vec![obj(bear)], Payment::from_pool()).is_err());
}
