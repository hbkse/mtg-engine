//! Behaviour tests for the red Zendikar Rising (ZNR) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Leyline Tyrant: "When this creature dies, you may pay any amount of
/// {R}. When you do, it deals that much damage to any target." (rules
/// 107.1c, 603.12: only red mana pays it)
#[test]
fn leyline_tyrant_deals_the_red_mana_paid_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_TYRANT])
        .card_in_hand(P0, doom())
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let tyrant = s.find_on_battlefield(P0, &LEYLINE_TYRANT).unwrap();
    let card = s.find_in_hand_named(P0, "Test Doom").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(tyrant)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1, "red only");
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Leyline Tyrant: "You don't lose unspent red mana as steps and phases
/// end." (rule 106.4)
#[test]
fn leyline_tyrant_keeps_red_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_TYRANT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 0);
}

/// Nahiri's Lithoforming: "Sacrifice X lands. For each land sacrificed
/// this way, draw a card. You may play X additional lands this turn. Lands
/// you control enter tapped this turn."
#[test]
fn nahiris_lithoforming_trades_lands_for_cards_and_land_plays() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[NAHIRIS_LITHOFORMING, FOREST, FOREST, FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand(P0, &NAHIRIS_LITHOFORMING).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert_eq!(s.player(P0).hand.len(), 5, "three Forests and two cards");
    // Three land plays this turn, each land entering tapped.
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(forests.len(), 3);
    assert!(forests.iter().all(|f| s.object(*f).unwrap().tapped));
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn settle(mut s: GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, p, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked_payment() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Plays `land` and resolves the landfall triggers.
fn play(s: &GameState, land: &OracleId) -> GameState {
    settle(play_land(s, P0, land), P0, vec![])
}

// ----- Akoum Hellhound and Skyclave Geopede ----------------------------------------------

#[test]
fn landfall_creatures_grow_for_each_land() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[AKOUM_HELLHOUND, SKYCLAVE_GEOPEDE])
        .build();
    let hound = s.find_on_battlefield(P0, &AKOUM_HELLHOUND).unwrap();
    let geopede = s.find_on_battlefield(P0, &SKYCLAVE_GEOPEDE).unwrap();
    assert_eq!(pt(&s, hound), (Some(0), Some(1)));
    assert_eq!(pt(&s, geopede), (Some(3), Some(1)));
    assert!(s.has_keyword(geopede, Keyword::Trample));
    let s = play(&s, &FOREST);
    assert_eq!(pt(&s, hound), (Some(2), Some(3)));
    assert_eq!(pt(&s, geopede), (Some(5), Some(3)));
}

// ----- Cinderclasm -----------------------------------------------------------------------

#[test]
fn cinderclasm_hits_every_creature_for_one_or_two_when_kicked() {
    for (kicked, bears_survive) in [(false, true), (true, false)] {
        let s = Scenario::new()
            .hand(P0, &[CINDERCLASM])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Red, 3)
            .build();
        let payment = if kicked {
            kicked_payment()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &CINDERCLASM, vec![], payment));
        assert_eq!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            bears_survive
        );
        assert_eq!(
            s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
            bears_survive
        );
        assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    }
}

// ----- Cleansing Wildfire ----------------------------------------------------------------

#[test]
fn cleansing_wildfire_destroys_a_land_and_ramps_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[CLEANSING_WILDFIRE])
        .battlefield(P1, &[FOREST])
        .library(P1, &[ISLAND, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEANSING_WILDFIRE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    // The opponent may fetch a basic land, tapped.
    let s = if s.pending.is_some() {
        option(&s, P1, 1)
    } else {
        s
    };
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let s = choose(&s, P1, vec![island]);
    let new_land = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(s.object(new_land).unwrap().tapped);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Expedition Champion ---------------------------------------------------------------

#[test]
fn expedition_champion_gets_two_power_with_another_warrior() {
    for (extra, power) in [(vec![GOMA_FADA_VANGUARD], 4), (vec![GRIZZLY_BEARS], 2)] {
        let mut field = vec![EXPEDITION_CHAMPION];
        field.extend(extra);
        let s = Scenario::new().battlefield(P0, &field).build();
        let c = s.find_on_battlefield(P0, &EXPEDITION_CHAMPION).unwrap();
        assert_eq!(s.power(c), Some(power));
    }
}

// ----- Fireblade Charger -----------------------------------------------------------------

#[test]
fn fireblade_charger_has_haste_when_equipped_and_pings_its_power_on_death() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[FIREBLADE_CHARGER])
        .attached(P0, &SCAVENGED_BLADE, P0, &FIREBLADE_CHARGER)
        .mana(P0, ManaType::Red, 1)
        .build();
    let charger = s.find_on_battlefield(P0, &FIREBLADE_CHARGER).unwrap();
    assert!(s.has_keyword(charger, Keyword::Haste));
    assert_eq!(s.power(charger), Some(3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(charger)],
        Payment::from_pool(),
    ));
    let s = settle(s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    // Unequipped: no haste.
    let plain = Scenario::new()
        .battlefield(P0, &[FIREBLADE_CHARGER])
        .build();
    let c = plain.find_on_battlefield(P0, &FIREBLADE_CHARGER).unwrap();
    assert!(!plain.has_keyword(c, Keyword::Haste));
}

// ----- Fissure Wizard --------------------------------------------------------------------

#[test]
fn fissure_wizard_may_loot() {
    for discard in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[FISSURE_WIZARD, FOREST])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &FISSURE_WIZARD, vec![], Payment::from_pool()));
        let s = resolve_top(&s);
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = choose(&s, P0, if discard { vec![forest] } else { vec![] });
        assert_eq!(s.find_in_graveyard(P0, &FOREST).is_some(), discard);
        assert_eq!(s.player(P0).hand.len(), 1);
    }
}

// ----- Goma Fada Vanguard ----------------------------------------------------------------

#[test]
fn goma_fada_vanguard_stops_a_small_creature_from_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOMA_FADA_VANGUARD, EXPEDITION_CHAMPION])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let goma = s.find_on_battlefield(P0, &GOMA_FADA_VANGUARD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[goma], P1);
    // Two Warriors: power 2 or less. The Angel (4) is illegal.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(s, P0, vec![Target::Object(bears)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: goma,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "the Bears can't block");
}

// ----- Grotag Night-Runner ---------------------------------------------------------------

#[test]
fn grotag_night_runner_exiles_a_card_to_play_on_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GROTAG_NIGHT_RUNNER])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let g = s.find_on_battlefield(P0, &GROTAG_NIGHT_RUNNER).unwrap();
    let s = attack(&s, P0, &[g], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = settle(s, P0, vec![]);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Inordinate Rage -------------------------------------------------------------------

#[test]
fn inordinate_rage_pumps_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[INORDINATE_RAGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INORDINATE_RAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(5), Some(4)));
    let _ = keep_all(&s);
}

// ----- Magmatic Channeler ----------------------------------------------------------------

#[test]
fn magmatic_channeler_grows_with_four_spells_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGMATIC_CHANNELER])
        .graveyard(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT, CINDERCLASM],
        )
        .build();
    let c = s.find_on_battlefield(P0, &MAGMATIC_CHANNELER).unwrap();
    assert_eq!(pt(&s, c), (Some(4), Some(4)));
    let s = Scenario::new()
        .battlefield(P0, &[MAGMATIC_CHANNELER])
        .graveyard(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, GRIZZLY_BEARS, CINDERCLASM],
        )
        .build();
    let c = s.find_on_battlefield(P0, &MAGMATIC_CHANNELER).unwrap();
    assert_eq!(pt(&s, c), (Some(1), Some(3)));
}

#[test]
fn magmatic_channeler_discards_to_exile_two_and_play_one() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGMATIC_CHANNELER])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let c = s.find_on_battlefield(P0, &MAGMATIC_CHANNELER).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, c, "Exile the top two");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bears)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Molten Blast ----------------------------------------------------------------------

#[test]
fn molten_blast_deals_two_or_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[MOLTEN_BLAST])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let dmg = resolve_top(&cast_mode(
        &s,
        P0,
        &MOLTEN_BLAST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(dmg.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let destroy = resolve_top(&cast_mode(
        &s,
        P0,
        &MOLTEN_BLAST,
        vec![Target::Object(ring)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(destroy.find_in_graveyard(P1, &SOL_RING).is_some());
}

// ----- Moraug, Fury of Akoum -------------------------------------------------------------

#[test]
fn moraug_gets_an_extra_combat_after_a_land_and_untaps_for_it() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield_tapped(P0, &[MORAUG_FURY_OF_AKOUM])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let moraug = s.find_on_battlefield(P0, &MORAUG_FURY_OF_AKOUM).unwrap();
    assert!(s.object(moraug).unwrap().tapped);
    let s = play(&s, &FOREST);
    // The additional combat comes right after this main phase; its
    // beginning untaps Moraug.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(!s.object(moraug).unwrap().tapped);
    // Each time it has attacked this turn: +1/+0.
    assert_eq!(s.power(moraug), Some(6));
    let s = attack(&s, P0, &[moraug], P1);
    assert_eq!(s.power(moraug), Some(7));
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    assert_eq!(s.player(P1).life, 13);
    // Ruling: then the regular combat phase, with no untap.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        s.object(moraug).unwrap().tapped,
        "no untap in the regular combat"
    );
}

// ----- Pyroclastic Hellion ---------------------------------------------------------------

#[test]
fn pyroclastic_hellion_returns_a_land_to_burn_the_opponent() {
    for bounce in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[PYROCLASTIC_HELLION])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .build();
        let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
        let s = resolve_top(&cast(
            &s,
            P0,
            &PYROCLASTIC_HELLION,
            vec![],
            Payment::tap(&lands),
        ));
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(bounce));
        let s = if bounce {
            let land = s.find_all_on_battlefield(P0, &MOUNTAIN)[0];
            choose(&s, P0, vec![land])
        } else {
            s
        };
        let s = settle(s, P0, vec![]);
        assert_eq!(s.player(P1).life, if bounce { 18 } else { 20 });
        assert_eq!(s.find_in_hand(P0, &MOUNTAIN).is_some(), bounce);
    }
}

// ----- Relic Robber ----------------------------------------------------------------------

#[test]
fn relic_robber_gives_the_victim_a_goblin_construct() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RELIC_ROBBER])
        .build();
    let robber = s.find_on_battlefield(P0, &RELIC_ROBBER).unwrap();
    let s = attack(&s, P0, &[robber], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = settle(s, P0, vec![]);
    let construct = s
        .find_on_battlefield_named(P1, "Goblin Construct Token")
        .expect("a token for the player who was hit");
    assert_eq!(pt(&s, construct), (Some(0), Some(1)));
    assert_eq!(count_named(&s, P0, "Goblin Construct Token"), 0);
}

#[test]
fn goblin_construct_can_t_block_and_stings_its_controller() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P0)
        .step(Step::End)
        .permanent(
            P1,
            cards::token(&cards::token_ids::GOBLIN_CONSTRUCT).unwrap(),
        )
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let construct = s
        .find_on_battlefield_named(P1, "Goblin Construct Token")
        .unwrap();
    assert!(
        s.characteristics(construct)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Rockslide Sorcerer ----------------------------------------------------------------

#[test]
fn rockslide_sorcerer_pings_for_instants_sorceries_and_wizards() {
    let s = Scenario::new()
        .hand(P0, &[OPT, GRIZZLY_BEARS])
        .battlefield(P0, &[ROCKSLIDE_SORCERER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1, "a Bear is none of those");
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = settle(s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Roil Eruption ---------------------------------------------------------------------

#[test]
fn roil_eruption_deals_three_or_five_when_kicked() {
    for (kicked, life) in [(false, 17), (true, 15)] {
        let s = Scenario::new()
            .hand(P0, &[ROIL_ERUPTION])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let payment = if kicked {
            kicked_payment()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &ROIL_ERUPTION,
            vec![Target::Player(P1)],
            payment,
        ));
        assert_eq!(s.player(P1).life, life);
    }
}

// ----- Roiling Vortex --------------------------------------------------------------------

#[test]
fn roiling_vortex_hurts_each_player_at_their_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ROILING_VORTEX])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 20));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}

#[test]
fn roiling_vortex_punishes_free_spells_and_stops_lifegain() {
    // A spell that costs {0}: no mana was spent.
    let s = Scenario::new()
        .hand(P0, &[BLACK_LOTUS])
        .battlefield(P1, &[ROILING_VORTEX])
        .build();
    let s = cast(&s, P0, &BLACK_LOTUS, vec![], Payment::default());
    let s = settle(s, P0, vec![]);
    assert_eq!(s.player(P0).life, 15);
    // Paid spells are fine.
    let s = Scenario::new()
        .hand(P0, &[OPT])
        .battlefield(P1, &[ROILING_VORTEX])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    // The {R} ability, in response to an opponent's life gain.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ROILING_VORTEX])
        .hand(P1, &[HEALING_SALVE])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .build();
    let vortex = s.find_on_battlefield(P0, &ROILING_VORTEX).unwrap();
    let i = ability_index(&s, vortex, "can't gain life");
    let s = cast_mode(
        &s,
        P1,
        &HEALING_SALVE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&activate(&s, P0, vortex, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20);
}

// ----- Scavenged Blade -------------------------------------------------------------------

#[test]
fn scavenged_blade_attaches_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SCAVENGED_BLADE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCAVENGED_BLADE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(s, P0, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(4), Some(2)));
}

// ----- Scorch Rider ----------------------------------------------------------------------

#[test]
fn scorch_rider_gains_haste_only_when_kicked() {
    for kicked in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[SCORCH_RIDER])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let payment = if kicked {
            kicked_payment()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &SCORCH_RIDER, vec![], payment));
        let s = settle(s, P0, vec![]);
        let rider = s.find_on_battlefield(P0, &SCORCH_RIDER).unwrap();
        assert_eq!(s.has_keyword(rider, Keyword::Haste), kicked);
    }
}

// ----- Shatterskull Charger --------------------------------------------------------------

#[test]
fn shatterskull_charger_returns_unless_it_was_kicked() {
    for kicked in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[SHATTERSKULL_CHARGER])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let payment = if kicked {
            kicked_payment()
        } else {
            Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &SHATTERSKULL_CHARGER, vec![], payment));
        let charger = s.find_on_battlefield(P0, &SHATTERSKULL_CHARGER).unwrap();
        assert_eq!(s.power(charger), Some(if kicked { 5 } else { 4 }));
        assert!(s.has_keyword(charger, Keyword::Haste));
        assert!(s.has_keyword(charger, Keyword::Trample));
        let s = advance_until(&s, |s| s.turn.step == Step::End || !s.stack.is_empty());
        let s = settle(s, P0, vec![]);
        assert_eq!(s.find_in_hand(P0, &SHATTERSKULL_CHARGER).is_some(), !kicked);
    }
}

// ----- Sizzling Barrage ------------------------------------------------------------------

#[test]
fn sizzling_barrage_needs_a_creature_that_blocked_this_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[SIZZLING_BARRAGE])
        .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, bears);
    assert!(
        try_cast(
            &s,
            P0,
            &SIZZLING_BARRAGE,
            vec![Target::Object(cub)],
            Payment::tap(&mountains)
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIZZLING_BARRAGE,
        vec![Target::Object(giant)],
        Payment::tap(&mountains),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Sneaking Guide --------------------------------------------------------------------

#[test]
fn sneaking_guide_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[SNEAKING_GUIDE, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let guide = s.find_on_battlefield(P0, &SNEAKING_GUIDE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, guide, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            guide,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guide,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(guide).unwrap().tapped);
}

// ----- Teeterpeak Ambusher and Thundering Rebuke -----------------------------------------

#[test]
fn teeterpeak_ambusher_pumps_for_three_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[TEETERPEAK_AMBUSHER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let a = s.find_on_battlefield(P0, &TEETERPEAK_AMBUSHER).unwrap();
    let i = ability_index(&s, a, "+2/+0");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, a), (Some(3), Some(3)));
}

#[test]
fn thundering_rebuke_deals_four_to_a_creature_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERING_REBUKE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &THUNDERING_REBUKE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &THUNDERING_REBUKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Tuktuk Rubblefort -----------------------------------------------------------------

#[test]
fn tuktuk_rubblefort_gives_your_creatures_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[TUKTUK_RUBBLEFORT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let fort = s.find_on_battlefield(P0, &TUKTUK_RUBBLEFORT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(fort, Keyword::Defender));
    assert!(s.has_keyword(fort, Keyword::Reach));
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(cub, Keyword::Haste));
}

// ----- Valakut Exploration ---------------------------------------------------------------

#[test]
fn valakut_exploration_exiles_cards_and_burns_at_end_step() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[VALAKUT_EXPLORATION])
        .library(P0, &[GRIZZLY_BEARS, ISLAND, SWAMP])
        .build();
    let s = play(&s, &FOREST);
    assert_eq!(s.exile.len(), 1);
    let s = advance_until(&s, |s| !s.stack.is_empty() && s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 0);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 19);
}

// ----- Wayward Guide-Beast ---------------------------------------------------------------

#[test]
fn wayward_guide_beast_returns_a_land_on_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WAYWARD_GUIDE_BEAST, FOREST])
        .build();
    let beast = s.find_on_battlefield(P0, &WAYWARD_GUIDE_BEAST).unwrap();
    assert!(s.has_keyword(beast, Keyword::Trample));
    assert!(s.has_keyword(beast, Keyword::Haste));
    let s = attack(&s, P0, &[beast], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = settle(s, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Modal double-faced red cards ------------------------------------------------------------

fn play_back(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(s, GameAction::play_land(P0, id).back_face(true).build())
}

fn one_one() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-one-one"),
        "Test Mite",
        "{1}",
        &["Insect"],
        1,
        1,
    )
}

/// The tapped land faces (rule 712.9): played from hand, they enter tapped.
#[test]
fn red_mdfc_land_faces_enter_tapped() {
    for (card, face) in [
        (AKOUM_WARRIOR_AKOUM_TEETH, "Akoum Teeth"),
        (KAZUULS_FURY_KAZUULS_CLIFFS, "Kazuul's Cliffs"),
        (SONG_MAD_TREACHERY_SONG_MAD_RUINS, "Song-Mad Ruins"),
        (SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE, "Spikefield Cave"),
        (VALAKUT_AWAKENING_VALAKUT_STONEFORGE, "Valakut Stoneforge"),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play_back(&s, &card);
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!(face_name(&s, land), face);
        assert!(s.object(land).unwrap().tapped, "{face}");
    }
}

/// Shatterskull, the Hammer Pass: pay 3 life as it enters, or it enters tapped.
#[test]
fn shatterskull_the_hammer_pass_pays_life_or_enters_tapped() {
    let card = SHATTERSKULL_SMASHING_SHATTERSKULL_THE_HAMMER_PASS;
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&card))
        .build();
    let paid = option(&play_back(&s, &card), P0, 1);
    let land = paid.find_on_battlefield(P0, &card).unwrap();
    assert_eq!(face_name(&paid, land), "Shatterskull, the Hammer Pass");
    assert!(!paid.object(land).unwrap().tapped);
    assert_eq!(paid.player(P0).life, 17);
    let unpaid = option(&play_back(&s, &card), P0, 0);
    let land = unpaid.find_on_battlefield(P0, &card).unwrap();
    assert!(unpaid.object(land).unwrap().tapped);
    assert_eq!(unpaid.player(P0).life, 20);
}

/// Akoum Warrior: a 4/5 trampler for six.
#[test]
fn akoum_warrior_is_a_trampling_four_five() {
    let s = Scenario::new()
        .hand(P0, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AKOUM_WARRIOR_AKOUM_TEETH,
        vec![],
        Payment::from_pool(),
    ));
    let w = s
        .find_on_battlefield(P0, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    assert_eq!((s.power(w), s.toughness(w)), (Some(4), Some(5)));
    assert!(s.has_keyword(w, Keyword::Trample));
}

/// Kazuul's Fury: sacrifice a creature as a cost; damage equal to its power.
#[test]
fn kazuuls_fury_deals_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_WARLEADER])
        .hand(P0, &[KAZUULS_FURY_KAZUULS_CLIFFS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let k = s.find_on_battlefield(P0, &KARGAN_WARLEADER).unwrap();
    let card = s.find_in_hand(P0, &KAZUULS_FURY_KAZUULS_CLIFFS).unwrap();
    // No creature to sacrifice: refused.
    let none = Scenario::new()
        .hand(P0, &[KAZUULS_FURY_KAZUULS_CLIFFS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(
        try_cast(
            &none,
            P0,
            &KAZUULS_FURY_KAZUULS_CLIFFS,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(k)],
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &KARGAN_WARLEADER).is_some());
}

fn smash(x: u32, listing: Vec<ObjectId>) -> Result<GameState, InvalidAction> {
    let s = Scenario::new()
        .battlefield(
            P1,
            &[AKOUM_WARRIOR_AKOUM_TEETH, SEA_GATE_COLOSSUS, GRIZZLY_BEARS],
        )
        .hand(P0, &[SHATTERSKULL_SMASHING_SHATTERSKULL_THE_HAMMER_PASS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, x)
        .build();
    let card = s
        .find_in_hand(P0, &SHATTERSKULL_SMASHING_SHATTERSKULL_THE_HAMMER_PASS)
        .unwrap();
    apply(
        &s,
        GameAction::cast(P0, card)
            .targets(listing.into_iter().map(Target::Object).collect())
            .x(x)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .map(|s| resolve_top(&s))
}

/// Shatterskull Smashing: X damage divided among up to two targets; twice X from six.
#[test]
fn shatterskull_smashing_divides_x_and_doubles_from_six() {
    let probe = Scenario::new()
        .battlefield(
            P1,
            &[AKOUM_WARRIOR_AKOUM_TEETH, SEA_GATE_COLOSSUS, GRIZZLY_BEARS],
        )
        .build();
    let warrior = probe
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let colossus = probe.find_on_battlefield(P1, &SEA_GATE_COLOSSUS).unwrap();
    let bears = probe.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // X = 4: 2 to the Bears (dies) and 2 to the Warrior (survives).
    let s = smash(4, vec![bears, bears, warrior, warrior]).unwrap();
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_some()
    );
    // X = 4 can't be divided among three targets.
    assert!(smash(4, vec![bears, warrior, colossus, colossus]).is_err());
    // X = 5: five damage is no more than the listing allows.
    assert!(smash(5, vec![warrior; 6]).is_err());
    // X = 6: twelve damage, divided 5 and 7: both five-toughness creatures die.
    let mut twelve = vec![warrior; 5];
    twelve.extend(vec![colossus; 7]);
    let s = smash(6, twelve).unwrap();
    assert!(
        s.find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_none()
    );
    assert!(s.find_on_battlefield(P1, &SEA_GATE_COLOSSUS).is_none());
    // X = 6 divided as only six is refused: it is twelve.
    assert!(smash(6, vec![warrior; 6]).is_err());
}

/// Shatterskull Smashing: with X = 0 there is nothing to divide.
#[test]
fn shatterskull_smashing_with_x_zero_has_no_targets() {
    let s = smash(0, vec![]).unwrap();
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Song-Mad Treachery: gain control until end of turn, untap, haste.
#[test]
fn song_mad_treachery_steals_untaps_and_hastes() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SONG_MAD_TREACHERY_SONG_MAD_RUINS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SONG_MAD_TREACHERY_SONG_MAD_RUINS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Spikefield Hazard: 1 damage to any target; a permanent dying from it is exiled instead.
#[test]
fn spikefield_hazard_exiles_what_it_kills() {
    let s = Scenario::new()
        .permanent(P1, one_one())
        .permanent(
            P1,
            CardDefinition::creature(
                OracleId::new("test-two"),
                "Test Two",
                "{2}",
                &["Insect"],
                2,
                2,
            ),
        )
        .hand(P0, &[SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mite = s.find_on_battlefield_named(P1, "Test Mite").unwrap();
    let two = s.find_on_battlefield_named(P1, "Test Two").unwrap();
    let hit_two = resolve_top(&cast(
        &s,
        P0,
        &SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE,
        vec![Target::Object(two)],
        Payment::from_pool(),
    ));
    assert!(
        hit_two.find_on_battlefield_named(P1, "Test Two").is_some(),
        "survives 1 damage"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE,
        vec![Target::Object(mite)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P1, "Test Mite").is_none());
    assert!(
        s.find_in_graveyard_named(P1, "Test Mite").is_none(),
        "exiled instead"
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Test Mite")
    );
}

/// Valakut Awakening: any number of cards to the bottom, then draw that many plus one.
#[test]
fn valakut_awakening_cycles_cards_and_draws_one_extra() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                VALAKUT_AWAKENING_VALAKUT_STONEFORGE,
                FOREST,
                FOREST,
                MOUNTAIN,
            ],
        )
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let forests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VALAKUT_AWAKENING_VALAKUT_STONEFORGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, forests.clone());
    // Rule 401.4: the order on the bottom is the player's choice.
    let s = choose(&s, P0, forests);
    // Two cards went to the bottom, three were drawn.
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Valakut Awakening: putting none back still draws one.
#[test]
fn valakut_awakening_with_no_cards_draws_one() {
    let s = Scenario::new()
        .hand(P0, &[VALAKUT_AWAKENING_VALAKUT_STONEFORGE, FOREST])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VALAKUT_AWAKENING_VALAKUT_STONEFORGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2, "the Forest and one drawn");
}

// ----- Party cards -----------------------------------------------------------------------------

fn member(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", subtypes, 1, 1)
}

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Ardent Electromancer: adds {R} for each creature in your party.
#[test]
fn ardent_electromancer_adds_red_per_party_member() {
    let s = Scenario::new()
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .hand(P0, &[ARDENT_ELECTROMANCER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle_stack(&cast(
        &s,
        P0,
        &ARDENT_ELECTROMANCER,
        vec![],
        Payment::from_pool(),
    ));
    // The Electromancer (Wizard) and the Cleric.
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Grotag Bug-Catcher: trample; +1/+0 for each creature in your party when it attacks.
#[test]
fn grotag_bug_catcher_grows_by_the_party_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GROTAG_BUG_CATCHER])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .build();
    let g = s.find_on_battlefield(P0, &GROTAG_BUG_CATCHER).unwrap();
    assert!(s.has_keyword(g, Keyword::Trample));
    let s = settle_stack(&attack(&s, P0, &[g], P1));
    // The Bug-Catcher (Warrior) and the Cleric: +2/+0.
    assert_eq!(s.power(g), Some(3));
}

/// Shatterskull Minotaur: costs {1} less for each creature in your party; haste.
#[test]
fn shatterskull_minotaur_is_cheaper_with_a_party() {
    let build = |mana: u32, members: bool| {
        let mut b = Scenario::new()
            .hand(P0, &[SHATTERSKULL_MINOTAUR])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, mana);
        if members {
            b = b
                .permanent(P0, member("Test Cleric", &["Cleric"]))
                .permanent(P0, member("Test Rogue", &["Rogue"]));
        }
        b.build()
    };
    assert!(
        try_cast(
            &build(2, false),
            P0,
            &SHATTERSKULL_MINOTAUR,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(2, true);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTERSKULL_MINOTAUR,
        vec![],
        Payment::from_pool(),
    ));
    let m = s.find_on_battlefield(P0, &SHATTERSKULL_MINOTAUR).unwrap();
    assert!(s.has_keyword(m, Keyword::Haste));
}

/// Synchronized Spellcraft: 4 damage to the creature and X to its controller.
#[test]
fn synchronized_spellcraft_hits_the_creature_and_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .permanent(P0, member("Test Rogue", &["Rogue"]))
        .hand(P0, &[SYNCHRONIZED_SPELLCRAFT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let w = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYNCHRONIZED_SPELLCRAFT,
        vec![Target::Object(w)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18, "two party members");
    assert_eq!(s.object(w).unwrap().damage, 4);
}

/// Synchronized Spellcraft: the controller takes the damage even when the creature dies.
#[test]
fn synchronized_spellcraft_still_hits_a_dying_creatures_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .hand(P0, &[SYNCHRONIZED_SPELLCRAFT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let b = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYNCHRONIZED_SPELLCRAFT,
        vec![Target::Object(b)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 19);
}

/// Thundering Sparkmage: X damage to target creature or planeswalker, X the party size.
#[test]
fn thundering_sparkmage_deals_party_size_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .hand(P0, &[THUNDERING_SPARKMAGE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &THUNDERING_SPARKMAGE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // A player isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    // The Sparkmage (Wizard) and the Cleric: 2 damage kills the Bears.
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Kargan Intimidator: "{1}: Choose one that hasn't been chosen this turn
/// —" (rule 700.2): each mode once a turn; a Coward can't block Warriors.
#[test]
fn kargan_intimidator_modes_once_each_turn_and_cowards_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_INTIMIDATOR])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let me = s.find_on_battlefield(P0, &KARGAN_INTIMIDATOR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, me, "Choose one");
    let with_mode = |s: &GameState, mode: usize, targets: Vec<Target>| {
        apply(
            s,
            GameAction::activate(P0, me, i)
                .mode(mode)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_top(&with_mode(&s, 0, vec![]).unwrap());
    assert_eq!(s.power(me), Some(4));
    assert!(with_mode(&s, 0, vec![]).is_err(), "chosen this turn");
    let s = resolve_top(&with_mode(&s, 1, vec![Target::Object(giant)]).unwrap());
    assert!(s.characteristics(giant).unwrap().has_subtype("Coward"));
    assert!(!s.characteristics(giant).unwrap().has_subtype("Giant"));
    let s = resolve_top(&with_mode(&s, 2, vec![Target::Object(me)]).unwrap());
    assert!(s.has_keyword(me, Keyword::Trample));
    // The Coward can't block the Warrior.
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: me,
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Exact wording and rulings ---------------------------------------------------------

fn play_from(s: &GameState, player: PlayerId, card: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(player, card).build(),
        &ApplyFlags::NONE,
    )
}

/// Expedition Champion: "another Warrior" counts a Kindred Warrior permanent.
#[test]
fn expedition_champion_counts_a_noncreature_warrior_permanent() {
    let warrior_aura =
        CardDefinition::enchantment(OracleId::new("test-warrior-ench"), "Warrior Banner", "{0}")
            .also_type(CardType::Kindred)
            .with_subtypes(&["Warrior"]);
    let s = Scenario::new()
        .battlefield(P0, &[EXPEDITION_CHAMPION])
        .permanent(P0, warrior_aura.clone())
        .permanent(P1, warrior_aura)
        .build();
    let c = s.find_on_battlefield(P0, &EXPEDITION_CHAMPION).unwrap();
    assert_eq!(s.power(c), Some(4), "your own Warrior permanent counts");
    let s = Scenario::new()
        .battlefield(P0, &[EXPEDITION_CHAMPION])
        .permanent(
            P1,
            CardDefinition::enchantment(
                OracleId::new("test-warrior-ench"),
                "Warrior Banner",
                "{0}",
            )
            .also_type(CardType::Kindred)
            .with_subtypes(&["Warrior"]),
        )
        .build();
    let c = s.find_on_battlefield(P0, &EXPEDITION_CHAMPION).unwrap();
    assert_eq!(s.power(c), Some(2), "an opponent's does not");
}

/// Grotag Night-Runner: the exiled card can be played this turn, not later.
#[test]
fn grotag_night_runner_card_is_playable_this_turn_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GROTAG_NIGHT_RUNNER])
        .library(P0, &[FOREST, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .unknown_library(P1, 10)
        .build();
    let g = s.find_on_battlefield(P0, &GROTAG_NIGHT_RUNNER).unwrap();
    let s = attack(&s, P0, &[g], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = settle(s, P0, vec![]);
    let forest = exiled(&s, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let played = play_from(&s, P0, forest).unwrap();
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    // The window is over on the next turn of its controller.
    let later = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(play_from(&later, P0, forest).is_err());
}

/// Magmatic Channeler: choose one of the two exiled cards and play it; the
/// other stays exiled.
#[test]
fn magmatic_channeler_plays_only_the_chosen_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGMATIC_CHANNELER])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let c = s.find_on_battlefield(P0, &MAGMATIC_CHANNELER).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, c, "Exile the top two");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bears)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.pending.is_some(), "the choice of one is offered");
    let forest = exiled(&s, &FOREST);
    let island = exiled(&s, &ISLAND);
    let s = choose(&s, P0, vec![forest]);
    let played = play_from(&s, P0, forest).unwrap();
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    assert!(played.exile.contains(&island), "the other stays exiled");
    assert!(play_from(&s, P0, island).is_err(), "and can't be played");
}

/// Cleansing Wildfire: its controller's opponent... "Its controller may
/// search": the choice is offered, and can be declined.
#[test]
fn cleansing_wildfire_choice_is_offered_and_can_be_declined() {
    let s = Scenario::new()
        .hand(P0, &[CLEANSING_WILDFIRE])
        .battlefield(P1, &[FOREST])
        .library(P1, &[ISLAND, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEANSING_WILDFIRE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player, .. }) if player == P1),
        "the land's controller is asked"
    );
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Inordinate Rage: "Scry 1" really asks.
#[test]
fn inordinate_rage_asks_for_a_scry() {
    let s = Scenario::new()
        .hand(P0, &[INORDINATE_RAGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INORDINATE_RAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Pyroclastic Hellion: accepting the "may" without a land to return deals
/// no damage.
#[test]
fn pyroclastic_hellion_without_a_land_deals_no_damage() {
    let s = Scenario::new()
        .hand(P0, &[PYROCLASTIC_HELLION])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PYROCLASTIC_HELLION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(s, P0, vec![]);
    assert_eq!(s.player(P1).life, 20);
}

/// Valakut Exploration: the exiled card can be played, and then no longer
/// counts for the end step damage.
#[test]
fn valakut_exploration_exiled_card_can_be_cast() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[VALAKUT_EXPLORATION])
        .library(P0, &[GRIZZLY_BEARS, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, &FOREST);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = settle(
        cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap(),
        P0,
        vec![],
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = through_end_step(&s);
    assert_eq!(s.player(P1).life, 20, "nothing left exiled with it");
}

/// Rules 120.3 / 615.6: a creature whose damage is all prevented (Cho-Manno)
/// isn't dealt damage this way, so it dies as usual.
#[test]
fn spikefield_hazard_leaves_a_creature_it_dealt_no_damage_alone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE, MURDER])
        .battlefield(P1, &[CHO_MANNO_REVOLUTIONARY])
        .build();
    let cho = Target::Object(bf(&s, P1, &CHO_MANNO_REVOLUTIONARY));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SPIKEFIELD_HAZARD_SPIKEFIELD_CAVE,
        vec![cho],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![cho], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &CHO_MANNO_REVOLUTIONARY).is_some());
}
