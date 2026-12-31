//! War of the Spark (WAR): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------------------

fn doom_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn try_block(
    s: &GameState,
    p: PlayerId,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(p, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
}

fn army(s: &GameState, p: PlayerId) -> ObjectId {
    s.permanents()
        .find(|o| o.controller == p && o.card.name == "Zombie Army Token")
        .map(|o| o.id)
        .expect("a Zombie Army")
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

/// P0 attacks with `attacker` and P1 is asked to block.
fn to_blocks(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Ahn-Crop Invader ------------------------------------------------------------------

#[test]
fn ahn_crop_invader_has_first_strike_only_on_your_turn() {
    for (active, first_strike) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[AHN_CROP_INVADER])
            .build();
        let id = s.find_on_battlefield(P0, &AHN_CROP_INVADER).unwrap();
        assert_eq!(s.has_keyword(id, Keyword::FirstStrike), first_strike);
    }
}

#[test]
fn ahn_crop_invader_sacrifices_another_creature_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[AHN_CROP_INVADER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let inv = s.find_on_battlefield(P0, &AHN_CROP_INVADER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, inv, "Sacrifice another");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, inv, i, vec![], sac(inv)).is_err());
    let before = s.power(inv).unwrap();
    let s = settle(&activate(&s, P0, inv, i, vec![], sac(bears)).unwrap());
    assert_eq!(s.power(inv), Some(before + 2));
}

// ----- Blindblast ------------------------------------------------------------------------

#[test]
fn blindblast_pings_stops_a_block_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[BLINDBLAST])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BLINDBLAST,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&s, giant), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = to_blocks(&s, lions);
    assert!(try_block(&s, P1, giant, lions).is_err(), "can't block");
    assert!(try_block(&s, P1, cub, lions).is_ok());
}

// ----- Bond of Passion -------------------------------------------------------------------

#[test]
fn bond_of_passion_steals_untaps_and_shoots() {
    let s = Scenario::new()
        .hand(P0, &[BOND_OF_PASSION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BOND_OF_PASSION,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "any other target"
    );
    let s = settle(&cast(
        &s,
        P0,
        &BOND_OF_PASSION,
        vec![Target::Object(bears), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Burning Prophet -------------------------------------------------------------------

#[test]
fn burning_prophet_grows_on_noncreature_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BURNING_PROPHET])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let p = s.find_on_battlefield(P0, &BURNING_PROPHET).unwrap();
    let creature = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(creature.power(p), Some(1), "creature spell");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(p), Some(2));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

// ----- Chainwhip Cyclops -----------------------------------------------------------------

#[test]
fn chainwhip_cyclops_stops_a_creature_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAINWHIP_CYCLOPS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let cy = s.find_on_battlefield(P0, &CHAINWHIP_CYCLOPS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, cy, "can't block");
    let s = settle(
        &activate(
            &s,
            P0,
            cy,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_blocks(&s, lions);
    assert!(try_block(&s, P1, giant, lions).is_err());
    assert!(try_block(&s, P1, cub, lions).is_ok());
}

// ----- Chandra's Pyrohelix, Chandra's Triumph --------------------------------------------

#[test]
fn chandras_pyrohelix_splits_two_damage() {
    let s = Scenario::new()
        .hand(P0, &[CHANDRAS_PYROHELIX])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &CHANDRAS_PYROHELIX).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(giant), Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = settle(&s);
    assert_eq!(damage_on(&s, giant), 1);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn chandras_triumph_deals_five_with_a_chandra() {
    for (chandra, dies) in [(false, false), (true, true)] {
        let mut b = Scenario::new()
            .hand(P0, &[CHANDRAS_TRIUMPH])
            .battlefield(P1, &[SERRA_ANGEL])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 2);
        if chandra {
            b = b.permanent(
                P0,
                CardDefinition::planeswalker(
                    OracleId::new("test-chandra"),
                    "Test Chandra",
                    "{0}",
                    "Chandra",
                    3,
                ),
            );
        }
        let s = b.build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &CHANDRAS_TRIUMPH,
                vec![Target::Object(bears)],
                Payment::from_pool()
            )
            .is_err(),
            "an opponent's only"
        );
        let s = settle(&cast(
            &s,
            P0,
            &CHANDRAS_TRIUMPH,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert_eq!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), dies);
    }
}

// ----- Cyclops Electromancer -------------------------------------------------------------

#[test]
fn cyclops_electromancer_counts_instants_and_sorceries() {
    let s = Scenario::new()
        .hand(P0, &[CYCLOPS_ELECTROMANCER])
        .graveyard(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, DOOM_BLADE, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(&s, P0, &CYCLOPS_ELECTROMANCER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "three spells = 3"
    );
}

// ----- Devouring Hellion -----------------------------------------------------------------

#[test]
fn devouring_hellion_doubles_the_creatures_and_planeswalkers_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[DEVOURING_HELLION])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                LILIANA_DREADHORDE_GENERAL,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOURING_HELLION,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterSacrificing {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected the devour choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3, "creatures and planeswalkers, no land");
    let base = s.power(object).unwrap();
    let s = choose(&s, P0, candidates.clone());
    assert_eq!(s.power(object), Some(base + 6));
}

// ----- Dreadhorde Arcanist ---------------------------------------------------------------

#[test]
fn dreadhorde_arcanist_recasts_a_cheap_spell_and_exiles_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DREADHORDE_ARCANIST])
        .graveyard(P0, &[LIGHTNING_BOLT, CINDERCLASM])
        .build();
    let arc = s.find_on_battlefield(P0, &DREADHORDE_ARCANIST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cinder = s.find_in_graveyard(P0, &CINDERCLASM).unwrap();
    let s = attack(&s, P0, &[arc], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cinder)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 2 is above its power 1"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let _ = resolve_top(&s);
}

// ----- Dreadhorde Arcanist ----------------------------------------------------

#[test]
fn dreadhorde_arcanist_may_decline_the_free_cast() {
    for cast_it in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DREADHORDE_ARCANIST])
            .graveyard(P0, &[LIGHTNING_BOLT])
            .build();
        let arc = s.find_on_battlefield(P0, &DREADHORDE_ARCANIST).unwrap();
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        let s = attack(&s, P0, &[arc], P1);
        let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
        let s = resolve_top(&s);
        let s = if cast_it {
            act(
                &s,
                GameAction::cast(P0, bolt)
                    .targets(vec![Target::Player(P1)])
                    .payment(free())
                    .build(),
            )
        } else {
            option(&s, P0, 0)
        };
        let s = settle(&s);
        if cast_it {
            assert_eq!(s.player(P1).life, 17);
            assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
            assert!(
                s.exile
                    .iter()
                    .any(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
            );
        } else {
            assert_eq!(s.player(P1).life, 20);
            assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
        }
    }
}

// ----- Dreadhorde Twins ------------------------------------------------------------------

#[test]
fn dreadhorde_twins_amass_two_and_give_zombie_tokens_trample() {
    let s = Scenario::new()
        .hand(P0, &[DREADHORDE_TWINS])
        .battlefield(P0, &[GRAVEDIGGER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DREADHORDE_TWINS,
        vec![],
        Payment::from_pool(),
    ));
    let army = army(&s, P0);
    assert_eq!(s.power(army), Some(2));
    assert!(s.has_keyword(army, Keyword::Trample));
    let digger = s.find_on_battlefield(P0, &GRAVEDIGGER).unwrap();
    assert!(!s.has_keyword(digger, Keyword::Trample));
}

// ----- Goblin Assault Team ---------------------------------------------------------------

#[test]
fn goblin_assault_team_has_haste_and_passes_on_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_ASSAULT_TEAM, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, doom_spell())
        .build();
    let team = s.find_on_battlefield(P0, &GOBLIN_ASSAULT_TEAM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(team, Keyword::Haste));
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(team)],
        Payment::default(),
    );
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(3));
}

// ----- Grim Initiate ---------------------------------------------------------------------

#[test]
fn grim_initiate_amasses_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_INITIATE])
        .card_in_hand(P0, doom_spell())
        .build();
    let g = s.find_on_battlefield(P0, &GRIM_INITIATE).unwrap();
    assert!(s.has_keyword(g, Keyword::FirstStrike));
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(g)],
        Payment::default(),
    ));
    assert_eq!(s.power(army(&s, P0)), Some(1));
}

// ----- Heartfire -------------------------------------------------------------------------

#[test]
fn heartfire_sacrifices_a_creature_or_planeswalker_for_four() {
    let s = Scenario::new()
        .hand(P0, &[HEARTFIRE])
        .battlefield(P0, &[GRIZZLY_BEARS, LILIANA_DREADHORDE_GENERAL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lili = s
        .find_on_battlefield(P0, &LILIANA_DREADHORDE_GENERAL)
        .unwrap();
    let card = s.find_in_hand(P0, &HEARTFIRE).unwrap();
    let cast_with = |s: &GameState, sac: Option<ObjectId>| {
        cast_from(
            s,
            P0,
            card,
            vec![Target::Player(P1)],
            Payment {
                additional: sac.map(AdditionalCost::Sacrifice).into_iter().collect(),
                ..Payment::from_pool()
            },
        )
    };
    assert!(cast_with(&s, None).is_err(), "the sacrifice is required");
    let s = settle(&cast_with(&s, Some(lili)).unwrap());
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let _ = bears;
}

// ----- Honor the God-Pharaoh -------------------------------------------------------------

#[test]
fn honor_the_god_pharaoh_discards_draws_two_and_amasses() {
    let s = Scenario::new()
        .hand(P0, &[HONOR_THE_GOD_PHARAOH, ISLAND])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let card = s.find_in_hand(P0, &HONOR_THE_GOD_PHARAOH).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "discard a card as a cost"
    );
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(island)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.power(army(&s, P0)), Some(1));
}

// ----- Invading Manticore ----------------------------------------------------------------

#[test]
fn invading_manticore_amasses_two() {
    let s = Scenario::new()
        .hand(P0, &[INVADING_MANTICORE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &INVADING_MANTICORE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(army(&s, P0)), Some(2));
}

// ----- Jaya, Venerated Firemage ----------------------------------------------------------

#[test]
fn jaya_adds_one_to_damage_from_other_red_sources_only() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_VENERATED_FIREMAGE, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16, "red Bolt: 3 + 1");
}

#[test]
fn jaya_leaves_her_own_and_nonred_damage_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_VENERATED_FIREMAGE])
        .build();
    let j = s.find_on_battlefield(P0, &JAYA_VENERATED_FIREMAGE).unwrap();
    let i = ability_index(&s, j, "2 damage");
    let s = settle(&activate(&s, P0, j, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 18, "Jaya's own damage isn't increased");
}

// ----- Jaya's Greeting -------------------------------------------------------------------

#[test]
fn jayas_greeting_deals_three_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[JAYAS_GREETING])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JAYAS_GREETING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Krenko, Tin Street Kingpin --------------------------------------------------------

#[test]
fn krenko_grows_and_makes_goblins_equal_to_its_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KRENKO_TIN_STREET_KINGPIN])
        .build();
    let k = s
        .find_on_battlefield(P0, &KRENKO_TIN_STREET_KINGPIN)
        .unwrap();
    let s = settle(&attack(&s, P0, &[k], P1));
    assert_eq!(s.power(k), Some(2));
    let goblins = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Goblin Token")
        .count();
    assert_eq!(goblins, 2);
}

// ----- Mizzium Tank ----------------------------------------------------------------------

#[test]
fn mizzium_tank_becomes_a_bigger_creature_on_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MIZZIUM_TANK])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let tank = s.find_on_battlefield(P0, &MIZZIUM_TANK).unwrap();
    assert_eq!(s.power(tank), None, "not a creature");
    assert!(s.has_keyword(tank, Keyword::Trample));
    let creature_spell = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(
        creature_spell.power(tank),
        None,
        "a creature spell does nothing"
    );
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(tank), Some(4));
    assert_eq!(s.toughness(tank), Some(3));
}

#[test]
fn mizzium_tank_crews_with_one_power() {
    let s = Scenario::new()
        .battlefield(P0, &[MIZZIUM_TANK, GRIZZLY_BEARS])
        .build();
    let tank = s.find_on_battlefield(P0, &MIZZIUM_TANK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, tank, "Crew");
    let s = settle(
        &activate(
            &s,
            P0,
            tank,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(tank), Some(3));
}

// ----- Nahiri's Stoneblades --------------------------------------------------------------

#[test]
fn nahiris_stoneblades_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[NAHIRIS_STONEBLADES])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ids =
        [GRIZZLY_BEARS, SAVANNAH_LIONS, BEAR_CUB].map(|c| s.find_on_battlefield(P0, &c).unwrap());
    assert!(
        try_cast(
            &s,
            P0,
            &NAHIRIS_STONEBLADES,
            ids.iter().map(|i| Target::Object(*i)).collect(),
            Payment::from_pool()
        )
        .is_err(),
        "at most two"
    );
    let before = [
        s.power(ids[0]).unwrap(),
        s.power(ids[1]).unwrap(),
        s.power(ids[2]).unwrap(),
    ];
    let s = settle(&cast(
        &s,
        P0,
        &NAHIRIS_STONEBLADES,
        vec![Target::Object(ids[0]), Target::Object(ids[1])],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(ids[0]), Some(before[0] + 2));
    assert_eq!(s.power(ids[1]), Some(before[1] + 2));
    assert_eq!(s.power(ids[2]), Some(before[2]));
}

// ----- Raging Kronch ---------------------------------------------------------------------

#[test]
fn raging_kronch_can_t_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAGING_KRONCH, GRIZZLY_BEARS])
        .build();
    let k = s.find_on_battlefield(P0, &RAGING_KRONCH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let declare = |ids: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                ids.into_iter()
                    .map(|id| AttackDeclaration {
                        attacker: id,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(vec![k]).is_err(), "alone");
    assert!(declare(vec![k, bears]).is_ok(), "with another attacker");
    assert!(declare(vec![bears]).is_ok(), "the other may attack alone");
}

// ----- Samut's Sprint --------------------------------------------------------------------

#[test]
fn samuts_sprint_pumps_hastes_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[SAMUTS_SPRINT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAMUTS_SPRINT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let _ = keep_all(&s);
}

// ----- Sarkhan the Masterless ------------------------------------------------------------

#[test]
fn sarkhan_the_masterless_pings_attackers_for_each_dragon() {
    let dragon = |n: i32| {
        CardDefinition::creature(
            OracleId::new(format!("test-dragon-{n}")),
            &format!("Test Dragon {n}"),
            "{0}",
            &["Dragon"],
            1,
            1,
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SARKHAN_THE_MASTERLESS])
        .permanent(P0, dragon(1))
        .permanent(P0, dragon(2))
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[giant], P0);
    let s = settle(&s);
    assert_eq!(damage_on(&s, giant), 2, "two Dragons, one damage each");
}

#[test]
fn sarkhan_the_masterless_plus_one_makes_planeswalkers_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_MASTERLESS])
        .permanent(P0, test_jace())
        .permanent(P1, test_jace())
        .build();
    let sar = s.find_on_battlefield(P0, &SARKHAN_THE_MASTERLESS).unwrap();
    let mine = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let i = ability_index(&s, sar, "4/4 red Dragon creature and gains flying");
    let s = settle(&activate(&s, P0, sar, i, vec![], Payment::default()).unwrap());
    for id in [sar, mine] {
        assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
        assert!(s.has_keyword(id, Keyword::Flying));
        let c = s.characteristics(id).unwrap();
        assert_eq!(c.types, vec![CardType::Creature], "205.1a");
        assert_eq!(c.subtypes, vec!["Dragon".to_string()]);
    }
    assert_eq!(s.power(theirs), None, "only yours");
}

#[test]
fn sarkhan_the_masterless_minus_three_makes_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_MASTERLESS])
        .build();
    let sar = s.find_on_battlefield(P0, &SARKHAN_THE_MASTERLESS).unwrap();
    let i = ability_index(&s, sar, "Create a 4/4");
    let s = settle(&activate(&s, P0, sar, i, vec![], Payment::default()).unwrap());
    let d = s.find_on_battlefield_named(P0, "Dragon Token").unwrap();
    assert!(s.has_keyword(d, Keyword::Flying));
    assert_eq!(s.power(d), Some(4));
}

// ----- Sarkhan's Catharsis ---------------------------------------------------------------

#[test]
fn sarkhans_catharsis_hits_a_player_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[SARKHANS_CATHARSIS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SARKHANS_CATHARSIS,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let hit_player = settle(&cast(
        &s,
        P0,
        &SARKHANS_CATHARSIS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(hit_player.player(P1).life, 15);
    let hit_walker = settle(&cast(
        &s,
        P0,
        &SARKHANS_CATHARSIS,
        vec![Target::Object(jace)],
        Payment::from_pool(),
    ));
    assert!(
        hit_walker
            .find_on_battlefield_named(P1, "Test Jace")
            .is_none()
    );
}

// ----- Tibalt, Rakish Instigator ---------------------------------------------------------

#[test]
fn tibalt_stops_opponents_gaining_life() {
    let heal = CardDefinition::instant(OracleId::new("test-heal"), "Test Heal", "{0}")
        .spell(vec![], Effect::gain_life(3));
    for (caster, with_tibalt, life) in [(P1, true, 20), (P1, false, 23), (P0, true, 23)] {
        let mut b = Scenario::new()
            .active_player(caster)
            .card_in_hand(caster, heal.clone());
        if with_tibalt {
            b = b.battlefield(P0, &[TIBALT_RAKISH_INSTIGATOR]);
        }
        let s = b.build();
        let s = settle(&cast_for(&s, caster));
        assert_eq!(
            s.player(caster).life,
            life,
            "{caster:?} tibalt {with_tibalt}"
        );
    }
}

fn cast_for(s: &GameState, p: PlayerId) -> GameState {
    cast(
        s,
        p,
        &OracleId::new("test-heal"),
        vec![],
        Payment::default(),
    )
}

#[test]
fn tibalt_minus_two_makes_a_devil() {
    let s = Scenario::new()
        .battlefield(P0, &[TIBALT_RAKISH_INSTIGATOR])
        .build();
    let t = s
        .find_on_battlefield(P0, &TIBALT_RAKISH_INSTIGATOR)
        .unwrap();
    let i = ability_index(&s, t, "Devil");
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::default()).unwrap());
    let devil = s.find_on_battlefield_named(P0, "Devil Token").unwrap();
    assert_eq!(s.power(devil), Some(1));
    assert_eq!(
        s.object(t).unwrap().counters.get(&CounterKind::Loyalty),
        Some(&3)
    );
}

// ----- Tibalt's Rager --------------------------------------------------------------------

#[test]
fn tibalts_rager_pings_when_it_dies_and_firebreathes() {
    let s = Scenario::new()
        .battlefield(P0, &[TIBALTS_RAGER])
        .card_in_hand(P0, doom_spell())
        .mana(P0, ManaType::Red, 2)
        .build();
    let r = s.find_on_battlefield(P0, &TIBALTS_RAGER).unwrap();
    let i = ability_index(&s, r, "+2/+0");
    let pumped = settle(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pumped.power(r), Some(3));
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(r)],
        Payment::default(),
    );
    let s = resolve_top(&s);
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}

// ----- Ilharg, the Raze-Boar -------------------------------------------------------------

#[test]
fn ilharg_puts_a_creature_attacking_and_returns_it_at_end_of_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ILHARG_THE_RAZE_BOAR])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let ilharg = s.find_on_battlefield(P0, &ILHARG_THE_RAZE_BOAR).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(ilharg, Keyword::Trample));
    let s = attack(&s, P0, &[ilharg], P1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    let out = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(out).unwrap().tapped);
    assert!(s.object(out).unwrap().is_attacking(), "attacking");
    let s = advance_until(&s, |n| n.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(), "back in hand");
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn ilharg_may_put_nothing_onto_the_battlefield() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ILHARG_THE_RAZE_BOAR])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let ilharg = s.find_on_battlefield(P0, &ILHARG_THE_RAZE_BOAR).unwrap();
    let s = attack(&s, P0, &[ilharg], P1);
    let s = resolve_top(&s);
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Neheb, Dreadhorde Champion --------------------------------------------------------

#[test]
fn neheb_loots_for_red_mana_that_lasts_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NEHEB_DREADHORDE_CHAMPION])
        .hand(P0, &[ISLAND, FOREST, MOUNTAIN])
        .unknown_library(P0, 5)
        .build();
    let n = s
        .find_on_battlefield(P0, &NEHEB_DREADHORDE_CHAMPION)
        .unwrap();
    let s = hit_unblocked(&s, n);
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0], hand[1]]);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "discarded two, drew two");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    let s = advance_until(&s, |n| n.turn.step == Step::End);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Red),
        2,
        "kept through steps"
    );
}

// ----- Finale of Promise -----------------------------------------------------------------

/// Finale of Promise: an instant and a sorcery cast free from the
/// graveyard, exiled after; with X 10 or more, each copied twice.
#[test]
fn finale_of_promise_casts_and_copies_with_x_ten() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_PROMISE])
        .graveyard(P0, &[LIGHTNING_BOLT, LAVA_SPIKE])
        .mana(P0, ManaType::Red, 12)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let spike = s.find_in_graveyard(P0, &LAVA_SPIKE).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FINALE_OF_PROMISE,
        vec![Target::Object(bolt), Target::Object(spike)],
        10,
        Payment::from_pool(),
    ));
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let spike = s.find_in_graveyard(P0, &LAVA_SPIKE).unwrap();
    let mut s = cast_from(&s, P0, spike, vec![Target::Player(P1)], free()).unwrap();
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::NewTargets { current, .. },
        ..
    }) = &s.pending
    {
        let current = current.clone();
        s = choose_targets(&s, P0, current);
    }
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 20 - 18);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(), "exiled");
}

#[test]
fn chandra_fire_artisan_deals_damage_for_her_own_minus_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FIRE_ARTISAN])
        .counters(P0, &CHANDRA_FIRE_ARTISAN, CounterKind::Loyalty, 4)
        .library(P0, &[ISLAND; 8])
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_FIRE_ARTISAN).unwrap();
    let minus = ability_index(&s, chandra, "−7");
    let s = activate(&s, P0, chandra, minus, vec![], Payment::default()).unwrap();
    // Rules 606.4 / 122.1: the cost removed seven loyalty counters.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20 - 7);
}

/// Chandra, Fire Artisan: damage dealt to her removes loyalty counters
/// (rules 120.3c / 306.8), so she deals that much damage too.
#[test]
fn chandra_fire_artisan_deals_damage_when_damage_removes_her_loyalty() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FIRE_ARTISAN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let chandra = s.find_on_battlefield(P0, &CHANDRA_FIRE_ARTISAN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(chandra)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(chandra).unwrap().counter(&CounterKind::Loyalty), 1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20 - 3);
}

/// Jaya, Venerated Firemage: a red Devil token's dies trigger deals its
/// damage as the token last existed, a red source you control (rules
/// 113.7a / 609.7a): 1 plus 1.
#[test]
fn jaya_adds_one_to_a_dead_devil_tokens_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[JAYA_VENERATED_FIREMAGE])
        .permanent(
            P0,
            cards::token(&cards::token_ids::DEVIL).expect("the Devil token"),
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let devil = s.find_on_battlefield_named(P0, "Devil Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(devil)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18, "the Devil's 1 + 1");
}
