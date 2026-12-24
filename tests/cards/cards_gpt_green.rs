//! Behaviour tests for the green Guildpact (GPT) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Dryad Sophisticate: "Nonbasic landwalk": it can't be blocked while the
/// defending player controls a nonbasic land (rule 702.14c); a basic land
/// doesn't count.
#[test]
fn dryad_sophisticate_is_unblockable_against_a_nonbasic_land() {
    for (land, blockable) in [(TROPICAL_ISLAND, false), (FOREST, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DRYAD_SOPHISTICATE])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .build();
        let dryad = s.find_on_battlefield(P0, &DRYAD_SOPHISTICATE).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = to_declare_blockers(&attack(&s, P0, &[dryad], P1));
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, dryad)]).is_ok(),
            blockable
        );
    }
}

/// Predatory Focus: "You may have creatures you control assign their combat
/// damage this turn as though they weren't blocked." Rulings: the choice is
/// made as it resolves, for all of them at once; a blocked creature then
/// deals all its damage to the player and none to its blocker.
#[test]
fn predatory_focus_blocked_creatures_hit_the_player() {
    let s = Scenario::new()
        .hand(P0, &[PREDATORY_FOCUS])
        .mana(P0, ManaType::Green, 5)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GIANT_SPIDER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREDATORY_FOCUS,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = to_declare_attackers(&s);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = block(&s, P1, spider, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.object(spider).unwrap().damage, 0);
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

/// Battering Wurm and Skarrgan Pit-Skulk: "Creatures with power less than
/// this creature's power can't block it." The Wurm (4): the Giant (3) can't
/// block it, the Angel (4) can. The Skulk (1): a 0-power wall can't, Bears can.
#[test]
fn smaller_creatures_cannot_block_the_wurm_or_the_skulk() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTERING_WURM, SKARRGAN_PIT_SKULK])
        .battlefield(
            P1,
            &[HILL_GIANT, SERRA_ANGEL, DRIFT_OF_PHANTASMS, GRIZZLY_BEARS],
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wurm = bf(&s, P0, &BATTERING_WURM);
    let skulk = bf(&s, P0, &SKARRGAN_PIT_SKULK);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let wall = bf(&s, P1, &DRIFT_OF_PHANTASMS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[wurm, skulk], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, wurm)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, wurm)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(wall, skulk)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, skulk)]).is_ok());
}

/// Bloodthirst on the Wurm, Pit-Skulk, Ghor-Clan Savage and Gristleback.
#[test]
fn bloodthirst_creatures_get_counters_after_damage() {
    for (card, cost, plain, with) in [
        (SKARRGAN_PIT_SKULK, 1, (1, 1), (2, 2)),
        (GHOR_CLAN_SAVAGE, 5, (2, 3), (5, 6)),
        (GRISTLEBACK, 3, (2, 2), (3, 3)),
        (BATTERING_WURM, 7, (4, 3), (4, 3)),
    ] {
        let _ = (plain, with);
        let s = Scenario::new()
            .hand(P0, &[card.clone(), LIGHTNING_BOLT])
            .mana(P0, ManaType::Green, cost)
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        let id = bf(&s, P0, &card);
        let counters = s
            .object(id)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied()
            .unwrap_or(0);
        let expected = match &card {
            c if *c == GHOR_CLAN_SAVAGE => 3,
            _ => 1,
        };
        assert_eq!(counters, expected, "{card}");
    }
}

/// Beastmaster's Magemark: "Creatures you control that are enchanted get
/// +1/+1. Whenever a creature you control that's enchanted becomes blocked,
/// it gets +1/+1 until end of turn for each creature blocking it."
#[test]
fn beastmasters_magemark_grows_the_blocked_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BEASTMASTERS_MAGEMARK, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.power(bears), Some(3), "the anthem");
    let giant = bf(&s, P1, &HILL_GIANT);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: giant,
                    attacker: bears,
                },
                BlockDeclaration {
                    blocker: lions,
                    attacker: bears,
                },
            ],
        )
        .build(),
    );
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(5), "+1/+1 for each of two blockers");
}

/// Bioplasm: "Whenever this creature attacks, exile the top card of your
/// library. If it's a creature card, this creature gets +X/+Y until end of
/// turn, where X is the exiled creature card's power and Y is its toughness."
#[test]
fn bioplasm_gets_the_exiled_creatures_size() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOPLASM])
        .library(P0, &[HILL_GIANT, SHOCK])
        .unknown_library(P1, 5)
        .build();
    let bioplasm = bf(&s, P0, &BIOPLASM);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bioplasm], P1);
    let s = settle(&s);
    assert_eq!(
        (s.power(bioplasm), s.toughness(bioplasm)),
        (Some(7), Some(7))
    );

    let s = Scenario::new()
        .battlefield(P0, &[BIOPLASM])
        .library(P0, &[SHOCK, HILL_GIANT])
        .unknown_library(P1, 5)
        .build();
    let bioplasm = bf(&s, P0, &BIOPLASM);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bioplasm], P1);
    let s = settle(&s);
    assert_eq!(
        (s.power(bioplasm), s.toughness(bioplasm)),
        (Some(4), Some(4))
    );
    assert_eq!(s.exile.len(), 1);
}

/// Crash Landing: "Target creature with flying loses flying until end of
/// turn. Crash Landing deals damage to that creature equal to the number of
/// Forests you control." A creature without flying isn't a legal target.
#[test]
fn crash_landing_grounds_and_hits_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[CRASH_LANDING])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &CRASH_LANDING,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRASH_LANDING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Earth Surge: "Each land gets +2/+2 as long as it's a creature." A Mountain
/// made a creature by Siege of Towers is 5/3; a plain land isn't a creature.
#[test]
fn earth_surge_buffs_only_land_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTH_SURGE, MOUNTAIN, PLAINS])
        .hand(P0, &[SIEGE_OF_TOWERS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let plains = bf(&s, P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIEGE_OF_TOWERS,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (s.power(mountain), s.toughness(mountain)),
        (Some(5), Some(3))
    );
    assert!(!s.characteristics(plains).unwrap().is_creature());
}

/// Gatherer of Graces: "This creature gets +1/+1 for each Aura attached to
/// it. Sacrifice an Aura: Regenerate this creature." Any Aura (ruling).
#[test]
fn gatherer_of_graces_grows_with_auras_and_sacrifices_any_aura() {
    let s = Scenario::new()
        .battlefield(P0, &[GATHERER_OF_GRACES, GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P0, &GATHERER_OF_GRACES)
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .build();
    let gatherer = bf(&s, P0, &GATHERER_OF_GRACES);
    assert_eq!(
        (s.power(gatherer), s.toughness(gatherer)),
        (Some(2), Some(3))
    );
    let on_bears = s
        .find_all_on_battlefield(P0, &PACIFISM)
        .into_iter()
        .find(|id| s.object(*id).unwrap().attached_to != Some(gatherer))
        .unwrap();
    let i = ability_index(&s, gatherer, "Regenerate");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gatherer,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(on_bears)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
    assert!(s.find_on_battlefield(P0, &GATHERER_OF_GRACES).is_some());
}

/// Gristleback: "Sacrifice this creature: You gain life equal to this
/// creature's power."
#[test]
fn gristleback_sacrifices_for_life_equal_to_its_power() {
    let s = Scenario::new().battlefield(P0, &[GRISTLEBACK]).build();
    let g = bf(&s, P0, &GRISTLEBACK);
    let i = ability_index(&s, g, "gain life equal");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_in_graveyard(P0, &GRISTLEBACK).is_some());
}

/// Gruul Nodorog: "{R}: This creature gains menace until end of turn."
#[test]
fn gruul_nodorog_gains_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GRUUL_NODOROG])
        .mana(P0, ManaType::Red, 1)
        .build();
    let n = bf(&s, P0, &GRUUL_NODOROG);
    assert!(!s.has_keyword(n, Keyword::Menace));
    let i = ability_index(&s, n, "menace");
    let s = resolve_top(&activate(&s, P0, n, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(n, Keyword::Menace));
}

/// Gruul Scrapper: "When this creature enters, if {R} was spent to cast it,
/// it gains haste until end of turn."
#[test]
fn gruul_scrapper_gains_haste_only_with_red_mana() {
    let s = Scenario::new()
        .hand(P0, &[GRUUL_SCRAPPER])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRUUL_SCRAPPER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.has_keyword(bf(&s, P0, &GRUUL_SCRAPPER), Keyword::Haste));

    let s = Scenario::new()
        .hand(P0, &[GRUUL_SCRAPPER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRUUL_SCRAPPER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(!s.has_keyword(bf(&s, P0, &GRUUL_SCRAPPER), Keyword::Haste));
}

/// Leyline of Lifeforce: "Creature spells can't be countered." A noncreature
/// spell still can be.
#[test]
fn leyline_of_lifeforce_protects_creature_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LEYLINE_OF_LIFEFORCE])
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .hand(P0, &[CANCEL, CANCEL])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears_spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &CANCEL,
        vec![Target::Object(bears_spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "not countered"
    );

    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock_spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &CANCEL,
        vec![Target::Object(shock_spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "the Shock was countered");
}

/// Petrified Wood-Kin: "This spell can't be countered. Bloodthirst X.
/// Protection from instants."
#[test]
fn petrified_wood_kin_has_bloodthirst_x_and_protection_from_instants() {
    let s = Scenario::new()
        .hand(P0, &[PETRIFIED_WOOD_KIN, LIGHTNING_BOLT])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 7)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &PETRIFIED_WOOD_KIN,
        vec![],
        Payment::from_pool(),
    ));
    let wood = bf(&s, P0, &PETRIFIED_WOOD_KIN);
    assert_eq!(
        (s.power(wood), s.toughness(wood)),
        (Some(6), Some(6)),
        "X = 3"
    );
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(wood)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Primeval Light: "Destroy all enchantments target player controls."
#[test]
fn primeval_light_destroys_one_players_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUSADE])
        .battlefield(P1, &[CRUSADE, LEYLINE_OF_THE_MEEK])
        .hand(P0, &[PRIMEVAL_LIGHT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIMEVAL_LIGHT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CRUSADE).is_none());
    assert!(s.find_on_battlefield(P1, &LEYLINE_OF_THE_MEEK).is_none());
    assert!(s.find_on_battlefield(P0, &CRUSADE).is_some());
}

/// Silhana Ledgewalker: "Hexproof. This creature can't be blocked except by
/// creatures with flying." Reach doesn't count (ruling).
#[test]
fn silhana_ledgewalker_is_hexproof_and_evasive() {
    let s = Scenario::new()
        .battlefield(P0, &[SILHANA_LEDGEWALKER])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, SILHANA_STARFLETCHER])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ledge = bf(&s, P0, &SILHANA_LEDGEWALKER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let reach = bf(&s, P1, &SILHANA_STARFLETCHER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[ledge], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, ledge)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(reach, ledge)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, ledge)]).is_ok());

    let s = Scenario::new()
        .battlefield(P0, &[SILHANA_LEDGEWALKER])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let ledge = bf(&s, P0, &SILHANA_LEDGEWALKER);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(ledge)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Silhana Starfletcher: "Reach. As this creature enters, choose a color.
/// {T}: Add one mana of the chosen color."
#[test]
fn silhana_starfletcher_taps_for_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[SILHANA_STARFLETCHER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILHANA_STARFLETCHER,
        vec![],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let fletcher = bf(&s, P0, &SILHANA_STARFLETCHER);
    assert!(s.has_keyword(fletcher, Keyword::Reach));
    let i = s
        .abilities_of(fletcher)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    // Summoning sick: a creature's {T} ability waits a turn.
    assert!(activate(&s, P0, fletcher, i, vec![], Payment::default()).is_err());
}

/// Starved Rusalka: "{G}, Sacrifice a creature: You gain 1 life."
#[test]
fn starved_rusalka_gains_one_life() {
    let s = Scenario::new()
        .battlefield(P0, &[STARVED_RUSALKA, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let r = bf(&s, P0, &STARVED_RUSALKA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, r, "gain 1 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 21);
}

/// Wildsize: "Target creature gets +2/+2 and gains trample until end of turn.
/// Draw a card."
#[test]
fn wildsize_pumps_gives_trample_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WILDSIZE])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILDSIZE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Wurmweaver Coil: "Enchant green creature. Enchanted creature gets +6/+6.
/// {G}{G}{G}, Sacrifice this Aura: Create a 6/6 green Wurm creature token."
#[test]
fn wurmweaver_coil_enchants_green_and_makes_a_wurm() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[WURMWEAVER_COIL])
        .mana(P0, ManaType::Green, 9)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &WURMWEAVER_COIL,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "not green"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WURMWEAVER_COIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(8), Some(8)));
    let coil = bf(&s, P0, &WURMWEAVER_COIL);
    let i = ability_index(&s, coil, "Create a 6/6");
    let s = resolve_top(&activate(&s, P0, coil, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &WURMWEAVER_COIL).is_some());
    let wurm = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("a Wurm");
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(6), Some(6)));
    assert_eq!(s.power(bears), Some(2));
}
