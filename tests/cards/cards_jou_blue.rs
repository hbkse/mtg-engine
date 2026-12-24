//! Behaviour tests for the blue Journey into Nyx (JOU) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Hypnotic Siren -----

#[test]
fn hypnotic_siren_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&HYPNOTIC_SIREN, "{5}{U}{U}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 1));
    assert_eq!(s.toughness(bear), Some(2 + 1));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn hypnotic_siren_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&HYPNOTIC_SIREN, "{U}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(1));
    assert_eq!(s.toughness(id), Some(1));
    assert!(s.has_keyword(id, Keyword::Flying));
}

// ----- Crystalline Nautilus -----

#[test]
fn crystalline_nautilus_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&CRYSTALLINE_NAUTILUS, "{3}{U}{U}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 4));
    assert_eq!(s.toughness(bear), Some(2 + 4));
}

#[test]
fn crystalline_nautilus_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&CRYSTALLINE_NAUTILUS, "{2}{U}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(4));
    assert_eq!(s.toughness(id), Some(4));
}

// Hypnotic Siren: you control enchanted creature.
#[test]
fn hypnotic_siren_bestowed_steals_the_creature() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[HYPNOTIC_SIREN]),
        P0,
        "{5}{U}{U}",
    )
    .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &HYPNOTIC_SIREN, bear);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert_eq!(s.power(bear), Some(3));
}

#[test]
fn hypnotic_siren_control_ends_when_it_stops_being_an_aura() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[HYPNOTIC_SIREN, MURDER]),
        P0,
        "{5}{U}{U}{1}{B}{B}",
    )
    .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &HYPNOTIC_SIREN, bear);
    // Murder the stolen creature: the Siren stays as a creature.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let siren = s
        .find_on_battlefield(P0, &HYPNOTIC_SIREN)
        .expect("Siren stays");
    assert!(s.is_creature(siren));
    assert_eq!(s.object(siren).unwrap().attached_to, None);
    assert_eq!(s.power(siren), Some(1));
}

#[test]
fn hypnotic_siren_as_a_creature_steals_nothing() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[HYPNOTIC_SIREN]),
        P0,
        "{U}",
    )
    .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_stack(&cast(&s, P0, &HYPNOTIC_SIREN, vec![], Payment::from_pool()));
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

// Crystalline Nautilus: sacrifice it when it becomes the target of a spell
// or ability; the enchanted creature has the same ability.
#[test]
fn crystalline_nautilus_bestowed_creature_is_sacrificed_when_targeted() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[CRYSTALLINE_NAUTILUS, GIANT_GROWTH]),
        P0,
        "{3}{U}{U}{G}",
    )
    .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &CRYSTALLINE_NAUTILUS, bear);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    // The Nautilus stays, a creature again.
    let n = s.find_on_battlefield(P0, &CRYSTALLINE_NAUTILUS).unwrap();
    assert!(s.is_creature(n));
}

#[test]
fn crystalline_nautilus_as_a_creature_is_sacrificed_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYSTALLINE_NAUTILUS])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let n = s.find_on_battlefield(P0, &CRYSTALLINE_NAUTILUS).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(n)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &CRYSTALLINE_NAUTILUS).is_none());
}

// ----- Shared helpers -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Casts Aerial Formation ({U}) at `target` (a spell that targets it).
fn target_with_a_spell(s: &GameState, target: ObjectId) -> GameState {
    cast_pool(s, &AERIAL_FORMATION, vec![obj(target)])
}

// ----- Aerial Formation -----

#[test]
fn aerial_formation_pumps_and_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AERIAL_FORMATION])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&target_with_a_spell(&s, bear));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn aerial_formation_costs_2u_more_per_extra_target() {
    let two = |mana: &str| {
        pool_for(
            Scenario::new()
                .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
                .hand(P0, &[AERIAL_FORMATION]),
            P0,
            mana,
        )
        .build()
    };
    let s = two("{2}{U}");
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let both = vec![obj(bears[0]), obj(bears[1])];
    assert!(
        try_cast(
            &s,
            P0,
            &AERIAL_FORMATION,
            both.clone(),
            Payment::from_pool()
        )
        .is_err()
    );
    let s = two("{2}{U}{U}");
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&cast_pool(
        &s,
        &AERIAL_FORMATION,
        vec![obj(bears[0]), obj(bears[1])],
    ));
    for b in bears {
        assert_eq!((s.power(b), s.toughness(b)), (Some(3), Some(3)));
        assert!(s.has_keyword(b, Keyword::Flying));
    }
}

#[test]
fn aerial_formation_can_have_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[AERIAL_FORMATION])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = settle(&cast_pool(&s, &AERIAL_FORMATION, vec![]));
    assert!(s.stack.is_empty());
}

// ----- Battlefield Thaumaturge -----

#[test]
fn battlefield_thaumaturge_reduces_generic_mana_per_creature_targeted() {
    // Two targets: {U} + {2}{U} = {2}{U}{U}, less two generic: {U}{U}.
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_THAUMATURGE, BEAR_CUB])
        .hand(P0, &[AERIAL_FORMATION])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let t = bf(&s, P0, &BATTLEFIELD_THAUMATURGE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &AERIAL_FORMATION, vec![obj(t), obj(bear)]);
    // The heroic trigger and the spell: both resolve.
    let s = settle(&s);
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(t, Keyword::Flying));
}

// Ruling: only the generic part of the cost can be reduced.
#[test]
fn battlefield_thaumaturge_doesnt_reduce_coloured_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_THAUMATURGE])
        .hand(P0, &[AERIAL_FORMATION])
        .build();
    let t = bf(&s, P0, &BATTLEFIELD_THAUMATURGE);
    assert!(
        try_cast(
            &s,
            P0,
            &AERIAL_FORMATION,
            vec![obj(t)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn battlefield_thaumaturge_counts_each_creature_once_and_only_creatures() {
    // Two targets, one of them a player-less pair: a Hubris (two generic... no
    // generic: {1}{U}) at one creature costs {U} only.
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_THAUMATURGE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HUBRIS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &HUBRIS, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn battlefield_thaumaturge_doesnt_reduce_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_THAUMATURGE])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

#[test]
fn battlefield_thaumaturge_heroic_gains_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFIELD_THAUMATURGE])
        .hand(P0, &[AERIAL_FORMATION])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let t = bf(&s, P0, &BATTLEFIELD_THAUMATURGE);
    assert!(!s.has_keyword(t, Keyword::Hexproof));
    let s = resolve_top(&target_with_a_spell(&s, t));
    assert!(s.has_keyword(t, Keyword::Hexproof));
}

// ----- Cloaked Siren -----

#[test]
fn cloaked_siren_has_flash_and_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[CLOAKED_SIREN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast_pool(&s, &CLOAKED_SIREN, vec![]));
    let siren = bf(&s, P0, &CLOAKED_SIREN);
    assert!(s.has_keyword(siren, Keyword::Flying));
    assert_eq!((s.power(siren), s.toughness(siren)), (Some(3), Some(2)));
}

// ----- Countermand -----

#[test]
fn countermand_counters_a_spell_and_mills_its_controller_four() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[COUNTERMAND])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast_pool(&s, &COUNTERMAND, vec![obj(bolt)]));
    assert_eq!(s.player(P0).life, 20, "the Bolt was countered");
    assert_eq!(s.player(P1).library.len(), 6, "its controller milled four");
    assert_eq!(s.player(P0).library.len(), 10);
}

// Ruling: an uncounterable spell isn't countered but its controller still mills.
#[test]
fn countermand_mills_even_when_the_spell_cant_be_countered() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[INESCAPABLE_BLAZE])
        .hand(P0, &[COUNTERMAND])
        .unknown_library(P1, 10)
        .mana(P1, ManaType::Red, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P1,
        &INESCAPABLE_BLAZE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let blaze = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast_pool(&s, &COUNTERMAND, vec![obj(blaze)]));
    assert_eq!(s.player(P0).life, 20 - 6, "it resolved");
    assert_eq!(s.player(P1).library.len(), 6);
}

// A copy of a spell's controller is milled too (targets any spell, own too).
#[test]
fn countermand_can_counter_your_own_spell() {
    let s = Scenario::new()
        .hand(P0, &[COUNTERMAND, MORTALS_ARDOR])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast_pool(&s, &MORTALS_ARDOR, vec![obj(bear)]);
    let ardor = s.stack[0].source_object();
    let s = settle(&cast_pool(&s, &COUNTERMAND, vec![obj(ardor)]));
    assert_eq!(s.player(P0).library.len(), 6);
    assert_eq!(s.power(bear), Some(2));
}

// ----- Dakra Mystic -----

fn dakra_mystic_activated() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DAKRA_MYSTIC])
        .library(P0, &[BEAR_CUB, ISLAND])
        .library(P1, &[LIGHTNING_BOLT, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let m = bf(&s, P0, &DAKRA_MYSTIC);
    let i = ability_index(&s, m, "reveals the top card");
    resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap())
}

#[test]
fn dakra_mystic_may_put_the_revealed_cards_into_graveyards() {
    let s = dakra_mystic_activated();
    // A choice between milling and drawing: mill.
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

#[test]
fn dakra_mystic_otherwise_each_player_draws_the_revealed_card() {
    let s = dakra_mystic_activated();
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
}

// ----- Font of Fortunes -----

#[test]
fn font_of_fortunes_sacrifices_to_draw_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FONT_OF_FORTUNES])
        .library(P0, &[BEAR_CUB, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let f = bf(&s, P0, &FONT_OF_FORTUNES);
    let i = ability_index(&s, f, "Draw two cards");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(f).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Godhunter Octopus -----

fn octopus_attack(defender_board: &[OracleId]) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .battlefield(P0, &[GODHUNTER_OCTOPUS])
        .battlefield(P1, defender_board)
        .build();
    let o = bf(&s, P0, &GODHUNTER_OCTOPUS);
    let s = to_declare_attackers(&s);
    try_declare_attack(&s, P0, &[o], P1)
}

#[test]
fn godhunter_octopus_cant_attack_without_an_enchantment() {
    assert!(octopus_attack(&[BEAR_CUB]).is_err());
    assert!(octopus_attack(&[]).is_err());
}

#[test]
fn godhunter_octopus_attacks_a_player_with_an_enchantment() {
    assert!(octopus_attack(&[GLORIOUS_ANTHEM]).is_ok());
    // An enchantment creature is an enchantment.
    assert!(octopus_attack(&[NYX_FLEECE_RAM]).is_ok());
}

#[test]
fn godhunter_octopus_attacks_a_player_with_an_enchanted_permanent() {
    // Their creature carries an Aura that P0 controls.
    let s = Scenario::new()
        .battlefield(P0, &[GODHUNTER_OCTOPUS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &PACIFISM, P1, &BEAR_CUB)
        .build();
    let o = bf(&s, P0, &GODHUNTER_OCTOPUS);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[o], P1).is_ok());
}

#[test]
fn godhunter_octopus_own_enchantments_dont_count() {
    let s = Scenario::new()
        .battlefield(P0, &[GODHUNTER_OCTOPUS, GLORIOUS_ANTHEM])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let o = bf(&s, P0, &GODHUNTER_OCTOPUS);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[o], P1).is_err());
}

// ----- Hour of Need -----

#[test]
fn hour_of_need_exiles_creatures_and_their_controllers_get_sphinxes() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[HOUR_OF_NEED]),
        P0,
        "{3}{U}{U}{U}{U}{U}{U}",
    )
    .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    // Three targets: {2}{U} + two times {1}{U}.
    let s = settle(&cast_pool(
        &s,
        &HOUR_OF_NEED,
        vec![obj(mine), obj(theirs[0]), obj(theirs[1])],
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(count_named(&s, P0, "Sphinx Token"), 1);
    assert_eq!(count_named(&s, P1, "Sphinx Token"), 2);
    let sphinx = s
        .permanents()
        .find(|o| o.card.name == "Sphinx Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(sphinx), s.toughness(sphinx)), (Some(4), Some(4)));
    assert!(s.has_keyword(sphinx, Keyword::Flying));
}

#[test]
fn hour_of_need_costs_1u_more_per_extra_target() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
            .hand(P0, &[HOUR_OF_NEED]),
        P0,
        "{2}{U}",
    )
    .build();
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &HOUR_OF_NEED,
            vec![obj(theirs[0]), obj(theirs[1])],
            Payment::from_pool()
        )
        .is_err()
    );
    // Zero targets is legal.
    let s = settle(&cast_pool(&s, &HOUR_OF_NEED, vec![]));
    assert!(s.stack.is_empty());
    assert_eq!(
        count_named(&s, P0, "Sphinx Token") + count_named(&s, P1, "Sphinx Token"),
        0
    );
}

// ----- Hubris -----

#[test]
fn hubris_returns_the_creature_and_its_auras_to_their_owners_hands() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &PACIFISM, P0, &BEAR_CUB)
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .hand(P0, &[HUBRIS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 0)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &HUBRIS, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
    assert!(s.find_in_hand(P1, &PACIFISM).is_some());
}

#[test]
fn hubris_leaves_other_auras_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .attached(P0, &PACIFISM, P0, &BEAR_CUB)
        .hand(P0, &[HUBRIS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    // Both Bear Cubs share an id: the Aura is on one of them.
    let enchanted = s.objects_matching(&ObjectFilter::creature().enchanted(true), P0, None)[0];
    let other = s
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .find(|b| *b != enchanted)
        .unwrap();
    let s = settle(&cast_pool(&s, &HUBRIS, vec![obj(other)]));
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_some());
    assert!(s.object(enchanted).is_some());
    assert!(s.object(other).is_none());
}

// ----- Interpret the Signs -----

#[test]
fn interpret_the_signs_draws_cards_equal_to_the_revealed_mana_value() {
    let s = pool_for(
        Scenario::new()
            .library(
                P0,
                &[BEAR_CUB, HILL_GIANT, LIGHTNING_BOLT, ISLAND, ISLAND, ISLAND],
            )
            .hand(P0, &[INTERPRET_THE_SIGNS]),
        P0,
        "{5}{U}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &INTERPRET_THE_SIGNS, vec![]));
    // Scry 3: keep them all in order.
    let s = keep_all(&s);
    // The Bear Cub ({1}{G}) is revealed: draw two cards.
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

#[test]
fn interpret_the_signs_draws_nothing_for_a_land() {
    let s = pool_for(
        Scenario::new()
            .library(P0, &[ISLAND, BEAR_CUB, LIGHTNING_BOLT, ISLAND])
            .hand(P0, &[INTERPRET_THE_SIGNS]),
        P0,
        "{5}{U}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &INTERPRET_THE_SIGNS, vec![]));
    let s = keep_all(&s);
    assert!(s.player(P0).hand.is_empty());
}

// ----- Kiora's Dismissal -----

#[test]
fn kioras_dismissal_returns_each_target_enchantment() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GLORIOUS_ANTHEM])
            .battlefield(P1, &[GLORIOUS_ANTHEM, PACIFISM])
            .hand(P0, &[KIORAS_DISMISSAL]),
        P0,
        "{U}{U}{U}",
    )
    .build();
    let mine = bf(&s, P0, &GLORIOUS_ANTHEM);
    let theirs = bf(&s, P1, &GLORIOUS_ANTHEM);
    // Two targets: {U} + {U}.
    let s = settle(&cast_pool(
        &s,
        &KIORAS_DISMISSAL,
        vec![obj(mine), obj(theirs)],
    ));
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_in_hand(P0, &GLORIOUS_ANTHEM).is_some());
    assert!(s.find_in_hand(P1, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn kioras_dismissal_costs_u_more_per_extra_target() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GLORIOUS_ANTHEM, GLORIOUS_ANTHEM])
            .hand(P0, &[KIORAS_DISMISSAL]),
        P0,
        "{U}",
    )
    .build();
    let anthems = s.find_all_on_battlefield(P0, &GLORIOUS_ANTHEM);
    assert!(
        try_cast(
            &s,
            P0,
            &KIORAS_DISMISSAL,
            vec![obj(anthems[0]), obj(anthems[1])],
            Payment::from_pool()
        )
        .is_err()
    );
    let creature = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[KIORAS_DISMISSAL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = bf(&creature, P0, &BEAR_CUB);
    assert!(
        try_cast(
            &creature,
            P0,
            &KIORAS_DISMISSAL,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Pin to the Earth -----

#[test]
fn pin_to_the_earth_gives_minus_six_power() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PIN_TO_THE_EARTH])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &PIN_TO_THE_EARTH, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2 - 6), Some(2)));
}

// ----- Polymorphous Rush -----

#[test]
fn polymorphous_rush_makes_each_target_a_copy_until_end_of_turn() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[POLYMORPHOUS_RUSH]),
        P0,
        "{3}{U}{U}",
    )
    .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_pool(
        &s,
        &POLYMORPHOUS_RUSH,
        vec![obj(bears[0]), obj(bears[1])],
    ));
    // Choose a creature on the battlefield (not targeted).
    let s = choose(&s, P0, vec![giant]);
    for b in &bears {
        assert_eq!(s.characteristics(*b).unwrap().name, "Hill Giant");
        assert_eq!((s.power(*b), s.toughness(*b)), (Some(3), Some(3)));
    }
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    for b in &bears {
        assert_eq!(s.characteristics(*b).unwrap().name, "Bear Cub");
    }
}

#[test]
fn polymorphous_rush_only_targets_your_creatures() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[POLYMORPHOUS_RUSH]),
        P0,
        "{2}{U}",
    )
    .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &POLYMORPHOUS_RUSH,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Pull from the Deep -----

#[test]
fn pull_from_the_deep_returns_an_instant_and_a_sorcery_and_exiles_itself() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[LIGHTNING_BOLT, DIVINATION, BEAR_CUB])
            .hand(P0, &[PULL_FROM_THE_DEEP]),
        P0,
        "{2}{U}{U}",
    )
    .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let div = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let s = settle(&cast_pool(
        &s,
        &PULL_FROM_THE_DEEP,
        vec![obj(bolt), obj(div)],
    ));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &DIVINATION).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &PULL_FROM_THE_DEEP).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn pull_from_the_deep_works_with_only_one_target() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[DIVINATION])
            .hand(P0, &[PULL_FROM_THE_DEEP]),
        P0,
        "{2}{U}{U}",
    )
    .build();
    let div = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let s = settle(&cast_pool(
        &s,
        &PULL_FROM_THE_DEEP,
        vec![Target::Unchosen, obj(div)],
    ));
    assert!(s.find_in_hand(P0, &DIVINATION).is_some());
}

#[test]
fn pull_from_the_deep_cant_return_a_second_sorcery() {
    let s = pool_for(
        Scenario::new()
            .graveyard(P0, &[DIVINATION, DIVINATION])
            .hand(P0, &[PULL_FROM_THE_DEEP]),
        P0,
        "{2}{U}{U}",
    )
    .build();
    let divs: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&DIVINATION))
        .collect();
    assert!(
        try_cast(
            &s,
            P0,
            &PULL_FROM_THE_DEEP,
            vec![obj(divs[0]), obj(divs[1])],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Riptide Chimera -----

fn chimera_upkeep(board: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, board)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    settle(&s)
}

#[test]
fn riptide_chimera_returns_an_enchantment_you_control_each_upkeep() {
    let s = chimera_upkeep(&[RIPTIDE_CHIMERA, GLORIOUS_ANTHEM]);
    // The player chooses: here the Anthem.
    let s = if s.pending.is_some() {
        let a = bf(&s, P0, &GLORIOUS_ANTHEM);
        choose(&s, P0, vec![a])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GLORIOUS_ANTHEM).is_some());
    assert!(s.find_on_battlefield(P0, &RIPTIDE_CHIMERA).is_some());
}

#[test]
fn riptide_chimera_must_return_itself_when_its_the_only_enchantment() {
    let s = chimera_upkeep(&[RIPTIDE_CHIMERA]);
    assert!(s.find_in_hand(P0, &RIPTIDE_CHIMERA).is_some());
}

#[test]
fn riptide_chimera_has_flying() {
    let (s, id) = cast_creature(&RIPTIDE_CHIMERA, "{2}{U}");
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(4)));
}

// ----- Rise of Eagles -----

#[test]
fn rise_of_eagles_creates_two_bird_enchantment_creatures_and_scries() {
    let s = pool_for(
        Scenario::new()
            .library(P0, &[BEAR_CUB, ISLAND])
            .hand(P0, &[RISE_OF_EAGLES]),
        P0,
        "{4}{U}{U}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &RISE_OF_EAGLES, vec![]));
    let s = keep_all(&s);
    let birds: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Bird Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(birds.len(), 2);
    for b in birds {
        assert!(s.has_keyword(b, Keyword::Flying));
        assert_eq!((s.power(b), s.toughness(b)), (Some(2), Some(2)));
        assert!(
            s.characteristics(b)
                .unwrap()
                .types
                .contains(&CardType::Enchantment)
        );
    }
}

// ----- Scourge of Fleets -----

fn scourge_enters(islands: usize) -> GameState {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &vec![ISLAND; islands])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT, NYX_FLEECE_RAM])
            .hand(P0, &[SCOURGE_OF_FLEETS]),
        P0,
        "{5}{U}{U}",
    )
    .build();
    settle(&cast_pool(&s, &SCOURGE_OF_FLEETS, vec![]))
}

#[test]
fn scourge_of_fleets_returns_opposing_creatures_with_toughness_x_or_less() {
    let s = scourge_enters(3);
    // X = 3: the Bear Cub (2) and the Hill Giant (3) go, the 0/5 Ram stays.
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &NYX_FLEECE_RAM).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    // Its controller's own creatures stay.
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn scourge_of_fleets_with_one_island_returns_only_toughness_one_or_less() {
    let s = scourge_enters(1);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

#[test]
fn scourge_of_fleets_with_no_islands_returns_nothing() {
    let s = scourge_enters(0);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Thassa's Devourer -----

#[test]
fn thassas_devourer_mills_when_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[THASSAS_DEVOURER])
        .hand(P0, &[GLORIOUS_ANTHEM])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast_pool(&s, &GLORIOUS_ANTHEM, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).library.len(), 4);
}

#[test]
fn thassas_devourer_triggers_for_itself() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[THASSAS_DEVOURER])
            .unknown_library(P0, 6),
        P0,
        "{4}{U}",
    )
    .build();
    let s = resolve_top(&cast_pool(&s, &THASSAS_DEVOURER, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn thassas_devourer_ignores_nonenchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[THASSAS_DEVOURER])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

// ----- Thassa's Ire -----

fn thassas_ire_on(tapped: bool, answers: &[usize]) -> bool {
    let s = Scenario::new()
        .battlefield(P0, &[THASSAS_IRE])
        .mana(P0, ManaType::Blue, 4);
    let s = if tapped {
        s.battlefield_tapped(P1, &[BEAR_CUB])
    } else {
        s.battlefield(P1, &[BEAR_CUB])
    }
    .build();
    let ire = bf(&s, P0, &THASSAS_IRE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, ire, "tap or untap");
    let mut s =
        resolve_top(&activate(&s, P0, ire, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    for a in answers {
        s = option(&s, P0, *a);
    }
    assert!(s.pending.is_none());
    s.object(bear).unwrap().tapped
}

#[test]
fn thassas_ire_may_tap_a_creature() {
    assert!(thassas_ire_on(false, &[1, 0]));
}

#[test]
fn thassas_ire_may_untap_a_creature() {
    assert!(!thassas_ire_on(true, &[1, 1]));
}

#[test]
fn thassas_ire_may_do_neither() {
    assert!(!thassas_ire_on(false, &[0]));
    assert!(thassas_ire_on(true, &[0]));
}

// ----- Triton Cavalry -----

fn cavalry_targeted(answer: usize) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[TRITON_CAVALRY, GLORIOUS_ANTHEM])
        .battlefield(P1, &[PACIFISM])
        .hand(P0, &[AERIAL_FORMATION])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let c = bf(&s, P0, &TRITON_CAVALRY);
    let anthem = bf(&s, P0, &GLORIOUS_ANTHEM);
    let s = target_with_a_spell(&s, c);
    let s = choose_targets(&s, P0, vec![obj(anthem)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, answer);
    settle(&s)
}

#[test]
fn triton_cavalry_may_return_a_target_enchantment() {
    let s = cavalry_targeted(1);
    assert!(s.find_in_hand(P0, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn triton_cavalry_may_decline() {
    let s = cavalry_targeted(0);
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
}

#[test]
fn triton_cavalry_can_return_an_opponents_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[TRITON_CAVALRY])
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .hand(P0, &[AERIAL_FORMATION])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let c = bf(&s, P0, &TRITON_CAVALRY);
    let theirs = bf(&s, P1, &GLORIOUS_ANTHEM);
    let s = target_with_a_spell(&s, c);
    let s = choose_targets(&s, P0, vec![obj(theirs)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P1, &GLORIOUS_ANTHEM).is_some());
}

// ----- Triton Shorestalker -----

#[test]
fn triton_shorestalker_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[TRITON_SHORESTALKER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let t = bf(&s, P0, &TRITON_SHORESTALKER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[t], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bear, t)]).is_err());
}

// ----- War-Wing Siren -----

#[test]
fn war_wing_siren_grows_when_targeted_by_your_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_WING_SIREN, BEAR_CUB])
        .hand(P0, &[AERIAL_FORMATION, AERIAL_FORMATION])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let siren = bf(&s, P0, &WAR_WING_SIREN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = settle(&target_with_a_spell(&s, bear));
    assert_eq!(plus_counters(&s, siren), 0);
    let s = settle(&target_with_a_spell(&s, siren));
    assert_eq!(plus_counters(&s, siren), 1);
    // 1/3 with a counter and Aerial Formation's +1/+1.
    assert_eq!((s.power(siren), s.toughness(siren)), (Some(3), Some(5)));
    assert!(s.has_keyword(siren, Keyword::Flying));
}

// ----- Whitewater Naiads -----

#[test]
fn whitewater_naiads_makes_a_creature_unblockable_when_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[WHITEWATER_NAIADS, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GLORIOUS_ANTHEM])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .next()
        .unwrap();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &GLORIOUS_ANTHEM, vec![]));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, bear)]).is_err());
}

#[test]
fn whitewater_naiads_the_effect_lasts_only_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WHITEWATER_NAIADS, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GLORIOUS_ANTHEM])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_all_on_battlefield(P0, &BEAR_CUB)[0];
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &GLORIOUS_ANTHEM, vec![]));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = settle(&s);
    // Two turns later it can be blocked again.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(theirs, bear)]).is_ok());
}

// ----- Daring Thief -----

/// P0's tapped Daring Thief untaps in P0's untap step (turn 3); the
/// exchange trigger is on the stack at the upkeep.
fn daring_thief_untaps(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield_tapped(P0, &[DARING_THIEF])
        .battlefield(P0, mine)
        .battlefield(P1, theirs)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

#[test]
fn daring_thief_exchanges_permanents_that_share_a_type() {
    let s = daring_thief_untaps(&[BEAR_CUB], &[HILL_GIANT]);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &HILL_GIANT);
    let s = choose_targets(&s, P0, vec![obj(mine), obj(theirs)]);
    let s = settle(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.object(mine).unwrap().controller, P1);
    assert_eq!(s.object(theirs).unwrap().controller, P0);
}

#[test]
fn daring_thief_may_decline_to_exchange() {
    let s = daring_thief_untaps(&[BEAR_CUB], &[HILL_GIANT]);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &HILL_GIANT);
    let s = choose_targets(&s, P0, vec![obj(mine), obj(theirs)]);
    let s = settle(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.object(mine).unwrap().controller, P0);
    assert_eq!(s.object(theirs).unwrap().controller, P1);
}

#[test]
fn daring_thief_cant_pair_permanents_sharing_no_type() {
    let s = daring_thief_untaps(&[BEAR_CUB], &[GLORIOUS_ANTHEM]);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GLORIOUS_ANTHEM);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(mine), obj(theirs)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Sage of Hours -----

fn sage_with(counters: u32) -> (GameState, ObjectId) {
    let mut scenario = Scenario::new().battlefield(P0, &[SAGE_OF_HOURS]);
    if counters > 0 {
        scenario = scenario.counters(P0, &SAGE_OF_HOURS, CounterKind::PlusOnePlusOne, counters);
    }
    let s = scenario.build();
    let sage = s.find_on_battlefield(P0, &SAGE_OF_HOURS).unwrap();
    (s, sage)
}

// Heroic: a spell that targets it puts a +1/+1 counter on it.
#[test]
fn sage_of_hours_heroic_puts_a_counter_on_it() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[SAGE_OF_HOURS])
            .hand(P0, &[GIANT_GROWTH]),
        P0,
        "{G}",
    )
    .build();
    let sage = s.find_on_battlefield(P0, &SAGE_OF_HOURS).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(sage)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(
        s.object(sage)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// Ruling: all the counters are removed, even if not a multiple of five:
// twelve removed, two extra turns.
#[test]
fn sage_of_hours_twelve_counters_two_extra_turns() {
    let (s, sage) = sage_with(12);
    let s = activate(&s, P0, sage, 1, vec![], Payment::default()).unwrap();
    assert_eq!(
        s.object(sage)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0,
        "all of them"
    );
    let s = resolve_top(&s);
    assert_eq!(s.turn.extra_turns.len(), 2);
}

// Ruling: three counters removed, no extra turn; the X the action names
// doesn't matter (rule 107.3c).
#[test]
fn sage_of_hours_three_counters_no_extra_turn() {
    let (s, sage) = sage_with(3);
    let s = activate_x(&s, P0, sage, 1, vec![], Payment::default(), 10).unwrap();
    assert_eq!(
        s.object(sage)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let s = resolve_top(&s);
    assert!(s.turn.extra_turns.is_empty());
}

// Five counters: one extra turn, and it's a 1/1 again.
#[test]
fn sage_of_hours_five_counters_one_extra_turn() {
    let (s, sage) = sage_with(5);
    let s = resolve_top(&activate(&s, P0, sage, 1, vec![], Payment::default()).unwrap());
    assert_eq!(s.turn.extra_turns.len(), 1);
    assert_eq!(s.power(sage), Some(1));
}

/// Rule 701.17a: putting the revealed card into a graveyard isn't milling.
#[test]
fn dakra_mystic_puts_only_the_revealed_card_into_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DAKRA_MYSTIC, BRUVAC_THE_GRANDILOQUENT])
        .library(P0, &[BEAR_CUB, ISLAND])
        .library(P1, &[LIGHTNING_BOLT, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let m = bf(&s, P0, &DAKRA_MYSTIC);
    let i = ability_index(&s, m, "reveals the top card");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(option(&s, P0, 0).player(P1).graveyard.len(), 1);
}
