//! Ravnica Allegiance (RNA): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The five guild lockets: "{T}: Add {A} or {B}. {A/B}{A/B}{A/B}{A/B}, {T}, Sacrifice this
/// artifact: Draw two cards."
#[test]
fn lockets_tap_for_either_colour_and_sacrifice_to_draw_two() {
    let lockets = [
        (AZORIUS_LOCKET, ManaType::White, ManaType::Blue),
        (GRUUL_LOCKET, ManaType::Red, ManaType::Green),
        (ORZHOV_LOCKET, ManaType::White, ManaType::Black),
        (RAKDOS_LOCKET, ManaType::Black, ManaType::Red),
        (SIMIC_LOCKET, ManaType::Green, ManaType::Blue),
    ];
    for (locket, a, b) in lockets {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&locket))
            .build();
        let id = s.find_on_battlefield(P0, &locket).unwrap();
        let i = s
            .characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .position(|x| matches!(x, Ability::Activated(_)))
            .expect("the mana ability");
        for chosen in [a, b] {
            let after = activate_for_mana(&s, P0, id, i, Payment::from_pool(), chosen).unwrap();
            assert_eq!(after.player(P0).mana_pool.get(chosen), 1);
        }
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&locket))
            .unknown_library(P0, 5)
            .mana(P0, a, 2)
            .mana(P0, b, 2)
            .build();
        let id = s.find_on_battlefield(P0, &locket).unwrap();
        let i = ability_index(&s, id, "Draw two cards");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).hand.len(), 2);
        assert!(s.find_on_battlefield(P0, &locket).is_none());
    }
}

#[test]
fn locket_draw_needs_four_hybrid_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_LOCKET])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = s.find_on_battlefield(P0, &AZORIUS_LOCKET).unwrap();
    let i = ability_index(&s, id, "Draw two cards");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

fn cl_on_bf(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

// ----- Glass of the Guildpact ----------------------------------------------

#[test]
fn glass_of_the_guildpact_pumps_only_your_multicolored_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GLASS_OF_THE_GUILDPACT,
                IMPERIOUS_OLIGARCH,
                GRIZZLY_BEARS,
                RUBBLE_SLINGER,
            ],
        )
        .battlefield(P1, &[IMPERIOUS_OLIGARCH])
        .build();
    let mine = s.find_on_battlefield(P0, &IMPERIOUS_OLIGARCH).unwrap();
    let base = Scenario::new()
        .battlefield(P0, &[IMPERIOUS_OLIGARCH])
        .build();
    let base_mine = base.find_on_battlefield(P0, &IMPERIOUS_OLIGARCH).unwrap();
    assert_eq!(s.power(mine), base.power(base_mine).map(|p| p + 1));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2), "monocolored");
    let slinger = s.find_on_battlefield(P0, &RUBBLE_SLINGER).unwrap();
    assert_eq!(s.power(slinger), Some(3), "a hybrid card is multicolored");
    let theirs = s.find_on_battlefield(P1, &IMPERIOUS_OLIGARCH).unwrap();
    assert_eq!(s.power(theirs), base.power(base_mine), "not yours");
}

// ----- Junktroller ---------------------------------------------------------

#[test]
fn junktroller_puts_a_graveyard_card_on_the_bottom_of_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[JUNKTROLLER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[SAVANNAH_LIONS])
        .build();
    let id = s.find_on_battlefield(P0, &JUNKTROLLER).unwrap();
    assert!(s.has_keyword(id, Keyword::Defender));
    assert_eq!((s.power(id), s.toughness(id)), (Some(0), Some(6)));
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, id, "Put target card from a graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    let lib = &s.player(P1).library;
    let last = *lib.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.name, "Grizzly Bears");
    assert!(s.object(id).unwrap().tapped);
}

// ----- Scrabbling Claws ----------------------------------------------------

#[test]
fn scrabbling_claws_makes_a_player_exile_a_card_of_their_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRABBLING_CLAWS])
        .graveyard(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let claws = s.find_on_battlefield(P0, &SCRABBLING_CLAWS).unwrap();
    let i = ability_index(&s, claws, "Target player exiles a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            claws,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    // The targeted player chooses.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P1, vec![lions]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn scrabbling_claws_sacrifice_exiles_a_card_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRABBLING_CLAWS])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 3)
        .build();
    let claws = s.find_on_battlefield(P0, &SCRABBLING_CLAWS).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, claws, "Sacrifice this artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            claws,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!cl_on_bf(&s, claws));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Screaming Shield ----------------------------------------------------

#[test]
fn screaming_shield_gives_plus_three_toughness_and_a_mill_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SCREAMING_SHIELD, P0, &GRIZZLY_BEARS)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(5)));
    let i = ability_index(&s, bears, "Target player mills three cards");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn screaming_shield_equips_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SCREAMING_SHIELD])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let shield = s.find_on_battlefield(P0, &SCREAMING_SHIELD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.toughness(bears), Some(2));
    let i = ability_index(&s, shield, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shield,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.toughness(bears), Some(5));
}

// ----- Sphinx of the Guildpact ---------------------------------------------

#[test]
fn sphinx_of_the_guildpact_is_all_colors_and_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_THE_GUILDPACT])
        .build();
    let id = s.find_on_battlefield(P0, &SPHINX_OF_THE_GUILDPACT).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
    assert_eq!(s.characteristics(id).unwrap().colors.len(), 5);
}

#[test]
fn sphinx_of_the_guildpact_has_hexproof_from_monocolored_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPHINX_OF_THE_GUILDPACT])
        .hand(P1, &[LIGHTNING_BOLT, SAVAGE_SMASH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 4)
        .mana(P1, ManaType::Green, 1)
        .build();
    let sphinx = s.find_on_battlefield(P0, &SPHINX_OF_THE_GUILDPACT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // A monocolored (red) instant can't target it.
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A multicolored spell can.
    assert!(
        try_cast(
            &s,
            P1,
            &SAVAGE_SMASH,
            vec![Target::Object(bears), Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Tome of the Guildpact -----------------------------------------------

#[test]
fn tome_of_the_guildpact_draws_for_multicolored_spells_and_taps_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[TOME_OF_THE_GUILDPACT])
        .hand(P0, &[IMPERIOUS_OLIGARCH, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .build();
    let tome = s.find_on_battlefield(P0, &TOME_OF_THE_GUILDPACT).unwrap();
    let hand = s.player(P0).hand.len();
    let multi = free_settle(&cast(
        &s,
        P0,
        &IMPERIOUS_OLIGARCH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(multi.player(P0).hand.len(), hand - 1 + 1, "drew a card");
    let mono = free_settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(mono.player(P0).hand.len(), hand - 1);
    let tapped = activate_for_mana(&s, P0, tome, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Red), 1);
}

fn free_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Dovin's Automaton ---------------------------------------------------

#[test]
fn dovins_automaton_grows_with_a_dovin() {
    let none = Scenario::new().battlefield(P0, &[DOVINS_AUTOMATON]).build();
    let auto = none.find_on_battlefield(P0, &DOVINS_AUTOMATON).unwrap();
    assert_eq!((none.power(auto), none.toughness(auto)), (Some(3), Some(3)));
    assert!(!none.has_keyword(auto, Keyword::Vigilance));
    let with = Scenario::new()
        .battlefield(P0, &[DOVINS_AUTOMATON, DOVIN_ARCHITECT_OF_LAW])
        .build();
    let auto = with.find_on_battlefield(P0, &DOVINS_AUTOMATON).unwrap();
    assert_eq!((with.power(auto), with.toughness(auto)), (Some(5), Some(5)));
    assert!(with.has_keyword(auto, Keyword::Vigilance));
}

// ----- Plaza of Harmony ----------------------------------------------------

#[test]
fn plaza_of_harmony_gains_three_with_two_gates() {
    let with = Scenario::new()
        .battlefield(P0, &[GRUUL_GUILDGATE, SELESNYA_GUILDGATE])
        .hand(P0, &[PLAZA_OF_HARMONY])
        .build();
    let done = free_settle(&play_land(&with, P0, &PLAZA_OF_HARMONY));
    assert_eq!(done.player(P0).life, 23);
    let without = Scenario::new()
        .battlefield(P0, &[GRUUL_GUILDGATE])
        .hand(P0, &[PLAZA_OF_HARMONY])
        .build();
    let done = free_settle(&play_land(&without, P0, &PLAZA_OF_HARMONY));
    assert_eq!(done.player(P0).life, 20);
}

#[test]
fn plaza_of_harmony_taps_for_colorless_or_a_color_a_gate_could_make() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAZA_OF_HARMONY, GRUUL_GUILDGATE])
        .build();
    let plaza = s.find_on_battlefield(P0, &PLAZA_OF_HARMONY).unwrap();
    let colorless = s
        .abilities_of(plaza)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let tapped = activate(&s, P0, plaza, colorless, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let any = s
        .abilities_of(plaza)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .nth(1)
        .unwrap();
    // Gruul Guildgate could produce {R} or {G}.
    let red = activate_for_mana(&s, P0, plaza, any, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(
        activate_for_mana(&s, P0, plaza, any, Payment::default(), ManaType::Blue).is_err(),
        "no Gate makes blue"
    );
}

#[test]
fn plaza_of_harmony_without_gates_makes_no_colored_mana() {
    let s = Scenario::new().battlefield(P0, &[PLAZA_OF_HARMONY]).build();
    let plaza = s.find_on_battlefield(P0, &PLAZA_OF_HARMONY).unwrap();
    let any = s
        .abilities_of(plaza)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .nth(1)
        .unwrap();
    // The ability can be activated but no Gate makes any mana.
    if let Ok(tapped) = activate_for_mana(&s, P0, plaza, any, Payment::default(), ManaType::Red) {
        assert_eq!(tapped.player(P0).mana_pool.total(), 0);
    }
}
