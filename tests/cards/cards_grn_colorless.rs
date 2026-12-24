//! Guilds of Ravnica (GRN): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The five guild lockets: "{T}: Add {A} or {B}. {A/B}{A/B}{A/B}{A/B}, {T}, Sacrifice this
/// artifact: Draw two cards."
#[test]
fn lockets_tap_for_either_colour_and_sacrifice_to_draw_two() {
    let lockets = [
        (BOROS_LOCKET, ManaType::Red, ManaType::White),
        (DIMIR_LOCKET, ManaType::Blue, ManaType::Black),
        (GOLGARI_LOCKET, ManaType::Black, ManaType::Green),
        (IZZET_LOCKET, ManaType::Blue, ManaType::Red),
        (SELESNYA_LOCKET, ManaType::Green, ManaType::White),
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
        // Either colour of mana pays any of the hybrid symbols; mixing both works too.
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

/// A locket can't be activated without four mana of its colours.
#[test]
fn locket_draw_needs_four_hybrid_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_LOCKET])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let id = s.find_on_battlefield(P0, &BOROS_LOCKET).unwrap();
    let i = ability_index(&s, id, "Draw two cards");
    assert!(activate(&s, P0, id, i, vec![], Payment::from_pool()).is_err());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} is not on {p}'s battlefield"))
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

// ----- Chamber Sentry ----------------------------------------------------------------------

/// Chamber Sentry: "This creature enters with a +1/+1 counter on it for each color of mana spent
/// to cast it."
#[test]
fn chamber_sentry_gets_a_counter_for_each_color_of_mana_spent() {
    let s = Scenario::new()
        .hand(P0, &[CHAMBER_SENTRY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CHAMBER_SENTRY,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let sentry = bf(&s, P0, &CHAMBER_SENTRY);
    assert_eq!(counters_on(&s, sentry), 3);
    assert_eq!(pt(&s, sentry), (3, 3));
    assert!(
        s.characteristics(sentry)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
}

/// Ruling: colorless mana doesn't add a counter.
#[test]
fn chamber_sentry_ignores_colorless_mana() {
    let s = Scenario::new()
        .hand(P0, &[CHAMBER_SENTRY])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CHAMBER_SENTRY,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, bf(&s, P0, &CHAMBER_SENTRY)), 1);
}

/// "{X}, {T}, Remove X +1/+1 counters from this creature: It deals X damage to any target."
#[test]
fn chamber_sentry_removes_counters_to_deal_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAMBER_SENTRY])
        .counters(P0, &CHAMBER_SENTRY, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sentry = bf(&s, P0, &CHAMBER_SENTRY);
    let i = ability_index(&s, sentry, "Remove X +1/+1 counters");
    let pay = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            sentry,
            CounterKind::PlusOnePlusOne,
            2,
        )])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate_x(&s, P0, sentry, i, vec![Target::Player(P1)], pay, 2).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(counters_on(&s, sentry), 1);
}

/// "{W}{U}{B}{R}{G}: Return this card from your graveyard to your hand."
#[test]
fn chamber_sentry_returns_from_the_graveyard_for_five_colors() {
    let s = Scenario::new()
        .graveyard(P0, &[CHAMBER_SENTRY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_graveyard(P0, &CHAMBER_SENTRY).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &CHAMBER_SENTRY).is_some());
}

// ----- Chromatic Lantern -------------------------------------------------------------------

/// Chromatic Lantern: "Lands you control have '{T}: Add one mana of any color.' {T}: Add one mana
/// of any color."
#[test]
fn chromatic_lantern_makes_lands_and_itself_tap_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_LANTERN, PLAINS])
        .battlefield(P1, &[FOREST])
        .build();
    let lantern = bf(&s, P0, &CHROMATIC_LANTERN);
    let plains = bf(&s, P0, &PLAINS);
    let blue_from = |id: ObjectId, state: &GameState| {
        let n = state.characteristics(id).unwrap().abilities.len();
        (0..n).any(|i| {
            activate_for_mana(state, P0, id, i, Payment::from_pool(), ManaType::Blue)
                .is_ok_and(|after| after.player(P0).mana_pool.get(ManaType::Blue) == 1)
        })
    };
    assert!(blue_from(lantern, &s), "the Lantern itself");
    assert!(blue_from(plains, &s), "your land");
    // The opponent's land is unchanged.
    let forest = bf(&s, P1, &FOREST);
    let forest_abilities = s.characteristics(forest).unwrap().abilities.len();
    assert!(forest_abilities <= 1);
}

// ----- Gatekeeper Gargoyle -----------------------------------------------------------------

/// Gatekeeper Gargoyle: "Flying. This creature enters with a +1/+1 counter on it for each Gate you
/// control."
#[test]
fn gatekeeper_gargoyle_enters_with_a_counter_per_gate() {
    let s = Scenario::new()
        .hand(P0, &[GATEKEEPER_GARGOYLE])
        .battlefield(P0, &[BOROS_GUILDGATE, DIMIR_GUILDGATE])
        .battlefield(P1, &[GOLGARI_GUILDGATE])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GATEKEEPER_GARGOYLE,
        vec![],
        Payment::from_pool(),
    ));
    let gargoyle = bf(&s, P0, &GATEKEEPER_GARGOYLE);
    assert_eq!(counters_on(&s, gargoyle), 2);
    assert_eq!(pt(&s, gargoyle), (5, 5));
    assert!(s.has_keyword(gargoyle, Keyword::Flying));
}

// ----- Glaive of the Guildpact -------------------------------------------------------------

/// Glaive of the Guildpact: "Equipped creature gets +1/+0 for each Gate you control and has
/// vigilance and menace. Equip {3}"
#[test]
fn glaive_of_the_guildpact_pumps_per_gate_and_grants_vigilance_and_menace() {
    for (gates, power) in [(0usize, 2), (2, 4)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[GLAIVE_OF_THE_GUILDPACT, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 3);
        if gates == 2 {
            sc = sc.battlefield(P0, &[BOROS_GUILDGATE, DIMIR_GUILDGATE]);
        }
        let s = sc.build();
        let glaive = bf(&s, P0, &GLAIVE_OF_THE_GUILDPACT);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let i = ability_index(&s, glaive, "Equip");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                glaive,
                i,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(pt(&s, bears), (power, 2), "{gates} Gates");
        // Vigilance and menace even with no Gates.
        assert!(s.has_keyword(bears, Keyword::Vigilance));
        assert!(s.has_keyword(bears, Keyword::Menace));
    }
}

// ----- Rampaging Monument ------------------------------------------------------------------

/// Rampaging Monument: "Trample. This creature enters with three +1/+1 counters on it. Whenever
/// you cast a multicolored spell, put a +1/+1 counter on this creature."
#[test]
fn rampaging_monument_enters_with_three_counters_and_trample() {
    let s = Scenario::new()
        .hand(P0, &[RAMPAGING_MONUMENT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAMPAGING_MONUMENT,
        vec![],
        Payment::from_pool(),
    ));
    let monument = bf(&s, P0, &RAMPAGING_MONUMENT);
    assert_eq!(counters_on(&s, monument), 3);
    assert!(s.has_keyword(monument, Keyword::Trample));
}

#[test]
fn rampaging_monument_grows_only_on_multicolored_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMPAGING_MONUMENT])
        .counters(P0, &RAMPAGING_MONUMENT, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[JOIN_SHIELDS, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let monument = bf(&s, P0, &RAMPAGING_MONUMENT);
    // A mono-colored spell doesn't grow it.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(counters_on(&s, monument), 3);
    // A multicolored one does.
    let s = cast(&s, P0, &JOIN_SHIELDS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(counters_on(&s, monument), 4);
}

// ----- Wand of Vertebrae -------------------------------------------------------------------

/// Wand of Vertebrae: "{T}: Mill a card. {2}, {T}, Exile this artifact: Shuffle up to five target
/// cards from your graveyard into your library."
#[test]
fn wand_of_vertebrae_mills_and_shuffles_cards_back() {
    let s = Scenario::new()
        .battlefield(P0, &[WAND_OF_VERTEBRAE])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let wand = bf(&s, P0, &WAND_OF_VERTEBRAE);
    let i = ability_index(&s, wand, "Mill a card");
    let s = resolve_top(&activate(&s, P0, wand, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[WAND_OF_VERTEBRAE])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let wand = bf(&s, P0, &WAND_OF_VERTEBRAE);
    let ids = [
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_in_graveyard(P0, &HILL_GIANT).unwrap(),
    ];
    let i = ability_index(&s, wand, "Shuffle up to five");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wand,
            i,
            ids.iter().map(|id| Target::Object(*id)).collect(),
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(
        s.find_on_battlefield(P0, &WAND_OF_VERTEBRAE).is_none(),
        "exiled"
    );
}

/// Guildmages' Forum: its colored mana spent on a multicolored creature
/// spell gives that creature an additional +1/+1 counter as it enters; a
/// monocolored one gets none.
#[test]
fn guildmages_forum_adds_a_counter_to_a_multicolored_creature() {
    let run = |cost: &str| {
        let bear = CardDefinition::creature(
            OracleId::new("grn-c-bear"),
            "Test Bear",
            cost,
            &["Bear"],
            2,
            2,
        );
        let s = Scenario::new()
            .battlefield(P0, &[GUILDMAGES_FORUM, PLAINS])
            .card_in_hand(P0, bear)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let forum = s.find_on_battlefield(P0, &GUILDMAGES_FORUM).unwrap();
        let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
        let i = mana_ability_index(&s, forum, 1);
        let s = activate_for_mana(&s, P0, forum, i, Payment::from_pool(), ManaType::Green).unwrap();
        let card = s.find_in_hand_named(P0, "Test Bear").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&[plains])).unwrap());
        let bear = s.find_on_battlefield_named(P0, "Test Bear").unwrap();
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(run("{G}{W}"), 1);
    assert_eq!(run("{G}"), 0);
}

fn mana_ability_index(s: &GameState, id: ObjectId, nth: usize) -> usize {
    s.object(id)
        .unwrap()
        .card
        .abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .nth(nth)
        .unwrap()
        .0
}
