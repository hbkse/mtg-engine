//! Behaviour tests for the red Invasion (INV) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

#[test]
fn ancient_kavu_becomes_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_KAVU])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let kavu = s.find_on_battlefield(P0, &ANCIENT_KAVU).unwrap();
    assert!(!s.characteristics(kavu).unwrap().colors.is_empty());
    let i = ability_index(&s, kavu, "colorless");
    let s = resolve_top(&activate(&s, P0, kavu, i, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(kavu).unwrap();
    assert!(c.colors.is_empty());
    assert!(!c.types.contains(&CardType::Artifact));
}

#[test]
fn breath_of_darigaaz_spares_flyers_and_hits_harder_when_kicked() {
    let start = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[BREATH_OF_DARIGAAZ])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = start.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &start,
        P0,
        &BREATH_OF_DARIGAAZ,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    let kick = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&start, P0, &BREATH_OF_DARIGAAZ, vec![], kick));
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn chaotic_strike_waits_for_blockers_then_flips_and_draws() {
    let mut won = false;
    let mut lost = false;
    for seed in 0..20 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[CHAOTIC_STRIKE])
            .library(P0, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 2)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let targets = vec![Target::Object(bears)];
        assert!(
            try_cast(
                &s,
                P0,
                &CHAOTIC_STRIKE,
                targets.clone(),
                Payment::from_pool()
            )
            .is_err(),
            "blockers aren't declared yet"
        );
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
        let s = resolve_top(&cast(
            &s,
            P0,
            &CHAOTIC_STRIKE,
            targets,
            Payment::from_pool(),
        ));
        assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
        match s.power(bears) {
            Some(3) => won = true,
            _ => lost = true,
        }
    }
    assert!(won && lost);
}

#[test]
fn collapsing_borders_gains_for_domain_then_deals_three_to_that_player() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .battlefield(P0, &[COLLAPSING_BORDERS])
        .battlefield(P1, &[FOREST, SWAMP, SWAMP, MOUNTAIN])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20 + 3 - 3);
    assert_eq!(s.player(P0).life, 20);
    // And on the controller's own upkeep, with no lands.
    let s = advance_until(&s, |s| s.turn.number == 4 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
}

fn cards_05_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_05_pool(mut scenario: Scenario, p: PlayerId) -> Scenario {
    for mana in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        scenario = scenario.mana(p, mana, 10);
    }
    scenario
}

fn cards_05_kick() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Casts from the pool, kicked or not, and resolves the spell.
fn cards_05_cast(s: &GameState, card: &OracleId, targets: Vec<Target>, kick: bool) -> GameState {
    let pay = if kick {
        cards_05_kick()
    } else {
        Payment::from_pool()
    };
    resolve_top(&cast(s, P0, card, targets, pay))
}

fn cards_05_try_activate(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let index = ability_index(s, source, fragment);
    activate(s, P0, source, index, targets, Payment::from_pool())
}

fn cards_05_activate(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    resolve_top(&cards_05_try_activate(s, source, fragment, targets).unwrap())
}

fn cards_05_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn cards_05_has(s: &GameState, id: ObjectId, keyword: Keyword) -> bool {
    s.has_keyword(id, keyword)
}

#[test]
fn firebrand_ranger_puts_a_basic_land_without_using_the_land_drop() {
    let s = cards_05_pool(
        Scenario::new()
            .battlefield(P0, &[FIREBRAND_RANGER])
            .hand(P0, &[FOREST, MOUNTAIN, SHIVAN_OASIS]),
        P0,
    )
    .build();
    let ranger = cards_05_bf(&s, P0, &FIREBRAND_RANGER);
    let asked = cards_05_activate(&s, ranger, "basic land", vec![]);
    let forest = asked.find_in_hand(P0, &FOREST).unwrap();
    let oasis = asked.find_in_hand(P0, &SHIVAN_OASIS).unwrap();
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![oasis],
    };
    assert!(apply(&asked, refused, &ApplyFlags::NONE).is_err());

    let declined = choose(&asked, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_none());

    let put = choose(&asked, P0, vec![forest]);
    assert!(put.find_on_battlefield(P0, &FOREST).is_some());
    let played = play_land(&put, P0, &MOUNTAIN);
    assert!(played.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn ghitu_fire_is_a_sorcery_unless_two_more_is_paid() {
    for x in [0, 3] {
        let s = cards_05_pool(Scenario::new().hand(P0, &[GHITU_FIRE]), P0).build();
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &GHITU_FIRE,
            vec![Target::Player(P1)],
            x,
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).life, 20 - x as i32);
    }
    // On the opponent's turn it needs {2} more.
    for (mana, surcharged, ok) in [(5, true, true), (4, true, false), (5, false, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[GHITU_FIRE])
            .mana(P0, ManaType::Red, mana)
            .build();
        let s = act(&s, GameAction::pass(P1));
        let card = s.find_in_hand(P0, &GHITU_FIRE).unwrap();
        let additional = if surcharged {
            vec![AdditionalCost::FlashSurcharge]
        } else {
            vec![]
        };
        let action = GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(Payment {
                additional,
                ..Payment::from_pool()
            })
            .build();
        let result = apply(&s, action, &ApplyFlags::NONE);
        assert_eq!(result.is_ok(), ok);
        if let Ok(next) = result {
            assert_eq!(resolve_top(&next).player(P1).life, 18);
        }
    }
}

#[test]
fn goblin_spy_reveals_the_top_card_of_its_controllers_library_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_SPY])
        .library(P0, &[FOREST, MOUNTAIN])
        .library(P1, &[FOREST])
        .build();
    assert!(s.top_card_revealed(P0));
    assert!(!s.top_card_revealed(P1));
}

#[test]
fn hooded_kavu_gains_fear_until_end_of_turn() {
    let s = cards_05_pool(
        Scenario::new()
            .battlefield(P0, &[HOODED_KAVU])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let kavu = cards_05_bf(&s, P0, &HOODED_KAVU);
    let bears = cards_05_bf(&s, P1, &GRIZZLY_BEARS);
    let s = cards_05_activate(&s, kavu, "fear", vec![]);
    assert!(cards_05_has(&s, kavu, Keyword::Fear));
    let attacked = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[kavu], P1));
    assert!(try_declare_blocks(&attacked, P1, &[(bears, kavu)]).is_err());
    let later = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!cards_05_has(&later, kavu, Keyword::Fear));
}

#[test]
fn kavu_aggressor_kicked_gets_a_counter_and_never_blocks() {
    for kick in [false, true] {
        let s = cards_05_pool(Scenario::new().hand(P0, &[KAVU_AGGRESSOR]), P0).build();
        let s = cards_05_cast(&s, &KAVU_AGGRESSOR, vec![], kick);
        let kavu = cards_05_bf(&s, P0, &KAVU_AGGRESSOR);
        assert_eq!(cards_05_pt(&s, kavu), if kick { (4, 3) } else { (3, 2) });
    }
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KAVU_AGGRESSOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let kavu = cards_05_bf(&s, P0, &KAVU_AGGRESSOR);
    let bears = cards_05_bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P1, &[bears], P0));
    assert!(try_declare_blocks(&s, P0, &[(kavu, bears)]).is_err());
}

#[test]
fn kavu_monarch_gives_every_kavu_trample_and_grows_on_other_kavu() {
    let s = cards_05_pool(
        Scenario::new()
            .battlefield(P1, &[HOODED_KAVU, GRIZZLY_BEARS])
            .hand(P0, &[KAVU_MONARCH, KAVU_SCOUT]),
        P0,
    )
    .build();
    let s = cards_05_cast(&s, &KAVU_MONARCH, vec![], false);
    let monarch = cards_05_bf(&s, P0, &KAVU_MONARCH);
    assert!(s.stack.is_empty());
    assert_eq!(cards_05_pt(&s, monarch), (3, 3));
    assert!(cards_05_has(&s, monarch, Keyword::Trample));
    assert!(cards_05_has(
        &s,
        cards_05_bf(&s, P1, &HOODED_KAVU),
        Keyword::Trample
    ));
    assert!(!cards_05_has(
        &s,
        cards_05_bf(&s, P1, &GRIZZLY_BEARS),
        Keyword::Trample
    ));
    let s = resolve_stack(&cards_05_cast(&s, &KAVU_SCOUT, vec![], false));
    assert_eq!(cards_05_pt(&s, monarch), (4, 4));
}

#[test]
fn kavu_runner_and_skittish_kavu_watch_for_white_or_blue_opponents() {
    for (theirs, quiet) in [
        (GRIZZLY_BEARS, true),
        (SAVANNAH_LIONS, false),
        (TOWER_DRAKE, false),
    ] {
        // Your own white creature doesn't count.
        let s = Scenario::new()
            .battlefield(P0, &[KAVU_RUNNER, SKITTISH_KAVU, SAVANNAH_LIONS])
            .battlefield(P1, &[theirs])
            .build();
        let runner = cards_05_bf(&s, P0, &KAVU_RUNNER);
        let skittish = cards_05_bf(&s, P0, &SKITTISH_KAVU);
        assert_eq!(cards_05_has(&s, runner, Keyword::Haste), quiet);
        assert_eq!(
            cards_05_pt(&s, skittish),
            if quiet { (2, 2) } else { (1, 1) }
        );
    }
}

#[test]
fn kavu_scout_counts_basic_land_types_not_lands() {
    for (lands, power) in [
        (vec![], 0),
        (vec![MOUNTAIN, MOUNTAIN], 1),
        (vec![MOUNTAIN, FOREST, SHIVAN_OASIS, ISLAND], 3),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[KAVU_SCOUT])
            .battlefield(P0, &lands)
            .battlefield(P1, &[SWAMP])
            .build();
        let scout = cards_05_bf(&s, P0, &KAVU_SCOUT);
        assert_eq!(cards_05_pt(&s, scout), (power, 2));
    }
}

#[test]
fn lightning_dart_deals_four_to_white_or_blue() {
    for (card, damage) in [(GRIZZLY_BEARS, 1), (SAVANNAH_LIONS, 4), (TOWER_DRAKE, 4)] {
        let s = cards_05_pool(
            Scenario::new()
                .hand(P0, &[LIGHTNING_DART])
                .battlefield(P1, std::slice::from_ref(&card)),
            P0,
        )
        .build();
        let target = cards_05_bf(&s, P1, &card);
        let s = cards_05_cast(&s, &LIGHTNING_DART, vec![Target::Object(target)], false);
        assert_eq!(s.find_on_battlefield(P1, &card).is_none(), damage == 4);
        if damage == 1 {
            assert_eq!(s.object(target).unwrap().damage, 1);
        }
    }
}

#[test]
fn overload_destroys_artifacts_by_mana_value() {
    // Ornithopter costs {0}, Chromatic Sphere {1}, Planar Portal {6}; a
    // Juggernaut costs {4}.
    for (artifact, kick, destroyed) in [
        (ORNITHOPTER, false, true),
        (CHROMATIC_SPHERE, false, true),
        (JUGGERNAUT, false, false),
        (JUGGERNAUT, true, true),
        (PLANAR_PORTAL, true, false),
    ] {
        let s = cards_05_pool(
            Scenario::new()
                .hand(P0, &[OVERLOAD])
                .battlefield(P1, std::slice::from_ref(&artifact)),
            P0,
        )
        .build();
        let target = cards_05_bf(&s, P1, &artifact);
        let s = cards_05_cast(&s, &OVERLOAD, vec![Target::Object(target)], kick);
        assert_eq!(s.find_on_battlefield(P1, &artifact).is_none(), destroyed);
    }
}

#[test]
fn pouncing_kavu_kicked_enters_with_counters_and_haste() {
    for kick in [false, true] {
        let s = cards_05_pool(Scenario::new().hand(P0, &[POUNCING_KAVU]), P0).build();
        let s = cards_05_cast(&s, &POUNCING_KAVU, vec![], kick);
        let kavu = cards_05_bf(&s, P0, &POUNCING_KAVU);
        assert_eq!(cards_05_pt(&s, kavu), if kick { (3, 3) } else { (1, 1) });
        assert!(cards_05_has(&s, kavu, Keyword::FirstStrike));
        assert_eq!(cards_05_has(&s, kavu, Keyword::Haste), kick);
    }
}

#[test]
fn ruby_leech_taxes_only_your_red_spells() {
    for (red, ok) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[RUBY_LEECH])
            .hand(P0, &[GOBLIN_SPY])
            .mana(P0, ManaType::Red, red)
            .build();
        let cast = try_cast(&s, P0, &GOBLIN_SPY, vec![], Payment::from_pool());
        assert_eq!(cast.is_ok(), ok);
    }
    // Neither a green spell of yours nor the opponent's red spell.
    let s = Scenario::new()
        .battlefield(P1, &[RUBY_LEECH])
        .hand(P0, &[GOBLIN_SPY])
        .mana(P0, ManaType::Red, 1)
        .build();
    cast(&s, P0, &GOBLIN_SPY, vec![], Payment::from_pool());
}

#[test]
fn savage_offensive_grants_first_strike_and_kicked_pumps() {
    for kick in [false, true] {
        let s = cards_05_pool(
            Scenario::new()
                .hand(P0, &[SAVAGE_OFFENSIVE, SAVANNAH_LIONS])
                .battlefield(P0, &[GRIZZLY_BEARS])
                .battlefield(P1, &[HOODED_KAVU]),
            P0,
        )
        .build();
        let s = cards_05_cast(&s, &SAVAGE_OFFENSIVE, vec![], kick);
        let bears = cards_05_bf(&s, P0, &GRIZZLY_BEARS);
        assert!(cards_05_has(&s, bears, Keyword::FirstStrike));
        assert_eq!(cards_05_pt(&s, bears), if kick { (3, 3) } else { (2, 2) });
        let kavu = cards_05_bf(&s, P1, &HOODED_KAVU);
        assert!(!cards_05_has(&s, kavu, Keyword::FirstStrike));
        // A creature arriving afterwards gets nothing.
        let s = cards_05_cast(&s, &SAVANNAH_LIONS, vec![], false);
        let lions = cards_05_bf(&s, P0, &SAVANNAH_LIONS);
        assert!(!cards_05_has(&s, lions, Keyword::FirstStrike));
        assert_eq!(cards_05_pt(&s, lions), (2, 1));
    }
}

#[test]
fn scorching_lava_exiles_and_stops_regeneration_only_when_kicked() {
    for kick in [false, true] {
        let s = cards_05_pool(
            Scenario::new()
                .hand(P0, &[SCORCHING_LAVA])
                .battlefield(P1, &[GRIZZLY_BEARS]),
            P0,
        )
        .build();
        let bears = cards_05_bf(&s, P1, &GRIZZLY_BEARS);
        let s = cards_05_cast(&s, &SCORCHING_LAVA, vec![Target::Object(bears)], kick);
        assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
        assert_eq!(s.exile.len(), usize::from(kick));
        assert_eq!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(), !kick);
    }
    let s = cards_05_pool(Scenario::new().hand(P0, &[SCORCHING_LAVA]), P0).build();
    let s = cards_05_cast(&s, &SCORCHING_LAVA, vec![Target::Player(P1)], true);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn searing_rays_counts_each_players_creatures_of_the_chosen_color() {
    let s = cards_05_pool(
        Scenario::new()
            .hand(P0, &[SEARING_RAYS])
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, SAVANNAH_LIONS]),
        P0,
    )
    .build();
    let s = cards_05_cast(&s, &SEARING_RAYS, vec![], false);
    assert!(s.pending.is_some());
    // WUBRG: green is last, white first.
    let green = option(&s, P0, 4);
    assert_eq!((green.player(P0).life, green.player(P1).life), (19, 18));
    let white = option(&s, P0, 0);
    assert_eq!((white.player(P0).life, white.player(P1).life), (19, 19));
    let blue = option(&s, P0, 1);
    assert_eq!((blue.player(P0).life, blue.player(P1).life), (20, 20));
}

#[test]
fn shivan_emissary_destroys_a_nonblack_creature_only_if_kicked() {
    for kick in [false, true] {
        let s = cards_05_pool(
            Scenario::new()
                .hand(P0, &[SHIVAN_EMISSARY])
                .battlefield(P1, &[GRIZZLY_BEARS]),
            P0,
        )
        .build();
        let s = cards_05_cast(&s, &SHIVAN_EMISSARY, vec![], kick);
        let bears = cards_05_bf(&s, P1, &GRIZZLY_BEARS);
        if kick {
            // The Emissary itself is a nonblack creature too.
            let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
            let s = resolve_top(&s);
            assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
        } else {
            assert!(s.pending.is_none() && s.stack.is_empty());
        }
    }
}

#[test]
fn shivan_harvest_sacrifices_a_creature_to_destroy_a_nonbasic_land() {
    let s = cards_05_pool(
        Scenario::new()
            .battlefield(P0, &[SHIVAN_HARVEST, GRIZZLY_BEARS])
            .battlefield(P1, &[SHIVAN_OASIS, FOREST]),
        P0,
    )
    .build();
    let harvest = cards_05_bf(&s, P0, &SHIVAN_HARVEST);
    let bears = cards_05_bf(&s, P0, &GRIZZLY_BEARS);
    let oasis = cards_05_bf(&s, P1, &SHIVAN_OASIS);
    let forest = cards_05_bf(&s, P1, &FOREST);
    let pay = |sacrificed| Payment {
        additional: vec![AdditionalCost::Sacrifice(sacrificed)],
        ..Payment::from_pool()
    };
    let index = ability_index(&s, harvest, "nonbasic");
    let basic = activate(
        &s,
        P0,
        harvest,
        index,
        vec![Target::Object(forest)],
        pay(bears),
    );
    assert!(basic.is_err());
    let s = activate(
        &s,
        P0,
        harvest,
        index,
        vec![Target::Object(oasis)],
        pay(bears),
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SHIVAN_OASIS).is_none());
}

#[test]
fn slimy_kavu_makes_a_land_a_swamp_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIMY_KAVU])
        .battlefield(P1, &[FOREST])
        .unknown_library(P1, 3)
        .build();
    let kavu = cards_05_bf(&s, P0, &SLIMY_KAVU);
    let forest = cards_05_bf(&s, P1, &FOREST);
    let s = cards_05_activate(&s, kavu, "Swamp", vec![Target::Object(forest)]);
    assert!(s.characteristics(forest).unwrap().has_subtype("Swamp"));
    assert!(!s.characteristics(forest).unwrap().has_subtype("Forest"));
    let later = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(later.characteristics(forest).unwrap().has_subtype("Forest"));
}

#[test]
fn tectonic_instability_taps_the_lands_of_whoever_got_one() {
    let s = Scenario::new()
        .battlefield(P0, &[TECTONIC_INSTABILITY, MOUNTAIN, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[ISLAND])
        .build();
    let s = resolve_top(&play_land(&s, P0, &ISLAND));
    for land in [MOUNTAIN, ISLAND] {
        assert!(s.object(cards_05_bf(&s, P0, &land)).unwrap().tapped);
    }
    assert!(
        !s.object(cards_05_bf(&s, P0, &GRIZZLY_BEARS))
            .unwrap()
            .tapped
    );
    assert!(!s.object(cards_05_bf(&s, P1, &FOREST)).unwrap().tapped);

    // The opponent's land taps the opponent's lands.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TECTONIC_INSTABILITY, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[ISLAND])
        .build();
    let s = resolve_top(&play_land(&s, P1, &ISLAND));
    assert!(s.object(cards_05_bf(&s, P1, &FOREST)).unwrap().tapped);
    assert!(!s.object(cards_05_bf(&s, P0, &MOUNTAIN)).unwrap().tapped);
}

#[test]
fn thunderscape_apprentice_drains_and_pumps() {
    let s = cards_05_pool(
        Scenario::new().battlefield(P0, &[THUNDERSCAPE_APPRENTICE, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let apprentice = cards_05_bf(&s, P0, &THUNDERSCAPE_APPRENTICE);
    let bears = cards_05_bf(&s, P0, &GRIZZLY_BEARS);
    let drained = cards_05_activate(&s, apprentice, "loses 1", vec![Target::Player(P1)]);
    assert_eq!(drained.player(P1).life, 19);
    // It's tapped now.
    assert!(
        cards_05_try_activate(&drained, apprentice, "+1/+1", vec![Target::Object(bears)]).is_err()
    );
    let pumped = cards_05_activate(&s, apprentice, "+1/+1", vec![Target::Object(bears)]);
    assert_eq!(cards_05_pt(&pumped, bears), (3, 3));
}

#[test]
fn thunderscape_master_drains_two_or_pumps_your_team() {
    let s = cards_05_pool(
        Scenario::new()
            .battlefield(P0, &[THUNDERSCAPE_MASTER, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let master = cards_05_bf(&s, P0, &THUNDERSCAPE_MASTER);
    let drained = cards_05_activate(&s, master, "loses 2", vec![Target::Player(P1)]);
    assert_eq!((drained.player(P0).life, drained.player(P1).life), (22, 18));
    let pumped = cards_05_activate(&s, master, "+2/+2", vec![]);
    assert_eq!(cards_05_pt(&pumped, master), (4, 4));
    assert_eq!(
        cards_05_pt(&pumped, cards_05_bf(&pumped, P0, &GRIZZLY_BEARS)),
        (4, 4)
    );
    assert_eq!(
        cards_05_pt(&pumped, cards_05_bf(&pumped, P1, &GRIZZLY_BEARS)),
        (2, 2)
    );
}

#[test]
fn turf_wound_stops_land_plays_this_turn_and_draws() {
    let s = cards_05_pool(
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[TURF_WOUND])
            .hand(P1, &[FOREST])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cards_05_cast(&s, &TURF_WOUND, vec![Target::Player(P1)], false);
    assert_eq!(s.player(P0).hand.len(), 1);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let play = GameAction::play_land(P1, forest).build();
    assert!(apply(&s, play, &ApplyFlags::NONE).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number > 1 && s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    play_land(&s, P1, &FOREST);
}

#[test]
fn urzas_rage_deals_three_or_ten_and_cant_be_countered() {
    for (kick, life) in [(false, 17), (true, 10)] {
        let s = cards_05_pool(Scenario::new().hand(P0, &[URZAS_RAGE]), P0);
        let s = cards_05_pool(s.hand(P1, &[COUNTERSPELL]), P1).build();
        let pay = if kick {
            cards_05_kick()
        } else {
            Payment::from_pool()
        };
        let s = cast(&s, P0, &URZAS_RAGE, vec![Target::Player(P1)], pay);
        let rage = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &COUNTERSPELL,
            vec![Target::Object(rage)],
            Payment::from_pool(),
        );
        let s = resolve_stack(&s);
        assert_eq!(s.player(P1).life, life);
    }
}

#[test]
fn urzas_rage_kicked_damage_cant_be_prevented() {
    for (kick, survives) in [(false, true), (true, false)] {
        let s = cards_05_pool(Scenario::new().hand(P0, &[URZAS_RAGE]), P0);
        let s = cards_05_pool(s.hand(P1, &[BANDAGE]).battlefield(P1, &[GRIZZLY_BEARS]), P1)
            .unknown_library(P1, 3)
            .life(P1, 10)
            .build();
        let pay = if kick {
            cards_05_kick()
        } else {
            Payment::from_pool()
        };
        let s = cast(&s, P0, &URZAS_RAGE, vec![Target::Player(P1)], pay);
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &BANDAGE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = resolve_stack(&s);
        // 3 less 1 prevented leaves 8; 10 unpreventable is lethal.
        assert_eq!(s.player(P1).life > 0, survives);
        if survives {
            assert_eq!(s.player(P1).life, 8);
        }
    }
}

#[test]
fn viashino_grappler_gains_trample_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_GRAPPLER])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, &VIASHINO_GRAPPLER).unwrap();
    assert!(!s.has_keyword(id, Keyword::Trample));
    let index = ability_index(&s, id, "trample");
    let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(id, Keyword::Trample));
}

#[test]
fn zap_deals_one_damage_to_any_target_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[ZAP])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 1)
        .build();
    let after = resolve_top(&cast(
        &s,
        P0,
        &ZAP,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(after.player(P1).life, 19);
    assert_eq!(after.player(P0).hand.len(), 1);
}

#[test]
fn zap_on_a_creature_that_is_gone_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ZAP])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &ZAP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 0, "608.2b: nothing happens");
}

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn halam_djinn_shrinks_while_its_color_is_most_common_or_tied() {
    let size = |own: usize, other: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[HALAM_DJINN, FOREST])
            .battlefield(P1, &vec![HILL_GIANT; own])
            .battlefield(P1, &vec![GRIZZLY_BEARS; other])
            .build();
        let djinn = colours_on(&s, P0, &HALAM_DJINN);
        (s.power(djinn).unwrap(), s.toughness(djinn).unwrap())
    };
    assert_eq!(size(0, 0), (4, 3), "itself counts");
    assert_eq!(size(0, 1), (4, 3), "tied");
    assert_eq!(size(0, 2), (6, 5));
    assert_eq!(size(1, 2), (4, 3));
}

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

/// Runs the game until an effect asks for a choice.
fn choices_asked(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    })
}

// ----- Stand or Fall -----

/// The defending player chooses the pile whose creatures can block.
#[test]
fn stand_or_fall_lets_only_the_chosen_pile_block() {
    let s = Scenario::new()
        .battlefield(P0, &[STAND_OR_FALL, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, GIANT_SPIDER])
        .build();
    let (bears, spider) = (
        choices_on(&s, P1, &GRIZZLY_BEARS),
        choices_on(&s, P1, &GIANT_SPIDER),
    );
    let giant = choices_on(&s, P0, &HILL_GIANT);
    let s = choose(&choices_asked(&s), P0, vec![bears]);
    let s = option(&s, P1, 1);
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(spider, giant)]).is_ok());
}

// ----- Bend or Break -----

/// Each player separates their nontoken lands before any pile is chosen; the
/// opponent of each chooses which pile is destroyed, and the other is
/// tapped. An indestructible land in a chosen pile stays, untapped.
#[test]
fn bend_or_break_destroys_one_pile_and_taps_the_other() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}")
        .hand(P0, &[BEND_OR_BREAK])
        .battlefield(P0, &[FOREST, DARKSTEEL_CITADEL, ISLAND])
        .battlefield(P1, &[SWAMP, MOUNTAIN, GRIZZLY_BEARS])
        .build();
    let on = |p, c: &OracleId| choices_on(&s, p, c);
    let (forest, citadel, island) = (on(P0, &FOREST), on(P0, &DARKSTEEL_CITADEL), on(P0, &ISLAND));
    let (swamp, mountain) = (on(P1, &SWAMP), on(P1, &MOUNTAIN));
    let s = choices_cast(&s, &BEND_OR_BREAK, vec![]);
    let s = choose(&s, P0, vec![forest, citadel]);
    let s = choose(&s, P1, vec![swamp]);
    // P0 chooses between P1's piles, P1 between P0's.
    let s = option(&s, P0, 1);
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());
    assert!(!s.battlefield.contains(&forest) && !s.battlefield.contains(&mountain));
    let tapped = |id| s.object(id).unwrap().tapped;
    assert!(tapped(island) && tapped(swamp));
    assert!(!tapped(citadel));
}

// ----- Mages' Contest -----

/// P0 opens with 1; each player may top the high bid until it stands. The
/// spell is countered only if P0 has it.
#[test]
fn mages_contest_counters_the_spell_for_the_high_bidder() {
    let s = pool_for(Scenario::new(), P0, "{1}{R}{R}")
        .active_player(P1)
        .hand(P0, &[MAGES_CONTEST])
        .hand(P1, &[ORNITHOPTER])
        .build();
    let s = cast(&s, P1, &ORNITHOPTER, vec![], Payment::default());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = choices_cast(&s, &MAGES_CONTEST, vec![Target::Object(spell)]);
    let stands = option(&s, P1, 0);
    assert_eq!(stands.player(P0).life, 19);
    assert!(stands.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    let s = option(&s, P1, 4);
    let won = option(&option(&s, P0, 6), P1, 0);
    assert_eq!((won.player(P0).life, won.player(P1).life), (14, 20));
    assert!(won.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    let lost = option(&s, P0, 0);
    assert_eq!((lost.player(P0).life, lost.player(P1).life), (20, 16));
    assert_eq!(lost.stack.len(), 1, "not countered");
}

/// Against your own spell, you're the only bidder.
#[test]
fn mages_contest_with_your_own_spell() {
    let s = pool_for(Scenario::new(), P0, "{1}{R}{R}")
        .hand(P0, &[MAGES_CONTEST, ORNITHOPTER])
        .build();
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::default());
    let spell = spell_at(&s, 0);
    let s = choices_cast(&s, &MAGES_CONTEST, vec![Target::Object(spell)]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn after_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::EndOfCombat)
}

#[test]
fn callous_giant_shrugs_off_small_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[CALLOUS_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, FLAME_JAVELIN])
        .mana(P0, ManaType::Red, 10)
        .build();
    let giant = Target::Object(on_battlefield(&s, P1, &CALLOUS_GIANT));
    let zap = |s: &GameState, card: OracleId| {
        resolve_stack(&cast(s, P0, &card, vec![giant], Payment::from_pool()))
    };
    let s = zap(&s, LIGHTNING_BOLT);
    assert_eq!(
        s.object(on_battlefield(&s, P1, &CALLOUS_GIANT))
            .unwrap()
            .damage,
        0
    );
    let s = zap(&s, FLAME_JAVELIN);
    assert!(s.find_in_graveyard(P1, &CALLOUS_GIANT).is_some());
}

#[test]
fn scarred_puma_needs_a_black_or_green_companion() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCARRED_PUMA, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let [puma, bears, giant] =
        [SCARRED_PUMA, GRIZZLY_BEARS, HILL_GIANT].map(|c| on_battlefield(&s, P0, &c));
    let ok = |attackers: &[ObjectId]| {
        let attackers = attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect();
        apply(
            &s,
            GameAction::declare_attackers(P0, attackers).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!ok(&[puma]));
    assert!(!ok(&[puma, giant]));
    assert!(ok(&[puma, bears]));
    assert!(ok(&[giant]));
}

#[test]
fn loafing_giant_deals_no_combat_damage_after_milling_a_land() {
    let life = |top: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LOAFING_GIANT])
            .library(P0, &[top])
            .build();
        let giant = on_battlefield(&s, P0, &LOAFING_GIANT);
        let s = after_combat(&attack(&s, P0, &[giant], P1));
        assert_eq!(s.player(P0).graveyard.len(), 1);
        s.player(P1).life
    };
    assert_eq!(life(FOREST), 20);
    assert_eq!(life(GRIZZLY_BEARS), 16);
}

#[test]
fn loafing_giant_blocking_mills_too() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LOAFING_GIANT])
        .library(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let giant = on_battlefield(&s, P0, &LOAFING_GIANT);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let s = to_blockers(&attack(&s, P1, &[bears], P0));
    let s = after_combat(&block(&s, P0, giant, bears));
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Rule 701.17d: when a replacement effect has more cards milled, a land
/// among any of them counts.
#[test]
fn loafing_giant_notices_a_land_milled_second() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LOAFING_GIANT])
        .battlefield(P1, &[BRUVAC_THE_GRANDILOQUENT])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let giant = on_battlefield(&s, P0, &LOAFING_GIANT);
    let s = after_combat(&attack(&s, P0, &[giant], P1));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P1).life, 20);
}

/// With no creatures to separate, the chosen pile is empty: a creature that
/// arrives later this turn can't block, even once Stand or Fall is gone.
#[test]
fn stand_or_fall_stops_a_creature_that_arrives_after_the_piles() {
    let s = Scenario::new()
        .battlefield(P0, &[STAND_OR_FALL, HILL_GIANT])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[BRIARPACK_ALPHA])
        .build();
    let giant = choices_on(&s, P0, &HILL_GIANT);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &BRIARPACK_ALPHA,
        vec![],
        Payment::tap(&forests),
    ));
    let s = choose_targets(&s, P1, vec![Target::Object(giant)]);
    let s = to_declare_blockers(&resolve_top(&s));
    let alpha = choices_on(&s, P1, &BRIARPACK_ALPHA);
    assert!(try_declare_blocks(&s, P1, &[(alpha, giant)]).is_err());
}

/// Ruling: the black or green creature is another one, whatever color the
/// Puma has become.
#[test]
fn scarred_puma_doesnt_count_itself() {
    let s = pool_for(Scenario::new(), P0, "{G}")
        .hand(P0, &[LIFELACE])
        .battlefield(P0, &[SCARRED_PUMA])
        .build();
    let puma = on_battlefield(&s, P0, &SCARRED_PUMA);
    let s = choices_cast(&s, &LIFELACE, vec![Target::Object(puma)]);
    assert_eq!(s.characteristics(puma).unwrap().colors, vec![Color::Green]);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[puma], P1).is_err());
}

/// Ruling: a permanent entering as a copy of a kicked one isn't kicked.
#[test]
fn pouncing_kavu_copied_by_clone_isnt_kicked() {
    let s = cards_05_pool(cards_05_pool(Scenario::new(), P0), P0)
        .hand(P0, &[POUNCING_KAVU, CLONE])
        .build();
    let s = cards_05_cast(&s, &POUNCING_KAVU, vec![], true);
    let kavu = cards_05_bf(&s, P0, &POUNCING_KAVU);
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![kavu]);
    let clone = s.permanents().map(|o| o.id).find(|id| *id != kavu).unwrap();
    assert_eq!(cards_05_pt(&s, clone), (1, 1));
    assert!(!cards_05_has(&s, clone, Keyword::Haste));
}
