//! Adventures in the Forgotten Realms (AFR): black cards.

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

fn treasure() -> CardDefinition {
    cards::token(&cards::token_ids::TREASURE).unwrap()
}

/// Pays with the Treasure (as `colour`) and the given lands.
fn pay_with_treasure(treasure: ObjectId, colour: ManaType, lands: &[ObjectId]) -> Payment {
    let mut sources = vec![ManaSource::new(treasure, 0, Some(colour))];
    sources.extend(lands.iter().map(|l| ManaSource::new(*l, 0, None)));
    Payment {
        mana_sources: sources,
        ..Payment::default()
    }
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn block(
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

// ----- Baleful Beholder ------------------------------------------------------------------

#[test]
fn baleful_beholder_makes_an_opponent_sacrifice_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[BALEFUL_BEHOLDER])
        .battlefield(P1, &[SIGARDAS_SUMMONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALEFUL_BEHOLDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&option(&s, P0, 0));
    assert!(s.find_on_battlefield(P1, &SIGARDAS_SUMMONS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn baleful_beholder_gives_your_creatures_menace() {
    let s = Scenario::new()
        .hand(P0, &[BALEFUL_BEHOLDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SIGARDAS_SUMMONS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALEFUL_BEHOLDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&option(&s, P0, 1));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert!(s.find_on_battlefield(P1, &SIGARDAS_SUMMONS).is_some());
}

// ----- Black Dragon ----------------------------------------------------------------------

#[test]
fn black_dragon_shrinks_an_opponents_creature_only() {
    let s = Scenario::new()
        .hand(P0, &[BLACK_DRAGON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 7)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &BLACK_DRAGON, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let d = s.find_on_battlefield(P0, &BLACK_DRAGON).unwrap();
    assert!(s.has_keyword(d, Keyword::Flying));
}

// ----- Check for Traps -------------------------------------------------------------------

#[test]
fn check_for_traps_costs_one_life_to_whoever_it_favours() {
    for (pick, opponent_loses) in [(LIGHTNING_BOLT, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .hand(P0, &[CHECK_FOR_TRAPS])
            .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS, ISLAND])
            .mana(P0, ManaType::Black, 2)
            .build();
        let island = s.find_in_hand(P1, &ISLAND).unwrap();
        let card = s.find_in_hand(P1, &pick).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CHECK_FOR_TRAPS,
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
            "nonland only"
        );
        let s = settle(&choose(&s, P0, vec![card]));
        assert_eq!(s.exile.len(), 1, "the chosen card is exiled");
        assert_eq!(s.player(P1).hand.len(), 2);
        assert_eq!(s.player(P1).life, if opponent_loses { 19 } else { 20 });
        assert_eq!(s.player(P0).life, if opponent_loses { 20 } else { 19 });
    }
}

// ----- Deadly Dispute --------------------------------------------------------------------

#[test]
fn deadly_dispute_sacrifices_draws_two_and_makes_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[DEADLY_DISPUTE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &DEADLY_DISPUTE).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "the sacrifice is a required cost"
    );
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Demogorgon's Clutches -------------------------------------------------------------

#[test]
fn demogorgons_clutches_discards_mills_and_drains() {
    let s = Scenario::new()
        .hand(P0, &[DEMOGORGONS_CLUTCHES])
        .hand(P1, &[ISLAND, FOREST, MOUNTAIN])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMOGORGONS_CLUTCHES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let hand = s.player(P1).hand.clone();
    let s = settle(&choose(&s, P1, vec![hand[0], hand[1]]));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 4, "two discarded, two milled");
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Devour Intellect ------------------------------------------------------------------

#[test]
fn devour_intellect_lets_the_opponent_choose_without_treasure_mana() {
    let s = Scenario::new()
        .hand(P0, &[DEVOUR_INTELLECT])
        .hand(P1, &[ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOUR_INTELLECT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&choose(&s, P1, vec![island]));
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
}

#[test]
fn devour_intellect_with_treasure_mana_takes_a_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[DEVOUR_INTELLECT])
        .permanent(P0, treasure())
        .hand(P1, &[ISLAND, GRIZZLY_BEARS])
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVOUR_INTELLECT,
        vec![Target::Player(P1)],
        pay_with_treasure(treasure, ManaType::Black, &[]),
    ));
    let s = settle(&choose(&s, P0, vec![bears]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
}

// ----- Ebondeath, Dracolich --------------------------------------------------------------

#[test]
fn ebondeath_can_be_cast_from_the_graveyard_after_another_creature_dies() {
    let build = || {
        Scenario::new()
            .graveyard(P0, &[EBONDEATH_DRACOLICH])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, doom_spell())
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let s = build();
    let ebon = s.find_in_graveyard(P0, &EBONDEATH_DRACOLICH).unwrap();
    assert!(cast_from(&s, P0, ebon, vec![], Payment::from_pool()).is_err());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    let ebon = s.find_in_graveyard(P0, &EBONDEATH_DRACOLICH).unwrap();
    let s = settle(&cast_from(&s, P0, ebon, vec![], Payment::from_pool()).unwrap());
    let e = s.find_on_battlefield(P0, &EBONDEATH_DRACOLICH).unwrap();
    assert!(s.object(e).unwrap().tapped);
    assert!(s.has_keyword(e, Keyword::Flying));
}

#[test]
fn ebondeath_dying_itself_does_not_let_a_copy_return() {
    let s = Scenario::new()
        .graveyard(P0, &[EBONDEATH_DRACOLICH])
        .battlefield(P0, &[EBONDEATH_DRACOLICH])
        .card_in_hand(P0, doom_spell())
        .mana(P0, ManaType::Black, 4)
        .build();
    let alive = s.find_on_battlefield(P0, &EBONDEATH_DRACOLICH).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(alive)],
        Payment::default(),
    ));
    let ids: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Ebondeath, Dracolich")
        .collect();
    assert_eq!(ids.len(), 2);
    for id in ids {
        assert!(cast_from(&s, P0, id, vec![], Payment::from_pool()).is_err());
    }
}

// ----- Eyes of the Beholder --------------------------------------------------------------

#[test]
fn eyes_of_the_beholder_shrinks_by_eleven() {
    let s = Scenario::new()
        .hand(P0, &[EYES_OF_THE_BEHOLDER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &EYES_OF_THE_BEHOLDER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Feign Death -----------------------------------------------------------------------

#[test]
fn feign_death_returns_the_creature_tapped_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[FEIGN_DEATH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FEIGN_DEATH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(back).unwrap().tapped);
    assert_eq!(s.power(back), Some(3));
}

// ----- Forsworn Paladin ------------------------------------------------------------------

#[test]
fn forsworn_paladin_makes_a_treasure_for_a_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FORSWORN_PALADIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let p = s.find_on_battlefield(P0, &FORSWORN_PALADIN).unwrap();
    assert!(s.has_keyword(p, Keyword::Menace));
    let i = ability_index(&s, p, "Create a Treasure");
    let s = settle(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn forsworn_paladin_pump_gives_deathtouch_only_with_treasure_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FORSWORN_PALADIN, GRIZZLY_BEARS, SWAMP, SWAMP, SWAMP])
        .permanent(P0, treasure())
        .build();
    let p = s.find_on_battlefield(P0, &FORSWORN_PALADIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let i = ability_index(&s, p, "Target creature gets +2/+0");
    let plain = settle(
        &activate(
            &s,
            P0,
            p,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&swamps),
        )
        .unwrap(),
    );
    assert_eq!(plain.power(bears), Some(4));
    assert!(!plain.has_keyword(bears, Keyword::Deathtouch));
    let with = settle(
        &activate(
            &s,
            P0,
            p,
            i,
            vec![Target::Object(bears)],
            pay_with_treasure(treasure, ManaType::Black, &swamps[..2]),
        )
        .unwrap(),
    );
    assert_eq!(with.power(bears), Some(4));
    assert!(with.has_keyword(bears, Keyword::Deathtouch));
}

// ----- Gelatinous Cube -------------------------------------------------------------------

#[test]
fn gelatinous_cube_exiles_until_it_leaves_and_dissolves_by_mana_value() {
    let ooze = CardDefinition::creature(
        OracleId::new("test-ooze"),
        "Test Ooze",
        "{1}",
        &["Ooze"],
        1,
        1,
    );
    let s = Scenario::new()
        .hand(P0, &[GELATINOUS_CUBE])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, ooze)
        .card_in_hand(P0, doom_spell())
        .mana(P0, ManaType::Black, 9)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ooze = s.find_on_battlefield_named(P1, "Test Ooze").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GELATINOUS_CUBE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(ooze)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "non-Ooze"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let cube = s.find_on_battlefield(P0, &GELATINOUS_CUBE).unwrap();
    let exiled_giant = exiled(&s, &HILL_GIANT);
    // Dissolve: the wrong X is refused, the right one puts it into the graveyard.
    let i = ability_index(&s, cube, "Dissolve");
    let wrong = activate_x(
        &s,
        P0,
        cube,
        i,
        vec![Target::Object(exiled_giant)],
        Payment::from_pool(),
        3,
    );
    assert!(wrong.is_err(), "Hill Giant has mana value 4");
    let s = settle(
        &activate_x(
            &s,
            P0,
            cube,
            i,
            vec![Target::Object(exiled_giant)],
            Payment::from_pool(),
            4,
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn gelatinous_cube_gives_the_creature_back_when_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[GELATINOUS_CUBE])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, doom_spell())
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GELATINOUS_CUBE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let cube = s.find_on_battlefield(P0, &GELATINOUS_CUBE).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(cube)],
        Payment::default(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Grim Bounty -----------------------------------------------------------------------

#[test]
fn grim_bounty_destroys_a_creature_or_planeswalker_and_pays_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[GRIM_BOUNTY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    for t in [bears, jace] {
        let s = settle(&cast(
            &s,
            P0,
            &GRIM_BOUNTY,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        assert!(s.permanents().all(|o| o.id != t), "destroyed");
        assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    }
}

// ----- Grim Wanderer ---------------------------------------------------------------------

#[test]
fn grim_wanderer_needs_a_creature_to_have_died() {
    let s = Scenario::new()
        .hand(P0, &[GRIM_WANDERER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast(&s, P0, &GRIM_WANDERER, vec![], Payment::from_pool()).is_err());
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    let s = settle(&cast(&s, P0, &GRIM_WANDERER, vec![], Payment::from_pool()));
    let g = s.find_on_battlefield(P0, &GRIM_WANDERER).unwrap();
    assert!(s.has_keyword(g, Keyword::Flash));
}

// ----- Hired Hexblade --------------------------------------------------------------------

#[test]
fn hired_hexblade_draws_only_with_treasure_mana() {
    let build = || {
        Scenario::new()
            .hand(P0, &[HIRED_HEXBLADE])
            .battlefield(P0, &[SWAMP, SWAMP])
            .permanent(P0, treasure())
            .unknown_library(P0, 3)
            .build()
    };
    let s = build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let with = settle(&cast(
        &s,
        P0,
        &HIRED_HEXBLADE,
        vec![],
        pay_with_treasure(treasure, ManaType::Black, &[swamp]),
    ));
    assert_eq!(with.player(P0).hand.len(), 1);
    assert_eq!(with.player(P0).life, 19);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let without = settle(&cast(
        &s,
        P0,
        &HIRED_HEXBLADE,
        vec![],
        Payment::tap(&swamps),
    ));
    assert_eq!(without.player(P0).hand.len(), 0);
    assert_eq!(without.player(P0).life, 20);
}

// ----- Hoard Robber ----------------------------------------------------------------------

#[test]
fn hoard_robber_makes_a_treasure_on_combat_damage() {
    let s = Scenario::new().battlefield(P0, &[HOARD_ROBBER]).build();
    let r = s.find_on_battlefield(P0, &HOARD_ROBBER).unwrap();
    let s = settle(&hit_unblocked(&s, r));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

// ----- Manticore -------------------------------------------------------------------------

#[test]
fn manticore_destroys_a_damaged_creature_an_opponent_controls() {
    let s = Scenario::new()
        .hand(P0, &[MANTICORE, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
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
    let s = resolve_top(&cast(&s, P0, &MANTICORE, vec![], Payment::from_pool()));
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

// ----- Power Word Kill -------------------------------------------------------------------

#[test]
fn power_word_kill_spares_angels_demons_devils_and_dragons() {
    let s = Scenario::new()
        .hand(P0, &[POWER_WORD_KILL])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, BLACK_DRAGON])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let dragon = s.find_on_battlefield(P1, &BLACK_DRAGON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    for bad in [angel, dragon] {
        assert!(
            try_cast(
                &s,
                P0,
                &POWER_WORD_KILL,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = settle(&cast(
        &s,
        P0,
        &POWER_WORD_KILL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Ray of Enfeeblement ---------------------------------------------------------------

#[test]
fn ray_of_enfeeblement_is_harsher_on_white_creatures() {
    let build = |target: OracleId| {
        Scenario::new()
            .hand(P0, &[RAY_OF_ENFEEBLEMENT])
            .battlefield(P1, &[target])
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build(SERRA_ANGEL);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &RAY_OF_ENFEEBLEMENT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "white: -4/-4"
    );
    let s = build(HILL_GIANT);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &RAY_OF_ENFEEBLEMENT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(-1), Some(2)));
}

// ----- Reaper's Talisman -----------------------------------------------------------------

#[test]
fn reapers_talisman_gives_deathtouch_and_drains_when_attacking_alone() {
    let build = |extra: bool| {
        let mut b = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &REAPERS_TALISMAN, P0, &GRIZZLY_BEARS);
        if extra {
            b = b.battlefield(P0, &[HILL_GIANT]);
        }
        b.build()
    };
    let s = build(false);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&attack(&s, P0, &[bears], P1));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    let s = build(true);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = settle(&attack(&s, P0, &[bears, giant], P1));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(s.player(P1).life, 20, "not alone");
}

// ----- Sepulcher Ghoul -------------------------------------------------------------------

#[test]
fn sepulcher_ghoul_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SEPULCHER_GHOUL, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let g = s.find_on_battlefield(P0, &SEPULCHER_GHOUL).unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, g, "Sacrifice another creature");
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, g, i, vec![], sac(g)).is_err(), "another");
    let s = settle(&activate(&s, P0, g, i, vec![], sac(bears[0])).unwrap());
    assert_eq!(s.power(g), Some(4));
    assert!(
        activate(&s, P0, g, i, vec![], sac(bears[1])).is_err(),
        "once each turn"
    );
}

// ----- Shambling Ghast -------------------------------------------------------------------

#[test]
fn shambling_ghast_shrinks_a_creature_or_makes_a_treasure_when_it_dies() {
    for (mode, treasure) in [(0, false), (1, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[SHAMBLING_GHAST])
            .battlefield(P1, &[BEAR_CUB])
            .card_in_hand(P0, doom_spell())
            .build();
        let ghast = s.find_on_battlefield(P0, &SHAMBLING_GHAST).unwrap();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = cast(
            &s,
            P0,
            &OracleId::new("test-doom"),
            vec![Target::Object(ghast)],
            Payment::default(),
        );
        let s = resolve_top(&s);
        let s = option(&s, P0, mode);
        let s = if mode == 0 {
            choose_targets(&s, P0, vec![Target::Object(cub)])
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(count_named(&s, P0, "Treasure Token"), usize::from(treasure));
        if !treasure {
            assert_eq!(s.power(cub), Some(1), "-1/-1");
        }
    }
}

// ----- Skullport Merchant ----------------------------------------------------------------

#[test]
fn skullport_merchant_makes_a_treasure_and_sacrifices_for_cards() {
    let s = Scenario::new()
        .hand(P0, &[SKULLPORT_MERCHANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SKULLPORT_MERCHANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    let m = s.find_on_battlefield(P0, &SKULLPORT_MERCHANT).unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let i = ability_index(&s, m, "Draw a card");
    let pay = |sac| Payment {
        additional: vec![AdditionalCost::Sacrifice(sac)],
        ..Payment::from_pool()
    };
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Black, 4);
    assert!(
        activate(&s, P0, m, i, vec![], pay(m)).is_err(),
        "another creature"
    );
    let s = settle(&activate(&s, P0, m, i, vec![], pay(treasure)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = settle(&activate(&s, P0, m, i, vec![], pay(bears)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Thieves' Tools --------------------------------------------------------------------

#[test]
fn thieves_tools_makes_a_treasure_and_hides_a_weak_creature() {
    let s = Scenario::new()
        .hand(P0, &[THIEVES_TOOLS])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(&s, P0, &THIEVES_TOOLS, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
    let tools = s.find_on_battlefield(P0, &THIEVES_TOOLS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, tools, "Equip");
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Black, 4);
    let on_bears = settle(
        &activate(
            &s,
            P0,
            tools,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(on_bears.cant_be_blocked(bears));
    let on_angel = settle(
        &activate(
            &s,
            P0,
            tools,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!on_angel.cant_be_blocked(angel), "power 4 is blockable");
}

// ----- Vorpal Sword ----------------------------------------------------------------------

#[test]
fn vorpal_sword_boosts_and_can_end_the_game() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &VORPAL_SWORD, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Black, 8)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sword = s.find_on_battlefield(P0, &VORPAL_SWORD).unwrap();
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let i = ability_index(&s, sword, "loses the game");
    let s = settle(&activate(&s, P0, sword, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

// ----- Warlock Class ---------------------------------------------------------------------

#[test]
fn warlock_class_level_one_drains_after_a_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[WARLOCK_CLASS, GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    let s = advance_until(&s, |n| n.turn.step == Step::End && n.priority.is_some());
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn warlock_class_level_two_digs_three_and_level_three_doubles_the_loss() {
    let s = Scenario::new()
        .battlefield(P0, &[WARLOCK_CLASS])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let c = s.find_on_battlefield(P0, &WARLOCK_CLASS).unwrap();
    let i = ability_index(&s, c, "Level 2");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let island = s.player(P0).library[1];
    let s = settle(&choose(&s, P0, vec![island]));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let l3 = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[WARLOCK_CLASS])
        .class_level(P0, &WARLOCK_CLASS, 3)
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-hit"), "Test Hit", "{0}")
                .spell(vec![], lose_life_each_opponent(3)),
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let l3 = settle(&cast(
        &l3,
        P0,
        &OracleId::new("test-hit"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(l3.player(P1).life, 17);
    let l3 = advance_until(&l3, |n| n.turn.step == Step::End && n.priority.is_some());
    let l3 = settle(&l3);
    assert_eq!(l3.player(P1).life, 14, "lost 3 this turn, loses 3 more");
}

fn lose_life_each_opponent(n: i32) -> Effect {
    Effect::LoseLife {
        player: PlayerRef::EachOpponent,
        amount: Amount::Fixed(n),
    }
}

// ----- Westgate Regent -------------------------------------------------------------------

#[test]
fn westgate_regent_grows_by_the_damage_it_deals() {
    let s = Scenario::new().battlefield(P0, &[WESTGATE_REGENT]).build();
    let r = s.find_on_battlefield(P0, &WESTGATE_REGENT).unwrap();
    assert!(s.has_keyword(r, Keyword::Flying));
    let s = settle(&hit_unblocked(&s, r));
    assert_eq!(s.power(r), Some(8));
}

// ----- Wight -----------------------------------------------------------------------------

#[test]
fn wight_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[WIGHT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(&s, P0, &WIGHT, vec![], Payment::from_pool()));
    let wight = s.find_on_battlefield(P0, &WIGHT).unwrap();
    assert!(s.object(wight).unwrap().tapped);
}

#[test]
fn wight_exiles_a_creature_it_damaged_and_makes_a_tapped_zombie() {
    let wall = CardDefinition::creature(
        OracleId::new("test-wall"),
        "Test Wall",
        "{1}",
        &["Wall"],
        0,
        3,
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WIGHT])
        .permanent(P1, wall)
        .build();
    let wight = s.find_on_battlefield(P0, &WIGHT).unwrap();
    let wall = s.find_on_battlefield_named(P1, "Test Wall").unwrap();
    let s = attack(&s, P0, &[wight], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, wall, wight).unwrap();
    let s = advance_until(&s, |n| {
        !n.stack.is_empty() && n.turn.step == Step::CombatDamage
    });
    let s = settle(&s);
    assert!(
        s.find_in_graveyard(P1, &OracleId::new("test-wall"))
            .is_none()
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Test Wall")
    );
    let z = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert!(s.object(z).unwrap().tapped);
}

// ----- Asmodeus the Archfiend ------------------------------------------------------------

#[test]
fn asmodeus_exiles_draws_face_down_and_returns_them_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ASMODEUS_THE_ARCHFIEND])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Black, 4)
        .build();
    let a = s.find_on_battlefield(P0, &ASMODEUS_THE_ARCHFIEND).unwrap();
    let seven = ability_index(&s, a, "Draw seven");
    let back = ability_index(&s, a, "Return all cards");
    let s = settle(&activate(&s, P0, a, seven, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 0, "nothing drawn");
    assert_eq!(s.exile.len(), 7);
    assert_eq!(s.player(P0).library.len(), 3);
    let s = settle(&activate(&s, P0, a, back, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P0).life, 13);
}

// ----- Sphere of Annihilation ------------------------------------------------------------

#[test]
fn sphere_of_annihilation_exiles_small_things_at_your_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[SPHERE_OF_ANNIHILATION])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .step(Step::PrecombatMain)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &SPHERE_OF_ANNIHILATION,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let sphere = s.find_on_battlefield(P0, &SPHERE_OF_ANNIHILATION).unwrap();
    assert_eq!(
        s.object(sphere)
            .unwrap()
            .counters
            .get(&CounterKind::Named("void".into())),
        Some(&2)
    );
    let s = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Upkeep);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SPHERE_OF_ANNIHILATION).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "mana value 4"
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "mana value 5"
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Sphere of Annihilation")
    );
}

// ----- Death-Priest of Myrkul ------------------------------------------------------------

#[test]
fn death_priest_of_myrkul_pumps_zombies_skeletons_and_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_PRIEST_OF_MYRKUL, GRAVEDIGGER, GRIZZLY_BEARS])
        .build();
    let digger = s.find_on_battlefield(P0, &GRAVEDIGGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(digger), Some(3));
    assert_eq!(s.power(bears), Some(2));
}

#[test]
fn death_priest_of_myrkul_pays_for_a_skeleton_after_a_death() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[DEATH_PRIEST_OF_MYRKUL, GRIZZLY_BEARS])
            .card_in_hand(P0, doom_spell())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let mut s = settle(&cast(
            &s,
            P0,
            &OracleId::new("test-doom"),
            vec![Target::Object(bears)],
            Payment::default(),
        ));
        s = advance_until(&s, |n| n.turn.step == Step::End && !n.stack.is_empty());
        s.player_mut(P0).mana_pool.add(ManaType::Black, 1);
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if pay_it {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = settle(&s);
        assert_eq!(count_named(&s, P0, "Skeleton Token"), usize::from(pay_it));
    }
}

// ----- Drider ----------------------------------------------------------------------------

#[test]
fn drider_makes_a_spider_on_combat_damage() {
    let s = Scenario::new().battlefield(P0, &[DRIDER]).build();
    let d = s.find_on_battlefield(P0, &DRIDER).unwrap();
    assert!(s.has_keyword(d, Keyword::Reach));
    let s = settle(&hit_unblocked(&s, d));
    let spider = s.find_on_battlefield_named(P0, "Spider Token").unwrap();
    assert_eq!((s.power(spider), s.toughness(spider)), (Some(2), Some(1)));
    assert!(s.has_keyword(spider, Keyword::Reach) && s.has_keyword(spider, Keyword::Menace));
}

// ----- Lolth, Spider Queen ---------------------------------------------------------------

#[test]
fn lolth_gains_loyalty_when_your_creatures_die_and_makes_spiders() {
    let s = Scenario::new()
        .battlefield(P0, &[LOLTH_SPIDER_QUEEN, GRIZZLY_BEARS])
        .card_in_hand(P0, doom_spell())
        .unknown_library(P0, 3)
        .build();
    let l = s.find_on_battlefield(P0, &LOLTH_SPIDER_QUEEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let loyalty = |s: &GameState| {
        s.object(l)
            .unwrap()
            .counters
            .get(&CounterKind::Loyalty)
            .copied()
    };
    assert_eq!(loyalty(&s), Some(4));
    let zero = ability_index(&s, l, "draw a card");
    let drawn = settle(&activate(&s, P0, l, zero, vec![], Payment::default()).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), 2);
    assert_eq!(drawn.player(P0).life, 19);
    let minus = ability_index(&s, l, "Create two");
    let spiders = settle(&activate(&s, P0, l, minus, vec![], Payment::default()).unwrap());
    assert_eq!(count_named(&spiders, P0, "Spider Token"), 2);
    assert_eq!(
        spiders
            .object(l)
            .unwrap()
            .counters
            .get(&CounterKind::Loyalty),
        Some(&1)
    );
    let died = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-doom"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(loyalty(&died), Some(5));
}

#[test]
fn lolth_emblem_makes_the_opponent_lose_up_to_eight_life_from_combat() {
    let mut s = Scenario::new()
        .battlefield(P0, &[LOLTH_SPIDER_QUEEN, GRIZZLY_BEARS])
        .build();
    let l = s.find_on_battlefield(P0, &LOLTH_SPIDER_QUEEN).unwrap();
    s.object_mut(l)
        .unwrap()
        .counters
        .insert(CounterKind::Loyalty, 8);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, l, "emblem");
    let s = settle(&activate(&s, P0, l, i, vec![], Payment::default()).unwrap());
    let s = hit_unblocked(&s, bears);
    let s = settle(&s);
    assert_eq!(
        s.player(P1).life,
        20 - 2 - 6,
        "2 combat damage, then 8 - 2 more"
    );
}

// ----- Venture and dice cards (black) ----------------------------------------------------

use mtg_engine::mechanics::dungeon::{LOST_MINE_OF_PHANDELVER, TOMB_OF_ANNIHILATION};
use mtg_engine::rng::Rng;

/// Resolves the stack, choosing Lost Mine of Phandelver when a dungeon is
/// asked for and keeping the whole scry; stops at any other decision.
fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    loop {
        match &s.pending {
            None if s.stack.is_empty() => return s,
            None => s = resolve_top(&s),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseDungeon { options, .. },
                ..
            }) => {
                let i = options
                    .iter()
                    .position(|d| *d == LOST_MINE_OF_PHANDELVER)
                    .unwrap();
                s = option(&s, P0, i);
            }
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            }) => s = keep_all(&s),
            Some(_) => return s,
        }
    }
}

fn room(s: &GameState) -> Option<u32> {
    queries::dungeon_view(s, P0).map(|v| v.room)
}

fn completed(s: &GameState, dungeon: OracleId) -> GameState {
    let mut done = s.clone();
    done.player_mut(P0).completed_dungeons.push(dungeon);
    done
}

/// The game's next d20 rolls come up `naturals`.
fn rigged(s: &GameState, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = Rng::new(*seed);
            naturals.iter().all(|n| r.below(20) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = Rng::new(seed);
    s
}

fn to_damage(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// Acererak: returns to hand and ventures unless Tomb of Annihilation was
/// completed (another dungeon doesn't matter).
#[test]
fn acererak_bounces_itself_and_ventures() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ACERERAK_THE_ARCHLICH])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let cast_it = |s: &GameState| cast(s, P0, &ACERERAK_THE_ARCHLICH, vec![], Payment::from_pool());
    let s = settle_stack(&cast_it(&build()));
    assert!(s.find_in_hand(P0, &ACERERAK_THE_ARCHLICH).is_some());
    assert!(s.find_on_battlefield(P0, &ACERERAK_THE_ARCHLICH).is_none());
    assert_eq!(room(&s), Some(0));
    // Lost Mine completed: still bounces.
    let s = settle_stack(&cast_it(&completed(&build(), LOST_MINE_OF_PHANDELVER)));
    assert!(s.find_in_hand(P0, &ACERERAK_THE_ARCHLICH).is_some());
    // Tomb completed: stays, no venture.
    let s = settle_stack(&cast_it(&completed(&build(), TOMB_OF_ANNIHILATION)));
    assert!(s.find_on_battlefield(P0, &ACERERAK_THE_ARCHLICH).is_some());
    assert_eq!(room(&s), None);
}

/// Acererak: attacking makes a Zombie unless the opponent sacrifices a
/// creature (their choice to pay or not).
#[test]
fn acererak_attack_zombie_unless_sacrifice() {
    let build = |opp: bool| {
        let mut b = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ACERERAK_THE_ARCHLICH]);
        if opp {
            b = b.battlefield(P1, &[HILL_GIANT]);
        }
        b.build()
    };
    let s = build(true);
    let ace = s.find_on_battlefield(P0, &ACERERAK_THE_ARCHLICH).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&attack(&s, P0, &[ace], P1));
    let paid = choose(&s, P1, vec![giant]);
    assert!(paid.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(paid.find_on_battlefield_named(P0, "Zombie Token").is_none());
    let declined = choose(&s, P1, vec![]);
    assert!(declined.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(
        declined
            .find_on_battlefield_named(P0, "Zombie Token")
            .is_some()
    );
    // Nothing to sacrifice: the Zombie comes.
    let s = build(false);
    let ace = s.find_on_battlefield(P0, &ACERERAK_THE_ARCHLICH).unwrap();
    let s = settle_stack(&attack(&s, P0, &[ace], P1));
    assert!(s.find_on_battlefield_named(P0, "Zombie Token").is_some());
}

/// Clattering Skeletons: dying ventures.
#[test]
fn clattering_skeletons_venture_when_they_die() {
    let s = Scenario::new()
        .battlefield(P0, &[CLATTERING_SKELETONS])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let sk = s.find_on_battlefield(P0, &CLATTERING_SKELETONS).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(sk)],
        Payment::from_pool(),
    );
    let s = settle_stack(&s);
    assert!(s.find_in_graveyard(P0, &CLATTERING_SKELETONS).is_some());
    assert_eq!(room(&s), Some(0));
}

/// Dungeon Crawler: enters tapped; completing a dungeon lets you return it
/// from the graveyard (or not).
#[test]
fn dungeon_crawler_returns_when_you_complete_a_dungeon() {
    let venture_card = || {
        CardDefinition::sorcery(OracleId::new("test-venture"), "Test Venture", "{0}")
            .spell(vec![], Effect::venture())
    };
    let s = Scenario::new()
        .hand(P0, &[DUNGEON_CRAWLER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUNGEON_CRAWLER,
        vec![],
        Payment::from_pool(),
    ));
    let c = s.find_on_battlefield(P0, &DUNGEON_CRAWLER).unwrap();
    assert!(s.object(c).unwrap().tapped);

    let mut b = Scenario::new()
        .graveyard(P0, &[DUNGEON_CRAWLER])
        .library(P0, &[ISLAND, ISLAND, ISLAND]);
    for _ in 0..4 {
        b = b.card_in_hand(P0, venture_card());
    }
    let s = b.build();
    let venture = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Venture").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    // Cave Entrance, Goblin Lair, Dark Pool, Temple of Dumathoin.
    let mut s = keep_all(&resolve_top(&pick(&venture(&s))));
    s = resolve_top(&option(&venture(&s), P0, 0));
    s = resolve_top(&option(&venture(&s), P0, 1));
    s = resolve_top(&venture(&s));
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "{:?} {:?}", s.pending, s.stack.len());
    let yes = option(&s, P0, 1);
    assert!(
        yes.find_in_hand(P0, &DUNGEON_CRAWLER).is_some(),
        "{:?} / {:?}",
        s.pending,
        yes.pending
    );
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &DUNGEON_CRAWLER).is_some());
}

fn pick(s: &GameState) -> GameState {
    settle_dungeon(s)
}

fn settle_dungeon(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) => {
            let i = options
                .iter()
                .position(|d| *d == LOST_MINE_OF_PHANDELVER)
                .unwrap();
            option(s, P0, i)
        }
        _ => s.clone(),
    }
}

/// Fates' Reversal: returns a creature card (up to one) and ventures; a
/// noncreature card isn't a legal target.
#[test]
fn fates_reversal_returns_a_creature_and_ventures() {
    let build = || {
        Scenario::new()
            .hand(P0, &[FATES_REVERSAL])
            .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FATES_REVERSAL,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let with = settle_stack(&cast(
        &s,
        P0,
        &FATES_REVERSAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(with.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(room(&with), Some(0));
    let without = settle_stack(&cast(&s, P0, &FATES_REVERSAL, vec![], Payment::from_pool()));
    assert!(without.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(room(&without), Some(0));
}

/// Herald of Hadar: {5}{B} rolls; each band drains as printed, a 20 also
/// makes two Treasures.
#[test]
fn herald_of_hadar_circle_of_death() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_HADAR])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let herald = s.find_on_battlefield(P0, &HERALD_OF_HADAR).unwrap();
    let i = ability_index(&s, herald, "Circle of Death");
    let s = activate(&s, P0, herald, i, vec![], Payment::from_pool()).unwrap();
    let low = resolve_top(&rigged(&s, &[9]));
    assert_eq!((low.player(P1).life, low.player(P0).life), (18, 20));
    let mid = resolve_top(&rigged(&s, &[10]));
    assert_eq!((mid.player(P1).life, mid.player(P0).life), (18, 22));
    assert!(
        mid.find_on_battlefield_named(P0, "Treasure Token")
            .is_none()
    );
    let high = resolve_top(&rigged(&s, &[20]));
    assert_eq!((high.player(P1).life, high.player(P0).life), (18, 22));
    assert_eq!(
        high.find_all_on_battlefield(P0, &mtg_engine::cards::token_ids::TREASURE)
            .len(),
        2
    );
}

/// Lightfoot Rogue: attacking rolls; each band's bonuses.
#[test]
fn lightfoot_rogue_sneak_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LIGHTFOOT_ROGUE])
        .build();
    let rogue = s.find_on_battlefield(P0, &LIGHTFOOT_ROGUE).unwrap();
    let s = attack(&s, P0, &[rogue], P1);
    let low = resolve_top(&rigged(&s, &[9]));
    assert!(low.has_keyword(rogue, Keyword::Deathtouch));
    assert_eq!(low.power(rogue), Some(2));
    let mid = resolve_top(&rigged(&s, &[10]));
    assert!(mid.has_keyword(rogue, Keyword::Deathtouch));
    assert_eq!(mid.power(rogue), Some(3));
    assert!(!mid.has_keyword(rogue, Keyword::FirstStrike));
    let high = resolve_top(&rigged(&s, &[20]));
    assert!(high.has_keyword(rogue, Keyword::Deathtouch));
    assert!(high.has_keyword(rogue, Keyword::FirstStrike));
    assert_eq!(high.power(rogue), Some(5));
}

/// Precipitous Drop: -2/-2, or -5/-5 once its controller has completed a
/// dungeon (the enchanted creature's controller doesn't matter); ventures
/// when it enters.
#[test]
fn precipitous_drop_shrinks_more_after_a_dungeon() {
    let build = || {
        Scenario::new()
            .hand(P0, &[PRECIPITOUS_DROP])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let play = |s: &GameState| {
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        settle_stack(&cast(
            s,
            P0,
            &PRECIPITOUS_DROP,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ))
    };
    let s = build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let after = play(&s);
    assert_eq!(after.power(giant), Some(1));
    assert_eq!(room(&after), Some(0));
    // Completed by the enchanted creature's controller: still -2/-2.
    let mut theirs = build();
    theirs
        .player_mut(P1)
        .completed_dungeons
        .push(LOST_MINE_OF_PHANDELVER);
    assert_eq!(play(&theirs).power(giant), Some(1));
    // Completed by the Aura's controller: -5/-5, so it dies.
    let after = play(&completed(&build(), LOST_MINE_OF_PHANDELVER));
    assert!(after.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Yuan-Ti Fang-Blade: deathtouch; combat damage to a player ventures.
#[test]
fn yuan_ti_fang_blade_ventures_on_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[YUAN_TI_FANG_BLADE])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let fang = s.find_on_battlefield(P0, &YUAN_TI_FANG_BLADE).unwrap();
    assert!(s.has_keyword(fang, Keyword::Deathtouch));
    let s = settle_stack(&to_damage(&attack(&s, P0, &[fang], P1)));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(room(&s), Some(0));
}

/// Zombie Ogre: ventures at your end step only if a creature died this turn.
#[test]
fn zombie_ogre_ventures_after_a_death() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[ZOMBIE_OGRE, GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .build()
    };
    let quiet = advance_until(&build(), |s| s.turn.step == Step::End);
    assert!(quiet.stack.is_empty());
    assert_eq!(room(&quiet), None);
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle_stack(&s);
    assert_eq!(room(&s), Some(0));
}

// ----- The Book of Vile Darkness ----------------------------------------------------------

/// Vecna has the Book's, the Eye's and the Hand's triggered abilities as it
/// enters (ruling), and none of their other abilities.
#[test]
fn the_book_of_vile_darkness_makes_vecna_from_the_exiled_cards() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THE_BOOK_OF_VILE_DARKNESS, EYE_OF_VECNA, HAND_OF_VECNA],
        )
        .unknown_library(P0, 5)
        .build();
    let book = bf(&s, P0, &THE_BOOK_OF_VILE_DARKNESS);
    let (eye, hand) = (bf(&s, P0, &EYE_OF_VECNA), bf(&s, P0, &HAND_OF_VECNA));
    let i = ability_index(&s, book, "Exile The Book");
    let paying = |ids: &[ObjectId]| {
        let pay = Payment {
            additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
            ..Payment::default()
        };
        activate(&s, P0, book, i, vec![], pay)
    };
    assert!(paying(&[eye]).is_err());
    let s = resolve_top(&paying(&[eye, hand]).unwrap());
    let vecna = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Vecna")
        .unwrap();
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert_eq!(pt(&s, vecna), (8, 8));
    let card = &s.object(vecna).unwrap().card;
    let triggered = |a: &&Ability| matches!(a, Ability::Triggered(_));
    assert_eq!(card.abilities.iter().filter(triggered).count(), 4);
    assert!(
        !card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
    // The Eye's "when this enters".
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (18, 1));
    // The Hand's: +X/+X, a creature named Vecna.
    let s = resolve_stack(&advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    }));
    assert_eq!(pt(&s, vecna), (9, 9));
    // The Book's: 2 life lost this turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(resolve_stack(&s).permanents_controlled_by(P0).len(), 2);
}
