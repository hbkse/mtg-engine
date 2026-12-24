//! Kaldheim (KHM) colorless cards and lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Littjara Mirrorlake: its token copy enters with an additional +1/+1
/// counter.
#[test]
fn littjara_mirrorlake_copies_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[LITTJARA_MIRRORLAKE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lake = s.find_on_battlefield(P0, &LITTJARA_MIRRORLAKE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, lake, "Create a token");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lake,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(lake).is_none(), "sacrificed");
    let token = s.permanents().find(|o| o.card.is_token).unwrap();
    assert_eq!(token.card.name, "Grizzly Bears");
    assert_eq!(token.counter(&CounterKind::PlusOnePlusOne), 1);
    assert_eq!(s.power(token.id), Some(3));
}

/// Faceless Haven: {S}{S}{S}: a 4/3 vigilant creature with all creature
/// types until end of turn, still a land.
#[test]
fn faceless_haven_animates() {
    let s = Scenario::new()
        .battlefield(P0, &[FACELESS_HAVEN])
        .battlefield(P0, &[SNOW_COVERED_FOREST; 3])
        .build();
    let haven = s.find_on_battlefield(P0, &FACELESS_HAVEN).unwrap();
    let lands = s.find_all_on_battlefield(P0, &SNOW_COVERED_FOREST);
    let i = ability_index(&s, haven, "4/3");
    let s = resolve_top(&activate(&s, P0, haven, i, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!((s.power(haven), s.toughness(haven)), (Some(4), Some(3)));
    assert!(s.has_keyword(haven, Keyword::Vigilance));
    let chars = s.characteristics_arc(haven).unwrap();
    assert!(chars.is_creature() && chars.is_land());
    assert!(
        s.objects_matching(&ObjectFilter::creature().subtype("Elf"), P0, None)
            .contains(&haven)
    );
}

// ---------------------------------------------------------------------------
// helpers

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

fn tap_payment(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::from_pool()
    }
}

fn sac_payment(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::from_pool()
    }
}

fn crew(s: &GameState, vehicle: ObjectId, members: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    resolve_top(&activate(s, P0, vehicle, i, vec![], tap_payment(members)).unwrap())
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

// ---------------------------------------------------------------------------
// Bloodline Pretender

/// "Changeling. As this creature enters, choose a creature type. Whenever
/// another creature you control of the chosen type enters, put a +1/+1
/// counter on this creature."
#[test]
fn bloodline_pretender_grows_for_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[BLOODLINE_PRETENDER, JASPERA_SENTINEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BLOODLINE_PRETENDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Elf");
    let s = settle(&s);
    let pretender = s.find_on_battlefield(P0, &BLOODLINE_PRETENDER).unwrap();
    assert!(s.has_keyword(pretender, Keyword::Changeling));
    let s = cast_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(plus_counters(&s, pretender), 0);
    let s = cast_settle(&s, &JASPERA_SENTINEL, vec![]);
    assert_eq!(plus_counters(&s, pretender), 1);
}

// ---------------------------------------------------------------------------
// Colossal Plow

/// "Whenever this Vehicle attacks, add {W}{W}{W} and you gain 3 life. Until
/// end of turn, you don't lose this mana as steps and phases end."
#[test]
fn colossal_plow_adds_mana_that_lasts_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[COLOSSAL_PLOW, HILL_GIANT, SERRA_ANGEL])
        .build();
    let plow = s.find_on_battlefield(P0, &COLOSSAL_PLOW).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(
        activate(
            &s,
            P0,
            plow,
            ability_index(&s, plow, "Crew"),
            vec![],
            tap_payment(&[giant])
        )
        .is_err(),
        "power 3 isn't enough for crew 6"
    );
    let s = crew(&s, plow, &[giant, angel]);
    assert_eq!((s.power(plow), s.toughness(plow)), (Some(6), Some(3)));
    let s = to_attackers(&s);
    let s = settle(&attack(&s, P0, &[plow], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 3);
    assert_eq!(s.player(P0).life, 23);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 3);
}

// ---------------------------------------------------------------------------
// Cosmos Elixir

fn elixir_end_step(life: i32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[COSMOS_ELIXIR])
        .life(P0, life)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    settle(&s)
}

/// "At the beginning of your end step, draw a card if your life total is
/// greater than your starting life total. Otherwise, you gain 2 life."
#[test]
fn cosmos_elixir_draws_above_starting_life_else_gains_two() {
    let s = elixir_end_step(21);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 21);
    let s = elixir_end_step(20);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).life, 22);
    let s = elixir_end_step(12);
    assert_eq!(s.player(P0).life, 14);
}

// ---------------------------------------------------------------------------
// Funeral Longboat

#[test]
fn funeral_longboat_crews_with_one_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FUNERAL_LONGBOAT, SAVANNAH_LIONS])
        .build();
    let boat = s.find_on_battlefield(P0, &FUNERAL_LONGBOAT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = crew(&s, boat, &[lions]);
    assert_eq!((s.power(boat), s.toughness(boat)), (Some(3), Some(3)));
    assert!(s.has_keyword(boat, Keyword::Vigilance));
}

// ---------------------------------------------------------------------------
// Maskwood Nexus

#[test]
fn maskwood_nexus_makes_your_creatures_every_type() {
    let s = Scenario::new()
        .battlefield(P0, &[MASKWOOD_NEXUS, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[HILL_GIANT])
        .graveyard(P0, &[SERRA_ANGEL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let in_hand = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let in_yard = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let is_all = |id| {
        let c = s.characteristics(id).unwrap();
        c.has_subtype("Elf") && c.has_subtype("Goblin")
    };
    assert!(is_all(bears));
    assert!(is_all(in_hand));
    assert!(is_all(in_yard));
    assert!(!is_all(lions), "the opponent's creature isn't");
}

#[test]
fn maskwood_nexus_makes_a_changeling_token() {
    let s = Scenario::new()
        .battlefield(P0, &[MASKWOOD_NEXUS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let nexus = s.find_on_battlefield(P0, &MASKWOOD_NEXUS).unwrap();
    let index = ability_index(&s, nexus, "Create a 2/2");
    let s = settle(&activate(&s, P0, nexus, index, vec![], Payment::from_pool()).unwrap());
    let shifter = s
        .permanents()
        .find(|o| o.card.name == "Shapeshifter Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(shifter), Some(2));
    assert!(s.has_keyword(shifter, Keyword::Changeling));
}

// ---------------------------------------------------------------------------
// Pyre of Heroes

fn pyre_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[PYRE_OF_HEROES, JASPERA_SENTINEL])
        .library(
            P0,
            &[GRIZZLY_BEARS, GRIZZLED_OUTRIDER, ELVISH_WARMASTER, FOREST],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

/// "Search your library for a creature card that shares a creature type with
/// the sacrificed creature and has mana value equal to 1 plus that creature's
/// mana value." Jaspera Sentinel (Elf, mana value 1) finds Elvish Warmaster
/// (Elf, mana value 2), not the Bears (mana value 2, no shared type) nor the
/// mana value 5 Elf.
#[test]
fn pyre_of_heroes_finds_a_creature_one_mana_value_higher() {
    let s = pyre_position();
    let pyre = s.find_on_battlefield(P0, &PYRE_OF_HEROES).unwrap();
    let sentinel = s.find_on_battlefield(P0, &JASPERA_SENTINEL).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let outrider = find_in_library(&s, P0, &GRIZZLED_OUTRIDER).unwrap();
    let warmaster = find_in_library(&s, P0, &ELVISH_WARMASTER).unwrap();
    let index = ability_index(&s, pyre, "Search your library");
    let s = activate(&s, P0, pyre, index, vec![], sac_payment(&[sentinel])).unwrap();
    let s = resolve_top(&s);
    for bad in [bears, outrider] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bad]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose(&s, P0, vec![warmaster]));
    assert!(s.find_on_battlefield(P0, &ELVISH_WARMASTER).is_some());
    assert!(s.find_on_battlefield(P0, &JASPERA_SENTINEL).is_none());
}

// ---------------------------------------------------------------------------
// Raiders' Karve

fn karve_attack(top: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[RAIDERS_KARVE, HILL_GIANT])
        .library(P0, &[top, ISLAND])
        .build();
    let karve = s.find_on_battlefield(P0, &RAIDERS_KARVE).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = crew(&s, karve, &[giant]);
    let s = to_attackers(&s);
    settle(&attack(&s, P0, &[karve], P1))
}

/// "Look at the top card of your library. If it's a land card, you may put
/// it onto the battlefield tapped."
#[test]
fn raiders_karve_puts_a_top_land_onto_the_battlefield_tapped() {
    let s = karve_attack(FOREST);
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        settle(&choose(&s, P0, vec![forest]))
    } else {
        s
    };
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn raiders_karve_leaves_a_nonland_top_card() {
    let s = karve_attack(GRIZZLY_BEARS);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Raven Wings

#[test]
fn raven_wings_gives_flying_and_the_bird_type() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVEN_WINGS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let wings = s.find_on_battlefield(P0, &RAVEN_WINGS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, wings, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            wings,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Bird") && c.has_subtype("Bear"));
}

// ---------------------------------------------------------------------------
// Runed Crown

/// "When this Equipment enters, you may search your library, hand, and/or
/// graveyard for a Rune card and put it onto the battlefield attached to this
/// Equipment."
#[test]
fn runed_crown_fetches_a_rune_from_the_library() {
    let s = Scenario::new()
        .hand(P0, &[RUNED_CROWN])
        .library(P0, &[GRIZZLY_BEARS, RUNE_OF_MIGHT, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &RUNED_CROWN, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Which zones to search: the library alone.
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 0)
    } else {
        s
    };
    let rune = find_in_library(&s, P0, &RUNE_OF_MIGHT).unwrap();
    let s = settle(&choose(&s, P0, vec![rune]));
    let rune = s.find_on_battlefield(P0, &RUNE_OF_MIGHT).unwrap();
    let crown = s.find_on_battlefield(P0, &RUNED_CROWN).unwrap();
    assert_eq!(s.object(rune).unwrap().attached_to, Some(crown));
}

#[test]
fn runed_crown_may_decline() {
    let s = Scenario::new()
        .hand(P0, &[RUNED_CROWN])
        .library(P0, &[RUNE_OF_MIGHT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &RUNED_CROWN, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = settle(&option(&s, P0, 0));
    assert!(find_in_library(&s, P0, &RUNE_OF_MIGHT).is_some());
}

// ---------------------------------------------------------------------------
// Scorn Effigy

#[test]
fn scorn_effigy_is_foretold_and_cast_for_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[SCORN_EFFIGY])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let effigy = s.find_in_hand(P0, &SCORN_EFFIGY).unwrap();
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card: effigy,
            payment: Payment::tap(&lands),
        },
    );
    let foretold = exiled(&s, &SCORN_EFFIGY);
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let s = settle(
        &cast_from(
            &g.s,
            P0,
            foretold,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let effigy = s.find_on_battlefield(P0, &SCORN_EFFIGY).unwrap();
    assert_eq!((s.power(effigy), s.toughness(effigy)), (Some(2), Some(3)));
}

// ---------------------------------------------------------------------------
// Weathered Runestone

/// "Nonland permanent cards in graveyards and libraries can't enter the
/// battlefield."
#[test]
fn weathered_runestone_keeps_creature_cards_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[WEATHERED_RUNESTONE, THE_CAULDRON_OF_ETERNITY])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cauldron = s
        .find_on_battlefield(P0, &THE_CAULDRON_OF_ETERNITY)
        .unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, cauldron, "Return target creature card");
    let s = settle(
        &activate(
            &s,
            P0,
            cauldron,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// The snow dual lands

/// Each is a snow land of two basic land types that enters tapped and taps
/// for either color.
#[test]
fn snow_duals_enter_tapped_and_tap_for_both_colors() {
    let duals: [(OracleId, &str, ManaType, ManaType); 5] = [
        (ALPINE_MEADOW, "Mountain", ManaType::Red, ManaType::White),
        (ARCTIC_TREELINE, "Forest", ManaType::Green, ManaType::White),
        (
            GLACIAL_FLOODPLAIN,
            "Plains",
            ManaType::White,
            ManaType::Blue,
        ),
        (HIGHLAND_FOREST, "Mountain", ManaType::Red, ManaType::Green),
        (ICE_TUNNEL, "Island", ManaType::Blue, ManaType::Black),
    ];
    for (card, first_type, a, b) in duals {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_in_hand(P0, &card).unwrap();
        let s = act(&s, GameAction::play_land(P0, id).build());
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(land).unwrap().tapped, "{card:?} enters tapped");
        let c = s.characteristics(land).unwrap();
        assert!(c.supertypes.contains(&Supertype::Snow));
        assert!(c.has_subtype(first_type));
        // On the battlefield untapped, it makes either color.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        let i = mana_abilities(&s, land)[0];
        for want in [a, b] {
            let after = activate_for_mana(&s, P0, land, i, Payment::default(), want).unwrap();
            assert_eq!(after.player(P0).mana_pool.get(want), 1);
        }
    }
}

// ---------------------------------------------------------------------------
// The sacrifice lands

fn sac_land_activate(
    land: &OracleId,
    extra: impl Fn(Scenario) -> Scenario,
    fragment: &str,
    targets: impl Fn(&GameState) -> Vec<Target>,
    pool: &[(ManaType, u32)],
    sacrifice_extra: impl Fn(&GameState) -> Vec<ObjectId>,
) -> GameState {
    let mut sc = extra(Scenario::new().battlefield(P0, std::slice::from_ref(land)));
    for (m, n) in pool {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    let id = s.find_on_battlefield(P0, land).unwrap();
    let index = ability_index(&s, id, fragment);
    let mut ids = vec![id];
    ids.extend(sacrifice_extra(&s));
    let _ = ids;
    let t = targets(&s);
    let extra_ids = sacrifice_extra(&s);
    let payment = if extra_ids.is_empty() {
        Payment::from_pool()
    } else {
        sac_payment(&extra_ids)
    };
    let s = activate(&s, P0, id, index, t, payment).unwrap();
    settle(&s)
}

#[test]
fn axgard_armory_fetches_an_aura_and_an_equipment() {
    let s = sac_land_activate(
        &AXGARD_ARMORY,
        |sc| {
            sc.library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    TALL_AS_A_BEANSTALK,
                    CRYSTAL_SLIPPER,
                    ARACHNOFORM,
                ],
            )
        },
        "Search your library",
        |_| vec![],
        &[(ManaType::Red, 2), (ManaType::White, 2)],
        |_| vec![],
    );
    let s = if s.pending.is_some() {
        let aura = find_in_library(&s, P0, &TALL_AS_A_BEANSTALK).unwrap();
        let equipment = find_in_library(&s, P0, &CRYSTAL_SLIPPER).unwrap();
        settle(&choose(&s, P0, vec![aura, equipment]))
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &TALL_AS_A_BEANSTALK).is_some());
    assert!(s.find_in_hand(P0, &CRYSTAL_SLIPPER).is_some());
    assert!(s.find_on_battlefield(P0, &AXGARD_ARMORY).is_none());
}

#[test]
fn bretagard_stronghold_pumps_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BRETAGARD_STRONGHOLD, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let land = s.find_on_battlefield(P0, &BRETAGARD_STRONGHOLD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, land, "Put a +1/+1 counter");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            index,
            vec![Target::Object(bears), Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 1);
    assert_eq!(plus_counters(&s, lions), 1);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(s.has_keyword(lions, Keyword::Vigilance));
    assert!(s.find_on_battlefield(P0, &BRETAGARD_STRONGHOLD).is_none());
}

#[test]
fn gates_of_istfell_gains_and_draws() {
    let s = sac_land_activate(
        &GATES_OF_ISTFELL,
        |sc| sc.unknown_library(P0, 5),
        "You gain 2 life",
        |_| vec![],
        &[
            (ManaType::White, 3),
            (ManaType::Blue, 2),
            (ManaType::Colorless, 0),
        ],
        |_| vec![],
    );
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn gnottvold_slumbermound_destroys_a_land_and_makes_a_troll() {
    let s = Scenario::new()
        .battlefield(P0, &[GNOTTVOLD_SLUMBERMOUND])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let land = s.find_on_battlefield(P0, &GNOTTVOLD_SLUMBERMOUND).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let index = ability_index(&s, land, "Destroy target land");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    let troll = s
        .permanents()
        .find(|o| o.card.name == "Troll Warrior Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(troll), Some(4));
    assert!(s.has_keyword(troll, Keyword::Trample));
}

#[test]
fn great_hall_of_starnheim_sacrifices_itself_and_a_creature_for_an_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_HALL_OF_STARNHEIM, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let hall = s.find_on_battlefield(P0, &GREAT_HALL_OF_STARNHEIM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, hall, "Create a 4/4");
    assert!(
        activate(&s, P0, hall, index, vec![], Payment::from_pool()).is_err(),
        "needs a creature to sacrifice"
    );
    let s = settle(&activate(&s, P0, hall, index, vec![], sac_payment(&[bears])).unwrap());
    let angel = s
        .permanents()
        .find(|o| o.card.name == "Angel Warrior Token")
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
    assert!(
        s.find_on_battlefield(P0, &GREAT_HALL_OF_STARNHEIM)
            .is_none()
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn immersturm_skullcairn_burns_and_makes_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMERSTURM_SKULLCAIRN])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let land = s.find_on_battlefield(P0, &IMMERSTURM_SKULLCAIRN).unwrap();
    let index = ability_index(&s, land, "3 damage");
    let s = settle(
        &activate(
            &s,
            P0,
            land,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.player(P1).hand.is_empty());
}

// ---------------------------------------------------------------------------
// Replicating Ring

#[test]
fn replicating_ring_taps_for_any_color_and_is_snow() {
    let s = Scenario::new().battlefield(P0, &[REPLICATING_RING]).build();
    let ring = s.find_on_battlefield(P0, &REPLICATING_RING).unwrap();
    assert!(
        s.characteristics(ring)
            .unwrap()
            .supertypes
            .contains(&Supertype::Snow)
    );
    let i = mana_abilities(&s, ring)[0];
    let s = activate_for_mana(&s, P0, ring, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// "At the beginning of your upkeep, put a night counter on this artifact.
/// Then if it has eight or more night counters on it, remove all of them and
/// create eight colorless snow artifact tokens named Replicated Ring."
#[test]
fn replicating_ring_replicates_on_the_eighth_night_counter() {
    let night = CounterKind::Named("night".into());
    let build = |counters: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[REPLICATING_RING])
            .counters(P0, &REPLICATING_RING, night.clone(), counters)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P0 && s.priority.is_some()
        });
        settle(&s)
    };
    let s = build(6);
    let ring = s.find_on_battlefield(P0, &REPLICATING_RING).unwrap();
    assert_eq!(
        s.object(ring).unwrap().counters.get(&night).copied(),
        Some(7)
    );
    assert_eq!(count_named(&s, P0, "Replicated Ring"), 0);
    let s = build(7);
    let ring = s.find_on_battlefield(P0, &REPLICATING_RING).unwrap();
    assert_eq!(s.object(ring).unwrap().counters.get(&night).copied(), None);
    assert_eq!(count_named(&s, P0, "Replicated Ring"), 8);
}

// ---------------------------------------------------------------------------
// The rest of the snow lands

#[test]
fn the_other_snow_duals_enter_tapped_and_tap_for_both_colors() {
    let duals: [(OracleId, &str, ManaType, ManaType); 5] = [
        (RIMEWOOD_FALLS, "Forest", ManaType::Green, ManaType::Blue),
        (
            SNOWFIELD_SINKHOLE,
            "Plains",
            ManaType::White,
            ManaType::Black,
        ),
        (SULFUROUS_MIRE, "Swamp", ManaType::Black, ManaType::Red),
        (VOLATILE_FJORD, "Island", ManaType::Blue, ManaType::Red),
        (WOODLAND_CHASM, "Swamp", ManaType::Black, ManaType::Green),
    ];
    for (card, first_type, a, b) in duals {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_in_hand(P0, &card).unwrap();
        let s = act(&s, GameAction::play_land(P0, id).build());
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(land).unwrap().tapped);
        let c = s.characteristics(land).unwrap();
        assert!(c.supertypes.contains(&Supertype::Snow));
        assert!(c.has_subtype(first_type));
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        let i = mana_abilities(&s, land)[0];
        for want in [a, b] {
            let after = activate_for_mana(&s, P0, land, i, Payment::default(), want).unwrap();
            assert_eq!(after.player(P0).mana_pool.get(want), 1);
        }
    }
}

/// The basic snow lands are snow, basic, and tap for their color.
#[test]
fn snow_covered_basics_tap_for_their_color() {
    let basics: [(OracleId, &str, ManaType); 4] = [
        (SNOW_COVERED_PLAINS, "Plains", ManaType::White),
        (SNOW_COVERED_ISLAND, "Island", ManaType::Blue),
        (SNOW_COVERED_SWAMP, "Swamp", ManaType::Black),
        (SNOW_COVERED_MOUNTAIN, "Mountain", ManaType::Red),
    ];
    for (card, land_type, color) in basics {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        let c = s.characteristics(land).unwrap();
        assert!(c.supertypes.contains(&Supertype::Snow));
        assert!(c.supertypes.contains(&Supertype::Basic));
        assert!(c.has_subtype(land_type));
        assert!(!s.object(land).unwrap().tapped);
        let i = mana_abilities(&s, land);
        let after = if let Some(i) = i.first() {
            activate_for_mana(&s, P0, land, *i, Payment::default(), color).unwrap()
        } else {
            activate(&s, P0, land, 0, vec![], Payment::default()).unwrap()
        };
        assert_eq!(after.player(P0).mana_pool.get(color), 1);
    }
}

/// Shimmerdrift Vale: "This land enters tapped. As this land enters, choose
/// a color. {T}: Add one mana of the chosen color."
#[test]
fn shimmerdrift_vale_taps_for_the_chosen_color() {
    let s = Scenario::new().hand(P0, &[SHIMMERDRIFT_VALE]).build();
    let id = s.find_in_hand(P0, &SHIMMERDRIFT_VALE).unwrap();
    let s = act(&s, GameAction::play_land(P0, id).build());
    let s = option(&s, P0, 3);
    let vale = s.find_on_battlefield(P0, &SHIMMERDRIFT_VALE).unwrap();
    assert!(s.object(vale).unwrap().tapped);
    assert!(
        s.characteristics(vale)
            .unwrap()
            .supertypes
            .contains(&Supertype::Snow)
    );
}

#[test]
fn port_of_karfell_mills_four_and_reanimates_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[PORT_OF_KARFELL])
        .library(
            P0,
            &[SAVANNAH_LIONS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let port = s.find_on_battlefield(P0, &PORT_OF_KARFELL).unwrap();
    let index = ability_index(&s, port, "Mill four cards");
    let s = activate(&s, P0, port, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&choose(&s, P0, vec![lions]));
    let back = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(s.object(back).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn skemfar_elderhall_shrinks_a_creature_and_makes_two_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[SKEMFAR_ELDERHALL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hall = s.find_on_battlefield(P0, &SKEMFAR_ELDERHALL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, hall, "Elf Warrior");
    let s = settle(
        &activate(
            &s,
            P0,
            hall,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(count_named(&s, P0, "Elf Warrior Token"), 2);
}

#[test]
fn surtland_frostpyre_scries_and_damages_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SURTLAND_FROSTPYRE, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let pyre = s.find_on_battlefield(P0, &SURTLAND_FROSTPYRE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, pyre, "Scry 2");
    let s = activate(&s, P0, pyre, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = keep_all(&s);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Tyrite Sanctum: "{2}, {T}: Target legendary creature becomes a God in
/// addition to its other types. Put a +1/+1 counter on it." and "{4}, {T},
/// Sacrifice this land: Put an indestructible counter on target God."
#[test]
fn tyrite_sanctum_makes_a_legend_a_god_and_then_indestructible() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TYRITE_SANCTUM,
                TYRITE_SANCTUM,
                SYR_FAREN_THE_HENGEHAMMER,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let sanctums = s.find_all_on_battlefield(P0, &TYRITE_SANCTUM);
    let faren = s
        .find_on_battlefield(P0, &SYR_FAREN_THE_HENGEHAMMER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let make_god = ability_index(&s, sanctums[0], "becomes a God");
    assert!(
        activate(
            &s,
            P0,
            sanctums[0],
            make_god,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not legendary"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            sanctums[0],
            make_god,
            vec![Target::Object(faren)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.characteristics(faren).unwrap().has_subtype("God"));
    assert_eq!(plus_counters(&s, faren), 1);
    let indestructible = ability_index(&s, sanctums[1], "indestructible counter");
    let s = settle(
        &activate(
            &s,
            P0,
            sanctums[1],
            indestructible,
            vec![Target::Object(faren)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(faren, Keyword::Indestructible));
    assert!(s.object(sanctums[1]).is_none());
}

/// The World Tree: "As long as you control six or more lands, lands you
/// control have '{T}: Add one mana of any color.'"
#[test]
fn the_world_tree_grants_any_color_mana_with_six_lands() {
    let build = |forests: usize| {
        Scenario::new()
            .battlefield(P0, &[THE_WORLD_TREE])
            .battlefield(P0, &vec![FOREST; forests])
            .build()
    };
    let s = build(4);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert_eq!(mana_abilities(&s, forest).len(), 1, "five lands: not yet");
    let s = build(5);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert_eq!(mana_abilities(&s, forest).len(), 2);
}

#[test]
fn the_world_tree_fetches_all_the_gods() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WORLD_TREE])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                SYR_FAREN_THE_HENGEHAMMER,
                REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD,
                HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS,
            ],
        )
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let tree = s.find_on_battlefield(P0, &THE_WORLD_TREE).unwrap();
    let index = ability_index(&s, tree, "God cards");
    let s = activate(&s, P0, tree, index, vec![], Payment::from_pool()).unwrap();
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        let gods: Vec<ObjectId> = s
            .player(P0)
            .library
            .iter()
            .copied()
            .filter(|id| {
                s.object(*id)
                    .unwrap()
                    .card
                    .subtypes
                    .iter()
                    .any(|t| t == "God")
            })
            .collect();
        s = choose(&s, P0, gods);
    }
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD)
            .is_some()
    );
    assert!(
        s.find_on_battlefield(P0, &HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS)
            .is_some()
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P0, &SYR_FAREN_THE_HENGEHAMMER)
            .is_none()
    );
}

// ---------------------------------------------------------------------------

/// Weathered Runestone: no spells from graveyards or libraries, but a land
/// card can still be put onto the battlefield from a graveyard.
#[test]
fn weathered_runestone_stops_casting_from_graveyards_but_not_lands() {
    let build = |runestone: bool| {
        let mut b = Scenario::new()
            .graveyard(P0, &[HOMESTEAD_COURAGE, FOREST])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .card_in_hand(
                P0,
                CardDefinition::sorcery(OracleId::new("test-raise"), "Raise Land", "{0}").spell(
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                    )],
                    Effect::put_onto_battlefield(Objects::Target(0)),
                ),
            )
            .mana(P0, ManaType::White, 1);
        if runestone {
            b = b.battlefield(P0, &[WEATHERED_RUNESTONE]);
        }
        b.build()
    };
    let flashback = |s: &GameState| {
        let card = s.find_in_graveyard(P0, &HOMESTEAD_COURAGE).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        cast_from(
            s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
    };
    assert!(flashback(&build(false)).is_ok());
    assert!(
        flashback(&build(true)).is_err(),
        "no casting from a graveyard"
    );
    // A land card still comes from the graveyard.
    let s = build(true);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-raise"),
        vec![Target::Object(forest)],
        Payment::default(),
    ));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Skemfar Elderhall: with no target the tokens are still made; if the only
/// target becomes illegal nothing happens.
#[test]
fn skemfar_elderhall_handles_no_target_and_an_illegal_target() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SKEMFAR_ELDERHALL])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let hall = s.find_on_battlefield(P0, &SKEMFAR_ELDERHALL).unwrap();
    let i = ability_index(&s, hall, "Elf Warrior");
    let none = settle(&activate(&s, P0, hall, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        count_named(&none, P0, "Elf Warrior Token"),
        2,
        "up to one target"
    );
    // The target dies in response: the ability does nothing.
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = activate(
        &s,
        P0,
        hall,
        i,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(
        count_named(&s, P0, "Elf Warrior Token"),
        0,
        "no legal target: no tokens"
    );
}

/// Shimmerdrift Vale: it taps for the chosen color.
#[test]
fn shimmerdrift_vale_taps_for_the_chosen_color_later() {
    let s = Scenario::new()
        .hand(P0, &[SHIMMERDRIFT_VALE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = s.find_in_hand(P0, &SHIMMERDRIFT_VALE).unwrap();
    let s = act(&s, GameAction::play_land(P0, id).build());
    let s = option(&s, P0, 3);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let vale = s.find_on_battlefield(P0, &SHIMMERDRIFT_VALE).unwrap();
    let i = mana_abilities(&s, vale)[0];
    let s = act(&s, GameAction::activate(P0, vale, i).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 0);
}

/// Runed Crown: the hand and graveyard are searched too, without a shuffle
/// when the library isn't, and it gives +1/+1.
#[test]
fn runed_crown_searches_hand_and_graveyard_without_shuffling() {
    let s = Scenario::new()
        .hand(P0, &[RUNED_CROWN, RUNE_OF_MIGHT])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let before = s.player(P0).library.clone();
    let s = resolve_top(&cast(&s, P0, &RUNED_CROWN, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Choose the zones to search: scan for the one that offers the hand's
    // Rune card.
    let mut found = None;
    for zone in 0..8 {
        let t = option(&s, P0, zone);
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = &t.pending
        {
            let in_hand = candidates.iter().copied().find(|id| {
                t.object(*id)
                    .is_some_and(|o| o.zone == Zone::Hand(P0) && o.card.name == "Rune of Might")
            });
            if let Some(rune) = in_hand {
                found = Some((t, rune));
                break;
            }
        }
    }
    let (t, rune) = found.expect("the hand's Rune is offered");
    let t = settle(&choose(&t, P0, vec![rune]));
    let rune = t.find_on_battlefield(P0, &RUNE_OF_MIGHT).unwrap();
    let crown = t.find_on_battlefield(P0, &RUNED_CROWN).unwrap();
    assert_eq!(t.object(rune).unwrap().attached_to, Some(crown));
    // Rune of Might drew the top card; the rest is in its old order.
    assert_eq!(t.player(P0).library, before[1..].to_vec(), "not shuffled");
}

/// Runed Crown: equipped creature gets +1/+1.
#[test]
fn runed_crown_gives_plus_one_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[RUNED_CROWN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let crown = s.find_on_battlefield(P0, &RUNED_CROWN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, crown, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            crown,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Raiders' Karve: the look at a land is a real choice and can be declined.
#[test]
fn raiders_karve_asks_and_may_decline_a_land() {
    let s = karve_attack(FOREST);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ));
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(find_in_library(&s, P0, &FOREST).is_some());
}

/// Maskwood Nexus: creature spells on the stack and creature cards in the
/// library and in exile are every type too.
#[test]
fn maskwood_nexus_covers_spells_libraries_and_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[MASKWOOD_NEXUS])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[SERRA_ANGEL])
        .exile(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let is_all = |s: &GameState, id| {
        let c = s.characteristics(id).unwrap();
        c.has_subtype("Elf") && c.has_subtype("Goblin")
    };
    let top = s.player(P0).library[0];
    assert!(is_all(&s, top), "in the library");
    let lions = exiled(&s, &SAVANNAH_LIONS);
    assert!(is_all(&s, lions), "in exile");
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    assert!(is_all(&s, spell), "on the stack");
}
