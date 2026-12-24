//! Behaviour tests for the colorless Ravnica: City of Guilds (RAV) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Spectral Searchlight: chosen for the opponent, the opponent picks the
/// color of the mana they get; for its controller, the controller names it.
#[test]
fn spectral_searchlight_the_chosen_player_picks_the_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECTRAL_SEARCHLIGHT])
        .build();
    let light = s.find_on_battlefield(P0, &SPECTRAL_SEARCHLIGHT).unwrap();
    let action = GameAction::activate(P0, light, 0)
        .payment(Payment {
            additional: vec![AdditionalCost::ManaAbilityPlayer {
                source: light,
                ability: 0,
                player: P1,
            }],
            ..Payment::default()
        })
        .build();
    let asked = apply(&s, action, &ApplyFlags::NONE).unwrap();
    let Some(Decision::ChooseManaForChosenPlayer {
        player, options, ..
    }) = &asked.pending
    else {
        panic!("{:?}", asked.pending);
    };
    assert_eq!(*player, P1);
    let blue = options.iter().position(|m| *m == ManaType::Blue).unwrap();
    let s2 = option(&asked, P1, blue);
    assert_eq!(s2.player(P1).mana_pool.total(), 1);
    assert_eq!(s2.player(P0).mana_pool.total(), 0);
}

/// Leashling: "Put a card from your hand on top of your library: Return
/// this creature to its owner's hand." The card goes on top; with an empty
/// hand it can't be activated.
#[test]
fn leashling_puts_a_card_on_top_to_return_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[LEASHLING])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let me = s.find_on_battlefield(P0, &LEASHLING).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(bears)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], pay).unwrap());
    assert!(s.find_in_hand(P0, &LEASHLING).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(GRIZZLY_BEARS));
    let empty = Scenario::new().battlefield(P0, &[LEASHLING]).build();
    let me = empty.find_on_battlefield(P0, &LEASHLING).unwrap();
    assert!(activate(&empty, P0, me, 0, vec![], Payment::default()).is_err());
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn life_of(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn equip(s: &GameState, gear: ObjectId, to: ObjectId) -> GameState {
    let i = ability_index(s, gear, "Equip");
    resolve_top(
        &activate(
            s,
            P0,
            gear,
            i,
            vec![Target::Object(to)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Bloodletter Quill: "{2}, {T}, Put a blood counter on this artifact: Draw a card,
/// then you lose 1 life for each blood counter on this artifact. {U}{B}: Remove a
/// blood counter from this artifact."
#[test]
fn bloodletter_quill_costs_more_life_each_use() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODLETTER_QUILL])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .counters(
            P0,
            &BLOODLETTER_QUILL,
            CounterKind::Named("blood".into()),
            1,
        )
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let quill = s.find_on_battlefield(P0, &BLOODLETTER_QUILL).unwrap();
    let draw = ability_index(&s, quill, "Draw a card");
    let rem = ability_index(&s, quill, "Remove a blood counter");
    let c = resolve_top(&activate(&s, P0, quill, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.player(P0).hand.len(), 1);
    assert_eq!(life_of(&c, P0), 18, "two blood counters now");
    // In response, removing a counter lowers the life lost.
    let a = activate(&s, P0, quill, draw, vec![], Payment::from_pool()).unwrap();
    let a = activate(&a, P0, quill, rem, vec![], Payment::from_pool());
    // The quill is tapped but the remove ability has no {T} cost.
    let a = resolve_top(&resolve_top(&a.unwrap()));
    assert_eq!(
        life_of(&a, P0),
        19,
        "one counter was removed before the life loss"
    );
}

/// The Signets: "{1}, {T}: Add" two colors.
#[test]
fn rav_signets_add_two_colors() {
    for (signet, a, b) in [
        (DIMIR_SIGNET, ManaType::Blue, ManaType::Black),
        (GOLGARI_SIGNET, ManaType::Black, ManaType::Green),
        (SELESNYA_SIGNET, ManaType::Green, ManaType::White),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&signet))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let id = s.find_on_battlefield(P0, &signet).unwrap();
        let c = activate_for_mana(&s, P0, id, 0, Payment::from_pool(), a).unwrap();
        assert_eq!(c.player(P0).mana_pool.get(a), 1);
        assert_eq!(c.player(P0).mana_pool.get(b), 1);
        assert!(c.object(id).unwrap().tapped);
    }
}

/// The bouncelands: enter tapped, return a land you control (itself with no other
/// land), tap for two colors.
#[test]
fn rav_bouncelands_return_a_land_and_tap_for_two() {
    for (land, a, b) in [
        (DIMIR_AQUEDUCT, ManaType::Blue, ManaType::Black),
        (GOLGARI_ROT_FARM, ManaType::Black, ManaType::Green),
        (SELESNYA_SANCTUARY, ManaType::Green, ManaType::White),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        let c = play_land(&s, P0, &land);
        let c = choose(&resolve_top(&c), P0, vec![forest]);
        assert!(c.find_in_hand(P0, &FOREST).is_some());
        assert!(
            c.object(c.find_on_battlefield(P0, &land).unwrap())
                .unwrap()
                .tapped
        );
        let t = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .build();
        let id = t.find_on_battlefield(P0, &land).unwrap();
        let t = activate_for_mana(&t, P0, id, 2, Payment::default(), a).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(a), 1);
        assert_eq!(t.player(P0).mana_pool.get(b), 1);
    }
    let s = Scenario::new().hand(P0, &[GOLGARI_ROT_FARM]).build();
    let c = resolve_top(&play_land(&s, P0, &GOLGARI_ROT_FARM));
    assert!(
        c.find_in_hand(P0, &GOLGARI_ROT_FARM).is_some(),
        "returns itself"
    );
}

/// Bottled Cloister: "At the beginning of each opponent's upkeep, exile all cards
/// from your hand face down. At the beginning of your upkeep, return all cards you
/// own exiled with this artifact to your hand, then draw a card."
#[test]
fn bottled_cloister_hides_your_hand_during_their_turn() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Untap)
        .active_player(P1)
        .battlefield(P0, &[BOTTLED_CLOISTER])
        .hand(P0, &[FOREST, ISLAND])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let c = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let c = settle(&c);
    assert_eq!(c.player(P0).hand.len(), 0, "exiled face down");
    let d = advance_until(&c, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let d = settle(&d);
    // Two cards back, then the draw step hasn't happened: one draw from the trigger.
    assert_eq!(d.player(P0).hand.len(), 3);
    assert!(d.find_in_hand(P0, &FOREST).is_some() && d.find_in_hand(P0, &ISLAND).is_some());
}

/// Cloudstone Curio: "Whenever a nonartifact permanent you control enters, you may
/// return another permanent you control that shares a permanent type with it to its
/// owner's hand."
#[test]
fn cloudstone_curio_bounces_a_permanent_sharing_a_type() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[CLOUDSTONE_CURIO, GRIZZLY_BEARS, FOREST])
            .hand(P0, &[HILL_GIANT, ISLAND])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let c = choose(&resolve_top(&c), P0, vec![bears]);
    assert!(
        c.find_in_hand(P0, &GRIZZLY_BEARS).is_some(),
        "the other creature"
    );
    assert!(c.find_on_battlefield(P0, &HILL_GIANT).is_some());
    // The land that enters: only the Forest shares a type.
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let l = resolve_top(&play_land(&s, P0, &ISLAND));
    let l = choose(&l, P0, vec![forest]);
    assert!(l.find_in_hand(P0, &FOREST).is_some());
    assert!(l.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Declined (up to one).
    let d = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let d = choose(&resolve_top(&d), P0, vec![]);
    assert!(d.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Crown of Convergence: "Play with the top card of your library revealed. As long
/// as the top card of your library is a creature card, creatures you control that
/// share a color with that card get +1/+1. {G}{W}: Put the top card of your library
/// on the bottom of your library."
#[test]
fn crown_of_convergence_pumps_creatures_sharing_a_color_with_the_top_card() {
    let build = |top: &[OracleId]| {
        Scenario::new()
            .battlefield(
                P0,
                &[
                    CROWN_OF_CONVERGENCE,
                    GRIZZLY_BEARS,
                    SAVANNAH_LIONS,
                    GLASS_GOLEM,
                ],
            )
            .library(P0, top)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = build(&[GRIZZLY_BEARS, FOREST]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(bears), Some(3), "green, like the top card");
    assert_eq!(s.power(lions), Some(2));
    // A noncreature top card gives nothing.
    let n = build(&[FOREST, GRIZZLY_BEARS]);
    assert_eq!(
        n.power(n.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()),
        Some(2)
    );
    // A colorless creature on top shares no color.
    let g = build(&[GLASS_GOLEM, FOREST]);
    assert_eq!(
        g.power(g.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()),
        Some(2)
    );
    assert_eq!(
        g.power(g.find_on_battlefield(P0, &GLASS_GOLEM).unwrap()),
        Some(6)
    );
    // Moving the top card to the bottom changes it.
    let crown = s.find_on_battlefield(P0, &CROWN_OF_CONVERGENCE).unwrap();
    let i = ability_index(&s, crown, "Put the top card");
    let c = resolve_top(&activate(&s, P0, crown, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        c.power(c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()),
        Some(2)
    );
}

/// Cyclopean Snare: "{3}, {T}: Tap target creature, then return this artifact to its
/// owner's hand."
#[test]
fn cyclopean_snare_taps_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[CYCLOPEAN_SNARE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let snare = s.find_on_battlefield(P0, &CYCLOPEAN_SNARE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(
        &activate(
            &s,
            P0,
            snare,
            0,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.object(giant).unwrap().tapped);
    assert!(c.find_in_hand(P0, &CYCLOPEAN_SNARE).is_some());
}

/// Glass Golem is a 6/2 artifact creature.
#[test]
fn glass_golem_is_a_six_two_artifact_creature() {
    let s = Scenario::new().battlefield(P0, &[GLASS_GOLEM]).build();
    let g = s.find_on_battlefield(P0, &GLASS_GOLEM).unwrap();
    assert_eq!((s.power(g), s.toughness(g)), (Some(6), Some(2)));
    assert!(s.characteristics(g).unwrap().has_type(CardType::Artifact));
}

/// Grifter's Blade: "Flash. As this Equipment enters, choose a creature you control
/// it could be attached to. If you do, it enters attached to that creature.
/// Equipped creature gets +1/+1. Equip {1}"
#[test]
fn grifters_blade_enters_attached_or_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GRIFTERS_BLADE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(&s, P0, &GRIFTERS_BLADE, vec![], Payment::from_pool()));
    let c = if c.pending.is_some() {
        choose(&c, P0, vec![bears])
    } else {
        c
    };
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(3), Some(3)));
    // With no creature it enters unattached.
    let t = Scenario::new()
        .hand(P0, &[GRIFTERS_BLADE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = resolve_top(&cast(&t, P0, &GRIFTERS_BLADE, vec![], Payment::from_pool()));
    assert!(t.find_on_battlefield(P0, &GRIFTERS_BLADE).is_some());
    // Flash: castable on the opponent's turn.
    let f = Scenario::new()
        .active_player(P1)
        .hand(P0, &[GRIFTERS_BLADE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let f = act(&f, GameAction::pass(P1));
    assert!(try_cast(&f, P0, &GRIFTERS_BLADE, vec![], Payment::from_pool()).is_ok());
}

/// Nullstone Gargoyle: "Flying. Whenever the first noncreature spell of a turn is
/// cast, counter that spell." Not the second; creature spells don't count.
#[test]
fn nullstone_gargoyle_counters_only_the_first_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[NULLSTONE_GARGOYLE])
        .hand(P1, &[GRIZZLY_BEARS, SHOCK, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let c = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "creatures aren't countered"
    );
    let d = cast(
        &c,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let d = settle(&resolve_top(&d));
    assert_eq!(life_of(&d, P0), 20, "the first Shock was countered");
    let e = settle(&resolve_top(&cast(
        &d,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )));
    assert_eq!(life_of(&e, P0), 18, "the second resolves");
}

/// Nullstone Gargoyle: a noncreature spell cast before it entered counts.
#[test]
fn nullstone_gargoyle_counts_spells_cast_before_it_entered() {
    let s = Scenario::new()
        .hand(P0, &[NULLSTONE_GARGOYLE, SHOCK])
        .active_player(P0)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 9)
        .build();
    let c = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    assert_eq!(life_of(&c, P1), 18);
    let d = resolve_top(&cast(
        &c,
        P0,
        &NULLSTONE_GARGOYLE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(d.find_on_battlefield(P0, &NULLSTONE_GARGOYLE).is_some());
}

/// Pariah's Shield: "All damage that would be dealt to you is dealt to equipped
/// creature instead." Unattached, it does nothing.
#[test]
fn pariahs_shield_redirects_damage_to_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PARIAHS_SHIELD, SERRA_ANGEL])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let shield = s.find_on_battlefield(P0, &PARIAHS_SHIELD).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    // Unattached: dealt to you.
    let a = act(&s, GameAction::pass(P0));
    let a = settle(&resolve_top(&cast(
        &a,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )));
    assert_eq!(life_of(&a, P0), 18, "unattached: dealt to you");
    // Equipped for real in a main phase, then the damage goes to the creature.
    let e = equip(&s, shield, angel);
    let e = act(&e, GameAction::pass(P0));
    let c = settle(&resolve_top(&cast(
        &e,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )));
    assert_eq!(life_of(&c, P0), 20);
    assert_eq!(c.object(angel).unwrap().damage, 2);
}

/// Peregrine Mask: "Equipped creature has defender, flying, and first strike."
#[test]
fn peregrine_mask_grants_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[PEREGRINE_MASK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mask = s.find_on_battlefield(P0, &PEREGRINE_MASK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = equip(&s, mask, bears);
    for k in [Keyword::Defender, Keyword::Flying, Keyword::FirstStrike] {
        assert!(c.has_keyword(bears, k));
    }
}

/// Plague Boiler: "At the beginning of your upkeep, put a plague counter on this
/// artifact. {1}{B}{G}: Put a plague counter on this artifact or remove a plague
/// counter from it. When this artifact has three or more plague counters on it,
/// sacrifice it. If you do, destroy all nonland permanents."
#[test]
fn plague_boiler_wipes_the_board_at_three_counters() {
    let plague = CounterKind::Named("plague".into());
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUE_BOILER, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .counters(P0, &PLAGUE_BOILER, plague.clone(), 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let boiler = s.find_on_battlefield(P0, &PLAGUE_BOILER).unwrap();
    let i = ability_index(&s, boiler, "Put a plague counter");
    let c = resolve_top(&activate(&s, P0, boiler, i, vec![], Payment::from_pool()).unwrap());
    // Choose to add (the first option): two counters, nothing happens yet.
    let c = option(&c, P0, 0);
    assert_eq!(c.object(boiler).unwrap().counter(&plague), 2);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let t = Scenario::new()
        .battlefield(P0, &[PLAGUE_BOILER, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .counters(P0, &PLAGUE_BOILER, plague.clone(), 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let boiler = t.find_on_battlefield(P0, &PLAGUE_BOILER).unwrap();
    let w = resolve_top(&activate(&t, P0, boiler, i, vec![], Payment::from_pool()).unwrap());
    let w = settle(&option(&w, P0, 0));
    assert!(
        w.find_on_battlefield(P0, &PLAGUE_BOILER).is_none(),
        "sacrificed"
    );
    assert!(w.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(w.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(w.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(w.find_on_battlefield(P0, &FOREST).is_some(), "lands stay");
}

/// Plague Boiler: you can't choose to remove a counter if there isn't one; and the
/// upkeep trigger adds one.
#[test]
fn plague_boiler_upkeep_and_removal() {
    let plague = CounterKind::Named("plague".into());
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .active_player(P0)
        .battlefield(P0, &[PLAGUE_BOILER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let c = settle(&c);
    let boiler = c.find_on_battlefield(P0, &PLAGUE_BOILER).unwrap();
    assert_eq!(c.object(boiler).unwrap().counter(&plague), 1);
    let r = Scenario::new()
        .battlefield(P0, &[PLAGUE_BOILER])
        .counters(P0, &PLAGUE_BOILER, plague.clone(), 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let boiler = r.find_on_battlefield(P0, &PLAGUE_BOILER).unwrap();
    let i = ability_index(&r, boiler, "Put a plague counter");
    let d = resolve_top(&activate(&r, P0, boiler, i, vec![], Payment::from_pool()).unwrap());
    let d = option(&d, P0, 1);
    assert_eq!(d.object(boiler).unwrap().counter(&plague), 0, "removed");
}

/// Sunforger: "Equipped creature gets +4/+0. {R}{W}, Unattach this Equipment: Search
/// your library for a red or white instant card with mana value 4 or less and cast
/// that card without paying its mana cost. Then shuffle." The cost needs it attached.
#[test]
fn sunforger_unattaches_to_cast_an_instant_from_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNFORGER, GRIZZLY_BEARS])
        .library(P0, &[GIANT_GROWTH, LIGHTNING_BOLT, FOREST, DOOM_BLADE])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let forger = s.find_on_battlefield(P0, &SUNFORGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, forger, "Unattach this Equipment");
    assert!(
        activate(&s, P0, forger, i, vec![], Payment::from_pool()).is_err(),
        "must be attached"
    );
    let c = equip(&s, forger, bears);
    assert_eq!(c.power(bears), Some(6));
    let d = resolve_top(&activate(&c, P0, forger, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(d.power(bears), Some(2), "unattached");
    let bolt = find_in_library(&d, P0, &LIGHTNING_BOLT).unwrap();
    for other in [&GIANT_GROWTH, &DOOM_BLADE, &FOREST] {
        let id = find_in_library(&d, P0, other).unwrap();
        assert!(
            apply(
                &d,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![id]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only a red or white instant"
        );
    }
    let e = choose(&d, P0, vec![bolt]);
    let e = settle(&resolve_top(
        &cast_from(&e, P0, bolt, vec![Target::Player(P1)], free()).unwrap(),
    ));
    assert_eq!(life_of(&e, P1), 17, "the Bolt was cast for free");
}

/// Voyager Staff: "{2}, Sacrifice this artifact: Exile target creature. Return the
/// exiled card to the battlefield under its owner's control at the beginning of the
/// next end step." A token doesn't return.
#[test]
fn voyager_staff_blinks_a_creature_until_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[VOYAGER_STAFF])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let staff = s.find_on_battlefield(P0, &VOYAGER_STAFF).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(
        &activate(
            &s,
            P0,
            staff,
            0,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let d = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let d = settle(&d);
    assert!(
        d.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "under its owner's control"
    );
}

#[test]
fn voyager_staff_exiles_a_token_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[VOYAGER_STAFF, VITU_GHAZI_THE_CITY_TREE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tree = s
        .find_on_battlefield(P0, &VITU_GHAZI_THE_CITY_TREE)
        .unwrap();
    let staff = s.find_on_battlefield(P0, &VOYAGER_STAFF).unwrap();
    let i = ability_index(&s, tree, "Create a 1/1");
    let c = settle(&activate(&s, P0, tree, i, vec![], Payment::from_pool()).unwrap());
    let sap = c
        .battlefield
        .iter()
        .copied()
        .find(|id| c.object(*id).unwrap().card.is_token)
        .unwrap();
    let d = resolve_top(
        &activate(
            &c,
            P0,
            staff,
            0,
            vec![Target::Object(sap)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let d = advance_until(&d, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let d = settle(&d);
    assert!(
        !d.battlefield
            .iter()
            .any(|id| d.object(*id).unwrap().card.is_token)
    );
}

/// Duskmantle, House of Shadow: "{T}: Add {C}. {U}{B}, {T}: Target player mills a
/// card."
#[test]
fn duskmantle_mills_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[DUSKMANTLE_HOUSE_OF_SHADOW])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let land = s
        .find_on_battlefield(P0, &DUSKMANTLE_HOUSE_OF_SHADOW)
        .unwrap();
    let i = ability_index(&s, land, "mills a card");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).library.len(), 2);
    let m = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(m.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Sunhome, Fortress of the Legion: "{T}: Add {C}. {2}{R}{W}, {T}: Target creature
/// gains double strike until end of turn."
#[test]
fn sunhome_gives_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNHOME_FORTRESS_OF_THE_LEGION, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let land = s
        .find_on_battlefield(P0, &SUNHOME_FORTRESS_OF_THE_LEGION)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, land, "double strike");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.has_keyword(bears, Keyword::DoubleStrike));
}

/// Svogthos, the Restless Tomb: becomes a black and green Plant Zombie creature
/// with P/T equal to the number of creature cards in your graveyard (it follows the
/// count while animated). It's still a land.
#[test]
fn svogthos_animates_with_graveyard_sized_stats() {
    let s = Scenario::new()
        .battlefield(P0, &[SVOGTHOS_THE_RESTLESS_TOMB])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, LIGHTNING_BOLT])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = s
        .find_on_battlefield(P0, &SVOGTHOS_THE_RESTLESS_TOMB)
        .unwrap();
    let i = ability_index(&s, land, "becomes a black and green");
    let c = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    let ch = c.characteristics(land).unwrap();
    assert!(ch.has_type(CardType::Creature) && ch.has_type(CardType::Land));
    assert!(ch.has_subtype("Plant") && ch.has_subtype("Zombie"));
    assert_eq!(
        (c.power(land), c.toughness(land)),
        (Some(2), Some(2)),
        "two creature cards"
    );
    let g = Scenario::new()
        .battlefield(P0, &[SVOGTHOS_THE_RESTLESS_TOMB])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = g
        .find_on_battlefield(P0, &SVOGTHOS_THE_RESTLESS_TOMB)
        .unwrap();
    let g = resolve_top(&activate(&g, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(g.power(land), Some(3));
}

/// Vitu-Ghazi, the City-Tree: "{T}: Add {C}. {2}{G}{W}, {T}: Create a 1/1 green
/// Saproling creature token."
#[test]
fn vitu_ghazi_makes_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[VITU_GHAZI_THE_CITY_TREE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let tree = s
        .find_on_battlefield(P0, &VITU_GHAZI_THE_CITY_TREE)
        .unwrap();
    let i = ability_index(&s, tree, "Create a 1/1");
    let c = resolve_top(&activate(&s, P0, tree, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        c.battlefield
            .iter()
            .any(|id| c.object(*id).unwrap().card.is_token)
    );
}

/// Plague Boiler: with no plague counter on it, removing one can't be chosen
/// (rule 608.2d).
#[test]
fn plague_boiler_with_no_counters_only_gets_one() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}{G}")
        .battlefield(P0, &[PLAGUE_BOILER])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &PLAGUE_BOILER, "{1}{B}{G}", vec![]).unwrap());
    assert_eq!(s.pending, None);
    let plague = CounterKind::Named("plague".into());
    assert_eq!(
        s.object(bf(&s, P0, &PLAGUE_BOILER))
            .unwrap()
            .counter(&plague),
        1
    );
}
