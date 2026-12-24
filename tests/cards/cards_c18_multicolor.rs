//! Behaviour tests for the multicolored Commander 2018 (C18) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    let counters = &s.object(id).unwrap().counters;
    counters.get(&kind).copied().unwrap_or(0)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    named(s, player, name).len()
}

fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name.trim_end_matches(" Token") == name)
        .map(|o| o.id)
        .collect()
}

fn on(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn hand_size(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

fn life(s: &GameState, player: PlayerId) -> i32 {
    s.player(player).life
}

/// Activates the planeswalker's ability with that text and resolves it.
fn loyalty(s: &GameState, card: &OracleId, fragment: &str, targets: Vec<Target>) -> GameState {
    resolve_top(&use_ability(s, P0, card, fragment, targets).unwrap_or_else(|e| panic!("{e}")))
}

/// A position with this planeswalker at `loyalty` more than it starts with.
fn walker(card: &OracleId, more: u32) -> Scenario {
    plenty(
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(card))
            .counters(P0, card, CounterKind::Loyalty, more)
            .unknown_library(P1, 10),
        P0,
    )
}

// ----- Aminatou, the Fateshifter -----

#[test]
fn aminatou_draws_then_puts_a_card_back() {
    let s = walker(&AMINATOU_THE_FATESHIFTER, 0)
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = loyalty(&s, &AMINATOU_THE_FATESHIFTER, "+1", vec![]);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(Some(top), find_in_library(&s, P0, &LIGHTNING_BOLT));
}

/// It flickers a permanent you own, even one an opponent controls, never
/// Aminatou or a permanent you don't own.
#[test]
fn aminatou_flickers_what_you_own() {
    let s = walker(&AMINATOU_THE_FATESHIFTER, 0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HARMLESS_OFFERING])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = give_away(&s, P0, bears);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let try_on = |id| use_ability(&s, P0, &AMINATOU_THE_FATESHIFTER, "−1", on(id));
    assert!(try_on(bf(&s, P1, &HILL_GIANT)).is_err());
    assert!(try_on(bf(&s, P0, &AMINATOU_THE_FATESHIFTER)).is_err());
    let s = resolve_top(&try_on(bears).unwrap());
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_ne!(back, bears);
}

/// Each player gets the other's nonland permanents; Aminatou stays.
#[test]
fn aminatou_swaps_all_nonland_permanents_for_good() {
    let s = walker(&AMINATOU_THE_FATESHIFTER, 4)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, ISLAND])
        .unknown_library(P0, 10)
        .build();
    let s = loyalty(&s, &AMINATOU_THE_FATESHIFTER, "−6", vec![]);
    for s in [s.clone(), advance_until(&s, |s| s.turn.number == 3)] {
        bf(&s, P0, &AMINATOU_THE_FATESHIFTER);
        bf(&s, P0, &HILL_GIANT);
        bf(&s, P0, &SOL_RING);
        bf(&s, P0, &FOREST);
        bf(&s, P1, &GRIZZLY_BEARS);
        bf(&s, P1, &ISLAND);
    }
}

/// With nothing on your side, you still get theirs.
#[test]
fn aminatou_swap_with_one_empty_side() {
    let s = walker(&AMINATOU_THE_FATESHIFTER, 4)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = loyalty(&s, &AMINATOU_THE_FATESHIFTER, "−6", vec![]);
    bf(&s, P0, &HILL_GIANT);
    bf(&s, P0, &AMINATOU_THE_FATESHIFTER);
}

// ----- Arixmethes, Slumbering Isle -----

#[test]
fn arixmethes_sleeps_as_a_land_and_wakes() {
    let s = plenty(
        Scenario::new().hand(
            P0,
            &[ARIXMETHES_SLUMBERING_ISLE, LIGHTNING_BOLT, LIGHTNING_BOLT],
        ),
        P0,
    )
    .build();
    let s = play(&s, P0, &ARIXMETHES_SLUMBERING_ISLE, vec![]);
    let isle = bf(&s, P0, &ARIXMETHES_SLUMBERING_ISLE);
    let slumber = CounterKind::Named("slumber".into());
    assert!(s.object(isle).unwrap().tapped);
    assert_eq!(counters(&s, isle, slumber.clone()), 5);
    let ch = s.characteristics(isle).unwrap();
    assert_eq!(ch.types, vec![CardType::Land]);
    assert!(
        ch.subtypes.is_empty(),
        "no creature types: {:?}",
        ch.subtypes
    );
    assert_eq!(ch.colors.len(), 2);
    // The trigger resolves before the spell; "may".
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(counters(&s, isle, slumber.clone()), 4);
    assert_eq!(life(&s, P1), 20);
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(counters(&s, isle, slumber), 4);
}

#[test]
fn arixmethes_without_slumber_counters_is_a_creature() {
    let slumber = CounterKind::Named("slumber".into());
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[ARIXMETHES_SLUMBERING_ISLE])
            .counters(P0, &ARIXMETHES_SLUMBERING_ISLE, slumber, 1)
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT]),
        P0,
    )
    .build();
    let isle = bf(&s, P0, &ARIXMETHES_SLUMBERING_ISLE);
    assert!(!s.is_creature(isle));
    let bolt = |s: &GameState| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = option(&resolve_top(&bolt(&s)), P0, 1);
    assert!(s.is_creature(isle));
    assert_eq!(pt(&s, isle), (12, 12));
    assert!(s.characteristics(isle).unwrap().has_subtype("Kraken"));
    // With no counter left there's nothing to choose.
    let s = resolve_top(&bolt(&resolve_top(&s)));
    assert_eq!(s.pending, None);
}

#[test]
fn arixmethes_taps_for_green_and_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[ARIXMETHES_SLUMBERING_ISLE])
        .build();
    let isle = bf(&s, P0, &ARIXMETHES_SLUMBERING_ISLE);
    let i = s
        .abilities_of(isle)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, isle, i, vec![], Payment::default()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.total(), 2);
}

// ----- Brudiclad, Telchor Engineer -----

fn beast() -> CardDefinition {
    CardDefinition::creature_token("Beast", &[Color::Green], &["Beast"], 5, 5)
}

#[test]
fn brudiclad_turns_the_other_tokens_into_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUDICLAD_TELCHOR_ENGINEER, GRIZZLY_BEARS])
        .permanent(P0, beast())
        .permanent(P1, beast())
        .unknown_library(P1, 5)
        .unknown_library(P0, 5)
        .build();
    let theirs = named(&s, P1, "Beast")[0];
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let myr = named(&s, P0, "Phyrexian Myr")[0];
    let s = choose(&s, P0, vec![myr]);
    assert_eq!(count_named(&s, P0, "Phyrexian Myr"), 2);
    assert_eq!(count_named(&s, P0, "Beast"), 0);
    bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(named(&s, P1, "Beast"), vec![theirs]);
    // The Myr made this turn has haste.
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[myr], P1);
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(count_named(&s, P0, "Phyrexian Myr"), 2, "with no duration");
}

#[test]
fn brudiclad_may_copy_nothing_or_the_older_token() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUDICLAD_TELCHOR_ENGINEER])
        .permanent(P0, beast())
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let none = choose(&s, P0, vec![]);
    assert_eq!(count_named(&none, P0, "Phyrexian Myr"), 1);
    assert_eq!(count_named(&none, P0, "Beast"), 1);
    let old = named(&s, P0, "Beast")[0];
    let s = choose(&s, P0, vec![old]);
    assert_eq!(count_named(&s, P0, "Beast"), 2);
}

// ----- Estrid, the Masked -----

#[test]
fn estrid_untaps_only_your_enchanted_permanents() {
    let s = walker(&ESTRID_THE_MASKED, 0)
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P1, &[AIR_ELEMENTAL])
        .attached(P1, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P0, &HOLY_STRENGTH, P1, &AIR_ELEMENTAL)
        .build();
    let s = loyalty(&s, &ESTRID_THE_MASKED, "+2", vec![]);
    let tapped = |p: PlayerId, card: &OracleId| s.object(bf(&s, p, card)).unwrap().tapped;
    assert!(!tapped(P0, &GRIZZLY_BEARS));
    assert!(tapped(P0, &HILL_GIANT));
    assert!(tapped(P1, &AIR_ELEMENTAL));
}

#[test]
fn estrids_mask_saves_what_it_enchants() {
    let s = walker(&ESTRID_THE_MASKED, 0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DOOM_BLADE])
        .build();
    let estrid = bf(&s, P0, &ESTRID_THE_MASKED);
    assert!(use_ability(&s, P0, &ESTRID_THE_MASKED, "−1", on(estrid)).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = loyalty(&s, &ESTRID_THE_MASKED, "−1", on(bears));
    let mask = named(&s, P0, "Mask")[0];
    assert_eq!(s.object(mask).unwrap().attached_to, Some(bears));
    let ch = s.characteristics(mask).unwrap();
    assert_eq!(ch.colors, vec![Color::White]);
    assert_eq!(ch.types, vec![CardType::Enchantment]);
    let s = play(&s, P0, &DOOM_BLADE, on(bears));
    bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(count_named(&s, P0, "Mask"), 0);
}

/// The non-Aura enchantments return first, so an Aura may enchant one; an
/// Aura that can enchant nothing stays in the graveyard.
#[test]
fn estrid_returns_enchantments_then_auras() {
    let s = walker(&ESTRID_THE_MASKED, 5)
        .graveyard(P0, &[NYLEAS_COLOSSUS])
        .library(
            P0,
            &[
                HOLY_STRENGTH,
                LIGHTNING_BOLT,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                WILD_GROWTH,
            ],
        )
        .unknown_library(P0, 3)
        .build();
    let s = loyalty(&s, &ESTRID_THE_MASKED, "−7", vec![]);
    let colossus = bf(&s, P0, &NYLEAS_COLOSSUS);
    let s = if s.pending.is_some() && s.find_on_battlefield(P0, &HOLY_STRENGTH).is_none() {
        choose(&s, P0, vec![colossus])
    } else {
        s
    };
    let strength = bf(&s, P0, &HOLY_STRENGTH);
    assert_eq!(s.object(strength).unwrap().attached_to, Some(colossus));
    assert!(s.find_in_graveyard(P0, &WILD_GROWTH).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Gyrus, Waker of Corpses -----

#[test]
fn gyrus_counts_all_mana_spent() {
    let s = plenty(Scenario::new().hand(P0, &[GYRUS_WAKER_OF_CORPSES]), P0).build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GYRUS_WAKER_OF_CORPSES,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &GYRUS_WAKER_OF_CORPSES)), (5, 5));
}

fn gyrus_attacks() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GYRUS_WAKER_OF_CORPSES])
        .counters(P0, &GYRUS_WAKER_OF_CORPSES, CounterKind::PlusOnePlusOne, 3)
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    let gyrus = bf(&s, P0, &GYRUS_WAKER_OF_CORPSES);
    (attack(&to_declare_attackers(&s), P0, &[gyrus], P1), gyrus)
}

#[test]
fn gyrus_makes_an_attacking_copy_of_a_smaller_card() {
    let (s, _) = gyrus_attacks();
    let grave =
        |p: PlayerId, card: &OracleId| Target::Object(s.find_in_graveyard(p, card).unwrap());
    let refused = |t| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![t],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(grave(P0, &HILL_GIANT)), "3 isn't less than 3");
    assert!(refused(grave(P1, &LLANOWAR_ELVES)));
    let s = choose_targets(&s, P0, vec![grave(P0, &GRIZZLY_BEARS)]);
    let s = option(&resolve_top(&s), P0, 1);
    let copy = named(&s, P0, "Grizzly Bears")[0];
    let o = s.object(copy).unwrap();
    assert!(o.tapped && o.is_attacking() && o.card.is_token);
    assert_eq!(s.find_in_graveyard(P0, &GRIZZLY_BEARS), None);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(count_named(&s, P0, "Grizzly Bears"), 0);
    assert_eq!(life(&s, P1), 20 - 3 - 2);
}

#[test]
fn gyrus_may_decline() {
    let (s, _) = gyrus_attacks();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = option(&resolve_top(&choose_targets(&s, P0, on(bears))), P0, 0);
    assert_eq!(s.find_in_graveyard(P0, &GRIZZLY_BEARS), Some(bears));
    assert_eq!(count_named(&s, P0, "Grizzly Bears"), 0);
}

// ----- Kestia, the Cultivator -----

/// An enchanted creature that is also an enchantment creature draws one
/// card; Kestia bestowed enchants it and gives +4/+4.
#[test]
fn kestia_draws_for_each_enchanted_or_enchantment_attacker() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, NYLEAS_COLOSSUS, HILL_GIANT])
            .hand(P0, &[KESTIA_THE_CULTIVATOR])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_bestowed(&s, P0, &KESTIA_THE_CULTIVATOR, bears);
    let s = if s.pending.is_some() {
        // Kestia is an enchantment entering: Nylea's Colossus triggers.
        resolve_top(&choose_targets(&s, P0, on(bf(&s, P0, &HILL_GIANT))))
    } else {
        s
    };
    assert_eq!(pt(&s, bears), (6, 6));
    let all = [bears, bf(&s, P0, &NYLEAS_COLOSSUS), bf(&s, P0, &HILL_GIANT)];
    let s = attack(&to_declare_attackers(&s), P0, &all, P1);
    let before = hand_size(&s, P0);
    let s = resolve_stack(&s);
    assert_eq!(hand_size(&s, P0), before + 2);
}

#[test]
fn kestia_draws_for_herself_and_not_for_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[KESTIA_THE_CULTIVATOR])
        .unknown_library(P0, 5)
        .build();
    let kestia = bf(&s, P0, &KESTIA_THE_CULTIVATOR);
    let s = resolve_stack(&attack(&to_declare_attackers(&s), P0, &[kestia], P1));
    assert_eq!(hand_size(&s, P0), 1);
    let s = Scenario::new()
        .battlefield(P1, &[KESTIA_THE_CULTIVATOR])
        .battlefield(P0, &[NYLEAS_COLOSSUS])
        .build();
    let colossus = bf(&s, P0, &NYLEAS_COLOSSUS);
    let s = attack(&to_declare_attackers(&s), P0, &[colossus], P1);
    assert!(s.stack.is_empty());
}

// ----- Lord Windgrace -----

#[test]
fn lord_windgrace_draws_one_more_for_a_land() {
    let discard = |card: &OracleId| {
        let s = walker(&LORD_WINDGRACE, 0)
            .hand(P0, &[FOREST, LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .build();
        let s = loyalty(&s, &LORD_WINDGRACE, "+2", vec![]);
        let s = choose(&s, P0, vec![s.find_in_hand(P0, card).unwrap()]);
        hand_size(&s, P0)
    };
    assert_eq!(discard(&FOREST), 3);
    assert_eq!(discard(&LIGHTNING_BOLT), 2);
}

/// With no card in hand, nothing is discarded and one card is drawn.
#[test]
fn lord_windgrace_with_an_empty_hand_draws_one() {
    let s = walker(&LORD_WINDGRACE, 0).unknown_library(P0, 5).build();
    let s = loyalty(&s, &LORD_WINDGRACE, "+2", vec![]);
    assert_eq!(hand_size(&s, P0), 1);
}

#[test]
fn lord_windgrace_returns_up_to_two_lands() {
    let s = walker(&LORD_WINDGRACE, 0)
        .graveyard(P0, &[FOREST, ISLAND, SWAMP, GRIZZLY_BEARS])
        .build();
    let grave = |card: &OracleId| Target::Object(s.find_in_graveyard(P0, card).unwrap());
    let with = |t| use_ability(&s, P0, &LORD_WINDGRACE, "−3", t);
    assert!(with(vec![grave(&GRIZZLY_BEARS)]).is_err());
    assert!(with(vec![grave(&FOREST), grave(&ISLAND), grave(&SWAMP)]).is_err());
    assert!(with(vec![]).is_ok());
    let s = resolve_top(&with(vec![grave(&FOREST), grave(&ISLAND)]).unwrap());
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    bf(&s, P0, &ISLAND);
}

#[test]
fn lord_windgrace_makes_six_cats_whatever_was_destroyed() {
    let s = walker(&LORD_WINDGRACE, 7)
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, FOREST])
        .build();
    let theirs = |card: &OracleId| Target::Object(bf(&s, P1, card));
    let with = |t| use_ability(&s, P0, &LORD_WINDGRACE, "−11", t);
    assert!(with(vec![theirs(&FOREST)]).is_err());
    assert_eq!(
        count_named(&resolve_top(&with(vec![]).unwrap()), P0, "Cat Warrior"),
        6
    );
    let s = resolve_top(&with(vec![theirs(&GRIZZLY_BEARS), theirs(&SOL_RING)]).unwrap());
    assert_eq!(count_named(&s, P0, "Cat Warrior"), 6);
    assert_eq!(s.find_on_battlefield(P1, &GRIZZLY_BEARS), None);
    assert_eq!(s.find_on_battlefield(P1, &SOL_RING), None);
}

// ----- Saheeli, the Gifted -----

#[test]
fn saheeli_makes_a_servo() {
    let s = walker(&SAHEELI_THE_GIFTED, 0).build();
    let s = loyalty(&s, &SAHEELI_THE_GIFTED, "+1: Create", vec![]);
    assert_eq!(pt(&s, named(&s, P0, "Servo")[0]), (1, 1));
}

/// Only the next spell, only generic mana, one less for each artifact.
#[test]
fn saheelis_next_spell_has_affinity_for_artifacts() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SAHEELI_THE_GIFTED, SOL_RING, GILDED_LOTUS, HOWLING_MINE],
        )
        .hand(P0, &[HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = loyalty(&s, &SAHEELI_THE_GIFTED, "+1: The next", vec![]);
    // {3}{R} for {R}.
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
}

#[test]
fn saheeli_copies_every_artifact_until_the_end_step() {
    let s = walker(&SAHEELI_THE_GIFTED, 4)
        .battlefield(P0, &[SOL_RING, HOWLING_MINE, GRIZZLY_BEARS])
        .battlefield(P1, &[GILDED_LOTUS])
        .build();
    let s = loyalty(&s, &SAHEELI_THE_GIFTED, "−7", vec![]);
    assert_eq!(count_named(&s, P0, "Sol Ring"), 2);
    assert_eq!(count_named(&s, P0, "Howling Mine"), 2);
    assert_eq!(count_named(&s, P0, "Gilded Lotus"), 0);
    assert_eq!(count_named(&s, P0, "Grizzly Bears"), 1);
    let copy = named(&s, P0, "Sol Ring")
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert!(s.has_keyword(copy, Keyword::Haste));
    let s = through_end_step(&s);
    assert_eq!(count_named(&s, P0, "Sol Ring"), 1);
    assert_eq!(count_named(&s, P0, "Howling Mine"), 1);
}

// ----- Tawnos, Urza's Apprentice -----

#[test]
fn tawnos_copies_an_ability_of_an_artifact_source() {
    let s = plenty(
        Scenario::new().battlefield(
            P0,
            &[
                TAWNOS_URZAS_APPRENTICE,
                RETROFITTER_FOUNDRY,
                PRODIGAL_SORCERER,
            ],
        ),
        P0,
    )
    .build();
    let target = |s: &GameState| Target::Object(s.stack.last().unwrap().ability_id.unwrap());
    let ping = use_ability(
        &s,
        P0,
        &PRODIGAL_SORCERER,
        "1 damage",
        vec![Target::Player(P1)],
    );
    let ping = ping.unwrap();
    let on_top = vec![target(&ping)];
    assert!(use_ability(&ping, P0, &TAWNOS_URZAS_APPRENTICE, "Copy", on_top).is_err());
    let s = use_ability(&s, P0, &RETROFITTER_FOUNDRY, "Servo artifact", vec![]).unwrap();
    let on_top = vec![target(&s)];
    let s = use_ability(&s, P0, &TAWNOS_URZAS_APPRENTICE, "Copy", on_top).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(count_named(&s, P0, "Servo"), 2);
}

// ----- Thantis, the Warweaver -----

#[test]
fn thantis_makes_creatures_attack_and_grows() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THANTIS_THE_WARWEAVER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P1, &[AIR_ELEMENTAL])
        .build();
    let thantis = bf(&s, P0, &THANTIS_THE_WARWEAVER);
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, thantis), (7, 7));
}

#[test]
fn thantis_gets_nothing_for_your_own_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[THANTIS_THE_WARWEAVER])
        .build();
    let thantis = bf(&s, P0, &THANTIS_THE_WARWEAVER);
    let s = attack(&to_declare_attackers(&s), P0, &[thantis], P1);
    assert!(s.stack.is_empty());
    assert!(!s.object(thantis).unwrap().tapped, "vigilance");
}

// ----- Tuvasa the Sunlit -----

#[test]
fn tuvasa_counts_enchantments_and_draws_for_the_first_each_turn() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[TUVASA_THE_SUNLIT])
            .battlefield(P1, &[NYLEAS_COLOSSUS])
            .hand(P0, &[LIGHTNING_BOLT, HOLY_STRENGTH, HOLY_STRENGTH])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let tuvasa = bf(&s, P0, &TUVASA_THE_SUNLIT);
    assert_eq!(pt(&s, tuvasa), (1, 1));
    // A spell that isn't an enchantment doesn't use it up.
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = cast(&s, P0, &HOLY_STRENGTH, on(tuvasa), Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, tuvasa), (1 + 1 + 1, 1 + 1 + 2));
    assert_eq!(hand_size(&s, P0), 2);
    let s = cast(&s, P0, &HOLY_STRENGTH, on(tuvasa), Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "the second one doesn't");
}

// ----- Varina, Lich Queen -----

#[test]
fn varina_draws_discards_and_gains_for_each_attacking_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[VARINA_LICH_QUEEN, WALKING_CORPSE, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let all = [
        bf(&s, P0, &VARINA_LICH_QUEEN),
        bf(&s, P0, &WALKING_CORPSE),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let s = to_declare_attackers(&s);
    assert!(attack(&s, P0, &all[2..], P1).stack.is_empty());
    let s = attack(&s, P0, &all, P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Two drawn, both discarded.
    assert_eq!(hand_size(&s, P0), 0);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(life(&s, P0), 22);
}

#[test]
fn varina_exiles_two_cards_for_a_tapped_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[VARINA_LICH_QUEEN])
        .graveyard(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let varina = bf(&s, P0, &VARINA_LICH_QUEEN);
    let i = ability_index(&s, varina, "Create a tapped");
    let cards = s.player(P0).graveyard.clone();
    let pay = |n: usize| Payment {
        additional: cards
            .iter()
            .take(n)
            .map(|id| AdditionalCost::Exile(*id))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, varina, i, vec![], pay(1)).is_err());
    let s = resolve_top(&activate(&s, P0, varina, i, vec![], pay(2)).unwrap());
    let zombie = named(&s, P0, "Zombie")[0];
    assert!(s.object(zombie).unwrap().tapped);
    assert!(s.player(P0).graveyard.is_empty());
}

// ----- Windgrace's Judgment -----

#[test]
fn windgraces_judgment_destroys_an_opponents_nonland_permanent() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .hand(P0, &[WINDGRACES_JUDGMENT]),
        P0,
    )
    .build();
    let with = |t| try_cast(&s, P0, &WINDGRACES_JUDGMENT, t, Payment::from_pool());
    assert!(with(on(bf(&s, P0, &GRIZZLY_BEARS))).is_err());
    assert!(with(on(bf(&s, P1, &FOREST))).is_err());
    assert!(with(vec![]).is_ok(), "any number may be none");
    let s = resolve_top(&with(on(bf(&s, P1, &HILL_GIANT))).unwrap());
    assert_eq!(s.find_on_battlefield(P1, &HILL_GIANT), None);
}

// ----- Xantcha, Sleeper Agent -----

#[test]
fn xantcha_enters_under_an_opponents_control_and_cant_attack_her_owner() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[XANTCHA_SLEEPER_AGENT])
            .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let s = play(&s, P0, &XANTCHA_SLEEPER_AGENT, vec![]);
    let xantcha = bf(&s, P1, &XANTCHA_SLEEPER_AGENT);
    assert_eq!(s.object(xantcha).unwrap().owner, P0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // It can't attack its owner or their planeswalker, and needn't.
    assert!(try_declare_attack(&s, P1, &[xantcha], P0).is_err());
    let chandra = AttackDeclaration {
        attacker: xantcha,
        target: AttackTarget::Planeswalker(bf(&s, P0, &CHANDRA_TORCH_OF_DEFIANCE)),
    };
    let at_chandra = GameAction::declare_attackers(P1, vec![chandra]).build();
    assert!(apply(&s, at_chandra, &ApplyFlags::NONE).is_err());
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
}

/// Controlled by its owner, it must attack the other player.
#[test]
fn xantcha_under_its_owners_control_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[XANTCHA_SLEEPER_AGENT])
        .build();
    let xantcha = bf(&s, P0, &XANTCHA_SLEEPER_AGENT);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    attack(&s, P0, &[xantcha], P1);
}

/// Any player may activate it: Xantcha's controller loses the life, the
/// player who activated it draws.
#[test]
fn xantcha_drains_her_controller_for_whoever_pays() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[XANTCHA_SLEEPER_AGENT])
            .hand(P0, &[HARMLESS_OFFERING])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .mana(P1, ManaType::Colorless, 3)
    .build();
    let xantcha = bf(&s, P0, &XANTCHA_SLEEPER_AGENT);
    let i = ability_index(&s, xantcha, "draw a card");
    let own = resolve_top(&activate(&s, P0, xantcha, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((life(&own, P0), life(&own, P1)), (18, 20));
    let s = give_away(&s, P0, xantcha);
    let mine = activate(&s, P0, xantcha, i, vec![], Payment::from_pool()).unwrap();
    let mine = resolve_top(&mine);
    assert_eq!((life(&mine, P0), life(&mine, P1)), (20, 18));
    assert_eq!((hand_size(&mine, P0), hand_size(&mine, P1)), (1, 0));
    let s = act(&s, GameAction::pass(P0));
    let theirs = activate(&s, P1, xantcha, i, vec![], Payment::from_pool()).unwrap();
    let theirs = resolve_top(&theirs);
    assert_eq!((life(&theirs, P0), life(&theirs, P1)), (20, 18));
    assert_eq!((hand_size(&theirs, P0), hand_size(&theirs, P1)), (0, 1));
}

/// Gone before the ability resolves: whoever last controlled her loses the
/// life (608.2h).
#[test]
fn xantcha_gone_still_drains_her_last_controller() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[XANTCHA_SLEEPER_AGENT])
            .hand(P0, &[UNSUMMON])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let xantcha = bf(&s, P1, &XANTCHA_SLEEPER_AGENT);
    let i = ability_index(&s, xantcha, "draw a card");
    let s = activate(&s, P0, xantcha, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&play(&s, P0, &UNSUMMON, on(xantcha)));
    assert_eq!((life(&s, P0), life(&s, P1)), (20, 18));
    assert_eq!(hand_size(&s, P0), 1);
}

// ----- Yennett, Cryptic Sovereign -----

fn yennett_attacks(top: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[YENNETT_CRYPTIC_SOVEREIGN])
        .library(P0, &[top.clone(), FOREST])
        .build();
    let yennett = bf(&s, P0, &YENNETT_CRYPTIC_SOVEREIGN);
    resolve_top(&attack(&to_declare_attackers(&s), P0, &[yennett], P1))
}

#[test]
fn yennett_casts_an_odd_card_for_free() {
    let s = yennett_attacks(&LIGHTNING_BOLT);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let cast = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let cast = resolve_top(&cast);
    assert_eq!(life(&cast, P1), 17);
    assert_eq!(hand_size(&cast, P0), 0);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn yennett_draws_an_even_card_or_a_land() {
    for card in [&GRIZZLY_BEARS, &HILL_GIANT, &ISLAND] {
        let s = yennett_attacks(card);
        assert_eq!(s.pending, None);
        assert!(s.find_in_hand(P0, card).is_some());
    }
}

/// Yuriko: commander ninjutsu from the command zone swaps for the unblocked
/// attacker; its combat damage takes the top card into your hand and costs
/// the opponent life equal to its mana value.
#[test]
fn yuriko_strikes_from_the_command_zone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .card_in_command_zone(P0, registry::card(&YURIKO_THE_TIGERS_SHADOW).unwrap())
        .battlefield(P0, &[GRIZZLY_BEARS, ISLAND, SWAMP])
        .library(P0, &[AIR_ELEMENTAL, ISLAND])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let yuriko = s.command[0];
    let s = activate(
        &s,
        P0,
        yuriko,
        ability_index(&s, yuriko, "Commander ninjutsu"),
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(bears)],
            ..Payment::tap(&[bf(&s, P0, &ISLAND), bf(&s, P0, &SWAMP)])
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let o = s.object(bf(&s, P0, &YURIKO_THE_TIGERS_SHADOW)).unwrap();
    assert!(o.tapped && o.attacking == Some(AttackTarget::Player(P1)));
    let s = advance_until(&s, |s| s.stack.len() == 1);
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &AIR_ELEMENTAL).is_some());
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).life, 20);
}

/// Yuriko's trigger is for each Ninja you control and no other creature.
#[test]
fn yuriko_counts_each_of_your_ninjas() {
    let ninja = CardDefinition::creature(
        OracleId::new("test-ninja"),
        "Test Ninja",
        "{1}{U}",
        &["Ninja"],
        1,
        1,
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[YURIKO_THE_TIGERS_SHADOW, GRIZZLY_BEARS])
        .permanent(P0, ninja)
        .library(P0, &[AIR_ELEMENTAL, ISLAND])
        .build();
    let attackers: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| s.stack.len() == 2);
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 11, "a land costs nothing");
    assert_eq!(s.player(P0).hand.len(), 2);
}
