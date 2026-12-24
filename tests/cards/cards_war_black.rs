//! War of the Spark (WAR): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Lazotep Reaver --------------------------------------------------------------------

/// Lazotep Reaver: entering, amass Zombies 1 makes a 1/1 Zombie Army; a
/// second one grows that Army.
#[test]
fn lazotep_reaver_amasses_zombies() {
    let s = Scenario::new()
        .hand(P0, &[LAZOTEP_REAVER, LAZOTEP_REAVER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = advance_until(
        &cast(&s, P0, &LAZOTEP_REAVER, vec![], Payment::from_pool()),
        |s| s.stack.is_empty(),
    );
    let army = s
        .find_on_battlefield_named(P0, "Zombie Army Token")
        .unwrap();
    assert_eq!(s.power(army), Some(1));
    let s = advance_until(
        &cast(&s, P0, &LAZOTEP_REAVER, vec![], Payment::from_pool()),
        |s| s.stack.is_empty(),
    );
    assert_eq!(s.power(army), Some(2), "the same Army grows");
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Zombie Army Token")
            .count(),
        1
    );
}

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

fn army(s: &GameState, p: PlayerId) -> ObjectId {
    s.permanents()
        .find(|o| o.controller == p && o.card.name == "Zombie Army Token")
        .map(|o| o.id)
        .expect("a Zombie Army")
}

// ----- Banehound, Charity Extractor, Lazotep Behemoth ------------------------------------

#[test]
fn banehound_has_lifelink_and_haste() {
    let s = Scenario::new().battlefield(P0, &[BANEHOUND]).build();
    let id = s.find_on_battlefield(P0, &BANEHOUND).unwrap();
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert!(s.has_keyword(id, Keyword::Haste));
}

#[test]
fn charity_extractor_has_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[CHARITY_EXTRACTOR])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CHARITY_EXTRACTOR,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &CHARITY_EXTRACTOR).unwrap();
    assert!(s.has_keyword(id, Keyword::Lifelink));
}

#[test]
fn lazotep_behemoth_is_a_plain_zombie_hippo() {
    let s = Scenario::new()
        .hand(P0, &[LAZOTEP_BEHEMOTH])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LAZOTEP_BEHEMOTH,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &LAZOTEP_BEHEMOTH).unwrap();
    assert!(s.characteristics(id).unwrap().has_subtype("Zombie"));
    assert!(s.stack.is_empty());
}

// ----- Duskmantle Operative --------------------------------------------------------------

#[test]
fn duskmantle_operative_can_t_be_blocked_by_power_four_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[DUSKMANTLE_OPERATIVE])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let op = s.find_on_battlefield(P0, &DUSKMANTLE_OPERATIVE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(!s.cant_be_blocked_by(op, giant), "power 3 can block");
    assert!(s.cant_be_blocked_by(op, angel), "power 4 can't");
}

// ----- Herald of the Dreadhorde ----------------------------------------------------------

#[test]
fn herald_of_the_dreadhorde_amasses_two_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_THE_DREADHORDE])
        .card_in_hand(P0, doom_spell())
        .build();
    let herald = s
        .find_on_battlefield(P0, &HERALD_OF_THE_DREADHORDE)
        .unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(herald)],
        Payment::default(),
    ));
    let army = army(&s, P0);
    assert_eq!(s.power(army), Some(2));
}

// ----- Bleeding Edge ---------------------------------------------------------------------

#[test]
fn bleeding_edge_shrinks_and_amasses_with_or_without_a_target() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BLEEDING_EDGE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hit = settle(&cast(
        &s,
        P0,
        &BLEEDING_EDGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(hit.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(hit.power(army(&hit, P0)), Some(2));
    let none = settle(&cast(
        &build(),
        P0,
        &BLEEDING_EDGE,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(none.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(none.power(army(&none, P0)), Some(2));
}

// ----- Aid the Fallen --------------------------------------------------------------------

#[test]
fn aid_the_fallen_returns_a_creature_a_planeswalker_or_both() {
    let build = || {
        Scenario::new()
            .hand(P0, &[AID_THE_FALLEN])
            .graveyard(P0, &[GRIZZLY_BEARS, LILIANA_DREADHORDE_GENERAL])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lili = s
        .find_in_graveyard(P0, &LILIANA_DREADHORDE_GENERAL)
        .unwrap();
    let cast_modes = |s: &GameState, modes: Vec<usize>, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &AID_THE_FALLEN).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .modes(modes)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let both = settle(
        &cast_modes(
            &s,
            vec![0, 1],
            vec![Target::Object(bears), Target::Object(lili)],
        )
        .unwrap(),
    );
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(both.find_in_hand(P0, &LILIANA_DREADHORDE_GENERAL).is_some());
    let one = settle(&cast_modes(&s, vec![1], vec![Target::Object(lili)]).unwrap());
    assert!(one.find_in_hand(P0, &LILIANA_DREADHORDE_GENERAL).is_some());
    assert!(one.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        cast_modes(&s, vec![1], vec![Target::Object(bears)]).is_err(),
        "a creature card is no planeswalker card"
    );
    assert!(cast_modes(&s, vec![], vec![]).is_err(), "at least one mode");
}

// ----- Davriel's Shadowfugue -------------------------------------------------------------

#[test]
fn davriels_shadowfugue_discards_two_and_drains_two() {
    let s = Scenario::new()
        .hand(P0, &[DAVRIELS_SHADOWFUGUE])
        .hand(P1, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAVRIELS_SHADOWFUGUE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player, .. }) if player == P1
    ));
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, vec![hand[0], hand[1]]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Tithebearer Giant -----------------------------------------------------------------

#[test]
fn tithebearer_giant_draws_and_loses_a_life() {
    let s = Scenario::new()
        .hand(P0, &[TITHEBEARER_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TITHEBEARER_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

// ----- Shriekdiver -----------------------------------------------------------------------

#[test]
fn shriekdiver_flies_and_can_gain_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[SHRIEKDIVER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let id = s.find_on_battlefield(P0, &SHRIEKDIVER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(!s.has_keyword(id, Keyword::Haste));
    let i = ability_index(&s, id, "gains haste");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Haste));
}

// ----- Dreadmalkin -----------------------------------------------------------------------

#[test]
fn dreadmalkin_sacrifices_another_creature_for_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[DREADMALKIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mal = s.find_on_battlefield(P0, &DREADMALKIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(mal, Keyword::Menace));
    let i = ability_index(&s, mal, "Sacrifice another");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, mal, i, vec![], sac(mal)).is_err(),
        "another creature"
    );
    let s = settle(&activate(&s, P0, mal, i, vec![], sac(bears)).unwrap());
    assert_eq!(s.power(mal), Some(3));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Spark Reaper ----------------------------------------------------------------------

#[test]
fn spark_reaper_trades_a_creature_for_life_and_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SPARK_REAPER, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let reaper = s.find_on_battlefield(P0, &SPARK_REAPER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, reaper, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, reaper, i, vec![], pay).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Vizier of the Scorpion ------------------------------------------------------------

#[test]
fn vizier_of_the_scorpion_amasses_and_gives_zombie_tokens_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[VIZIER_OF_THE_SCORPION])
        .battlefield(P0, &[GRAVEDIGGER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &VIZIER_OF_THE_SCORPION,
        vec![],
        Payment::from_pool(),
    ));
    let army = army(&s, P0);
    assert_eq!(s.power(army), Some(1));
    assert!(s.has_keyword(army, Keyword::Deathtouch));
    let digger = s.find_on_battlefield(P0, &GRAVEDIGGER).unwrap();
    assert!(
        !s.has_keyword(digger, Keyword::Deathtouch),
        "nontoken Zombie"
    );
}

// ----- Toll of the Invasion --------------------------------------------------------------

#[test]
fn toll_of_the_invasion_takes_a_nonland_card_and_amasses() {
    let s = Scenario::new()
        .hand(P0, &[TOLL_OF_THE_INVASION])
        .hand(P1, &[ISLAND, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOLL_OF_THE_INVASION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "no lands"
    );
    let s = settle(&choose(&s, P0, vec![bears]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.power(army(&s, P0)), Some(1));
}

// ----- Liliana's Triumph -----------------------------------------------------------------

#[test]
fn lilianas_triumph_discards_only_with_a_liliana() {
    for (liliana, hand) in [(true, 0), (false, 1)] {
        let mut b = Scenario::new()
            .hand(P0, &[LILIANAS_TRIUMPH])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P1, &[ISLAND])
            .mana(P0, ManaType::Black, 2);
        if liliana {
            b = b.battlefield(P0, &[LILIANA_DREADHORDE_GENERAL]);
        }
        let s = b.build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LILIANAS_TRIUMPH,
            vec![],
            Payment::from_pool(),
        ));
        let s = settle(&choose(&s, P1, vec![bears]));
        assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
        assert_eq!(s.player(P1).hand.len(), hand, "liliana: {liliana}");
    }
}

// ----- Ob Nixilis's Cruelty --------------------------------------------------------------

#[test]
fn ob_nixiliss_cruelty_exiles_instead_of_dying() {
    let s = Scenario::new()
        .hand(P0, &[OB_NIXILISS_CRUELTY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OB_NIXILISS_CRUELTY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
}

// ----- Spark Harvest ---------------------------------------------------------------------

#[test]
fn spark_harvest_sacrifices_a_creature_or_pays_and_destroys() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SPARK_HARVEST])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[LILIANA_DREADHORDE_GENERAL, HILL_GIANT])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lili = s
        .find_on_battlefield(P1, &LILIANA_DREADHORDE_GENERAL)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Paying: the planeswalker dies, the Bears stay.
    let paid = settle(&cast(
        &s,
        P0,
        &SPARK_HARVEST,
        vec![Target::Object(lili)],
        Payment::from_pool(),
    ));
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        paid.find_on_battlefield(P1, &LILIANA_DREADHORDE_GENERAL)
            .is_none()
    );
    // Sacrificing: the Bears go.
    let sac = settle(&cast(
        &s,
        P0,
        &SPARK_HARVEST,
        vec![Target::Object(giant)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    ));
    assert!(sac.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(sac.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Vraska's Finisher -----------------------------------------------------------------

#[test]
fn vraskas_finisher_destroys_only_a_damaged_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[VRASKAS_FINISHER, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &VRASKAS_FINISHER,
        vec![],
        Payment::from_pool(),
    ));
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
        "undamaged"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Bond of Revival -------------------------------------------------------------------

#[test]
fn bond_of_revival_returns_a_creature_with_haste() {
    let s = Scenario::new()
        .hand(P0, &[BOND_OF_REVIVAL])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BOND_OF_REVIVAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(back, Keyword::Haste));
}

// ----- Command the Dreadhorde ------------------------------------------------------------

#[test]
fn command_the_dreadhorde_takes_cards_from_any_graveyard_and_costs_life() {
    let s = Scenario::new()
        .hand(P0, &[COMMAND_THE_DREADHORDE])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COMMAND_THE_DREADHORDE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "an instant is neither a creature nor a planeswalker"
    );
    let s = settle(&cast(
        &s,
        P0,
        &COMMAND_THE_DREADHORDE,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20 - 2 - 5);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
        "under your control"
    );
}

// ----- Davriel, Rogue Shadowmage ---------------------------------------------------------

#[test]
fn davriel_pings_a_nearly_empty_handed_opponent_at_their_upkeep() {
    for (cards, life) in [(1, 18), (2, 20)] {
        let mut b = Scenario::new()
            .battlefield(P0, &[DAVRIEL_ROGUE_SHADOWMAGE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .step(Step::End);
        b = b.unknown_hand(P1, cards);
        let s = b.build();
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
        let s = settle(&s);
        assert_eq!(s.player(P1).life, life, "{cards} cards in hand");
    }
}

#[test]
fn davriel_minus_one_makes_a_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[DAVRIEL_ROGUE_SHADOWMAGE])
        .hand(P1, &[ISLAND, FOREST])
        .build();
    let d = s
        .find_on_battlefield(P0, &DAVRIEL_ROGUE_SHADOWMAGE)
        .unwrap();
    let i = ability_index(&s, d, "discards a card");
    let s = activate(&s, P0, d, i, vec![Target::Player(P1)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let card = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![card]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(
        s.object(d).unwrap().counters.get(&CounterKind::Loyalty),
        Some(&2)
    );
}

// ----- Deliver Unto Evil -----------------------------------------------------------------

fn test_bolas() -> CardDefinition {
    CardDefinition::planeswalker(OracleId::new("test-bolas"), "Test Bolas", "{0}", "Bolas", 3)
}

#[test]
fn deliver_unto_evil_lets_the_opponent_keep_two_in_the_graveyard() {
    let build = |bolas: bool| {
        let mut b = Scenario::new()
            .hand(P0, &[DELIVER_UNTO_EVIL])
            .graveyard(
                P0,
                &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, LIGHTNING_BOLT],
            )
            .mana(P0, ManaType::Black, 3);
        if bolas {
            b = b.permanent(P0, test_bolas());
        }
        b.build()
    };
    let s = build(false);
    let ids: Vec<ObjectId> = [GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, LIGHTNING_BOLT]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let targets: Vec<Target> = ids.iter().map(|id| Target::Object(*id)).collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DELIVER_UNTO_EVIL,
        targets.clone(),
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player, .. }) if player == P1
    ));
    let s = settle(&choose(&s, P1, vec![ids[2], ids[3]]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Deliver Unto Evil")
    );
    // With a Bolas planeswalker, all four come back.
    let s = build(true);
    let targets: Vec<Target> = [GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, LIGHTNING_BOLT]
        .iter()
        .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    let s = settle(&cast(
        &s,
        P0,
        &DELIVER_UNTO_EVIL,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 4);
}

// ----- Dreadhorde Invasion ---------------------------------------------------------------

#[test]
fn dreadhorde_invasion_drains_and_amasses_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[DREADHORDE_INVASION])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .turn(2)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.power(army(&s, P0)), Some(1));
}

#[test]
fn dreadhorde_invasion_gives_a_big_attacking_zombie_token_lifelink() {
    for (power, lifelink) in [(6, true), (5, false)] {
        let zombie = CardDefinition::creature_token(
            "Big Zombie",
            &[Color::Black],
            &["Zombie"],
            power,
            power,
        );
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DREADHORDE_INVASION])
            .permanent(P0, zombie)
            .build();
        let z = s.find_on_battlefield_named(P0, "Big Zombie").unwrap();
        let s = settle(&attack(&s, P0, &[z], P1));
        assert_eq!(
            s.has_keyword(z, Keyword::Lifelink),
            lifelink,
            "power {power}"
        );
    }
}

// ----- The Elderspell --------------------------------------------------------------------

#[test]
fn the_elderspell_destroys_planeswalkers_and_boosts_one_of_yours() {
    let s = Scenario::new()
        .hand(P0, &[THE_ELDERSPELL])
        .permanent(P0, test_jace())
        .permanent(P1, test_jace())
        .permanent(P1, test_bolas())
        .mana(P0, ManaType::Black, 2)
        .build();
    let mine = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let bolas = s.find_on_battlefield_named(P1, "Test Bolas").unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &THE_ELDERSPELL,
        vec![Target::Object(theirs), Target::Object(bolas)],
        Payment::from_pool(),
    ));
    assert!(s.object(theirs).is_none() || s.find_on_battlefield_named(P1, "Test Jace").is_none());
    assert!(s.find_on_battlefield_named(P1, "Test Bolas").is_none());
    assert_eq!(
        s.object(mine).unwrap().counters.get(&CounterKind::Loyalty),
        Some(&7)
    );
}

// ----- Eternal Taskmaster ----------------------------------------------------------------

#[test]
fn eternal_taskmaster_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ETERNAL_TASKMASTER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ETERNAL_TASKMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let t = s.find_on_battlefield(P0, &ETERNAL_TASKMASTER).unwrap();
    assert!(s.object(t).unwrap().tapped);
}

#[test]
fn eternal_taskmaster_pays_to_return_a_creature_card_when_attacking() {
    for paying in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ETERNAL_TASKMASTER])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 3)
            .build();
        let t = s.find_on_battlefield(P0, &ETERNAL_TASKMASTER).unwrap();
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P0, &[t], P1);
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if paying {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        assert_eq!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(), paying);
    }
}

// ----- Finale of Eternity ----------------------------------------------------------------

#[test]
fn finale_of_eternity_destroys_up_to_three_small_creatures() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_ETERNITY])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand(P0, &FINALE_OF_ETERNITY).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(angel)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "toughness 4 is more than X"
    );
    let s = settle(&cast_x(
        &s,
        P0,
        &FINALE_OF_ETERNITY,
        bears.iter().map(|b| Target::Object(*b)).collect(),
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn finale_of_eternity_with_ten_returns_every_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_ETERNITY])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 12)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &FINALE_OF_ETERNITY,
        vec![],
        10,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Kaya's Ghostform ------------------------------------------------------------------

#[test]
fn kayas_ghostform_returns_the_enchanted_permanent_when_it_dies_or_is_exiled() {
    let exile = CardDefinition::instant(OracleId::new("test-exile"), "Test Exile", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::exile(Objects::Target(0)),
    );
    for use_exile in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[KAYAS_GHOSTFORM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .card_in_hand(P0, doom_spell())
            .card_in_hand(P0, exile.clone())
            .mana(P0, ManaType::Black, 1)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &KAYAS_GHOSTFORM,
                vec![Target::Object(giant)],
                Payment::from_pool()
            )
            .is_err(),
            "only your own permanent"
        );
        let s = settle(&cast(
            &s,
            P0,
            &KAYAS_GHOSTFORM,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let spell = if use_exile { "test-exile" } else { "test-doom" };
        let s = settle(&cast(
            &s,
            P0,
            &OracleId::new(spell),
            vec![Target::Object(bears)],
            Payment::default(),
        ));
        assert!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            "back (exile: {use_exile})"
        );
    }
}

// ----- Massacre Girl ---------------------------------------------------------------------

#[test]
fn massacre_girl_chains_through_small_creatures() {
    let guy = |n: i32| {
        CardDefinition::creature(
            OracleId::new(format!("test-guy-{n}")),
            &format!("Guy {n}"),
            "{0}",
            &["Test"],
            n,
            n,
        )
    };
    let s = Scenario::new()
        .hand(P0, &[MASSACRE_GIRL])
        .permanent(P1, guy(1))
        .permanent(P1, guy(2))
        .permanent(P1, guy(3))
        .permanent(P1, guy(5))
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast(&s, P0, &MASSACRE_GIRL, vec![], Payment::from_pool()));
    let girl = s.find_on_battlefield(P0, &MASSACRE_GIRL).unwrap();
    for n in [1, 2, 3] {
        assert!(
            s.find_on_battlefield_named(P1, &format!("Guy {n}"))
                .is_none(),
            "guy {n}"
        );
    }
    // Three deaths after the first -1/-1 shrink the 5/5 by four in all; Girl is 4/4 untouched.
    let big = s.find_on_battlefield_named(P1, "Guy 5").unwrap();
    assert_eq!(s.toughness(big), Some(1));
    assert_eq!(s.toughness(girl), Some(4));
}

// ----- Ob Nixilis, the Hate-Twisted ------------------------------------------------------

#[test]
fn ob_nixilis_pings_whenever_an_opponent_draws() {
    let draw = CardDefinition::sorcery(OracleId::new("test-draw"), "Test Draw", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(2),
        },
    );
    for (victim, life0, life1) in [(P1, 20, 18), (P0, 20, 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[OB_NIXILIS_THE_HATE_TWISTED])
            .card_in_hand(P0, draw.clone())
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &OracleId::new("test-draw"),
            vec![Target::Player(victim)],
            Payment::default(),
        ));
        assert_eq!(s.player(P0).life, life0);
        assert_eq!(s.player(P1).life, if victim == P1 { life1 } else { 20 });
    }
}

#[test]
fn ob_nixilis_minus_two_destroys_and_lets_its_controller_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[OB_NIXILIS_THE_HATE_TWISTED])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P1, 4)
        .build();
    let ob = s
        .find_on_battlefield(P0, &OB_NIXILIS_THE_HATE_TWISTED)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, ob, "Destroy target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            ob,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18, "the two cards drawn are pinged");
}

// ----- Bolas's Citadel -------------------------------------------------------------------

#[test]
fn bolass_citadel_casts_from_the_top_for_life_and_plays_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLASS_CITADEL])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .build();
    let top = s.player(P0).library[0];
    let life = Payment {
        alternative: Some(AlternativeCost::LifeEqualToManaValue),
        ..Payment::default()
    };
    let s = settle(&cast_from(&s, P0, top, vec![], life).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 18);
    let forest = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn bolass_citadel_sacrifices_ten_nonland_permanents_to_drain_ten() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLASS_CITADEL])
        .battlefield(P0, &[GRIZZLY_BEARS; 10])
        .battlefield(P0, &[FOREST])
        .build();
    let c = s.find_on_battlefield(P0, &BOLASS_CITADEL).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, c, "Sacrifice ten");
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    let mut nine: Vec<ObjectId> = bears[..9].to_vec();
    nine.push(forest);
    assert!(
        activate(&s, P0, c, i, vec![], pay(&nine)).is_err(),
        "a land isn't a nonland permanent"
    );
    let s = settle(&activate(&s, P0, c, i, vec![], pay(&bears)).unwrap());
    assert_eq!(s.player(P1).life, 10);
}

// ----- God-Eternal Bontu -----------------------------------------------------------------

#[test]
fn god_eternal_bontu_sacrifices_any_number_of_other_permanents_to_draw() {
    for (sacrifice, draws) in [(2, 2), (0, 0)] {
        let s = Scenario::new()
            .hand(P0, &[GOD_ETERNAL_BONTU])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Black, 5)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GOD_ETERNAL_BONTU,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let chosen = if sacrifice == 2 {
            vec![bears, giant]
        } else {
            vec![]
        };
        let s = settle(&choose(&s, P0, chosen));
        assert_eq!(s.player(P0).hand.len(), draws);
        assert!(s.find_on_battlefield(P0, &FOREST).is_some());
        assert_eq!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
            sacrifice == 2
        );
    }
}

#[test]
fn god_eternal_bontu_goes_third_from_the_top_when_it_dies() {
    for back in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[GOD_ETERNAL_BONTU])
            .card_in_hand(P0, doom_spell())
            .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
            .build();
        let bontu = s.find_on_battlefield(P0, &GOD_ETERNAL_BONTU).unwrap();
        let s = cast(
            &s,
            P0,
            &OracleId::new("test-doom"),
            vec![Target::Object(bontu)],
            Payment::default(),
        );
        let s = resolve_top(&s);
        let s = settle(&s);
        let s = option(&s, P0, usize::from(back));
        if back {
            let third = s.player(P0).library[2];
            assert_eq!(s.object(third).unwrap().card.name, "God-Eternal Bontu");
        } else {
            assert!(s.find_in_graveyard(P0, &GOD_ETERNAL_BONTU).is_some());
        }
    }
}

// ----- Price of Betrayal -----------------------------------------------------------------

/// Price of Betrayal: up to five counters off a creature, or poison
/// counters off an opponent.
#[test]
fn price_of_betrayal_removes_counters_from_a_creature_or_opponent() {
    let mut s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 6)
        .hand(P0, &[PRICE_OF_BETRAYAL, PRICE_OF_BETRAYAL])
        .mana(P0, ManaType::Black, 2)
        .build();
    s.player_mut(P1).set_poison(4);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &PRICE_OF_BETRAYAL).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 5);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let card = s.find_in_hand(P0, &PRICE_OF_BETRAYAL).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let s = option(&s, P0, 4);
    assert_eq!(s.player(P1).poison(), 0);
}
