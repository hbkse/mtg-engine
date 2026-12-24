//! Behaviour tests for the red Planeshift (PLS) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

// ----- Goblin Game -----

fn choices_game(life: [i32; 2], items: [usize; 2]) -> [i32; 2] {
    let s = pool_for(Scenario::new(), P0, "{5}{R}{R}")
        .hand(P0, &[GOBLIN_GAME])
        .battlefield(P0, &[PLATINUM_ANGEL])
        .life(P0, life[0])
        .life(P1, life[1])
        .build();
    let s = choices_cast(&s, &GOBLIN_GAME, vec![]);
    let s = option(&s, P0, items[0]);
    let s = option(&s, P1, items[1]);
    [s.player(P0).life, s.player(P1).life]
}

/// Each player loses as much life as they revealed items; whoever revealed
/// the fewest then loses half of what's left, rounded up, both if tied; a
/// negative total stays as it is (ruling).
#[test]
fn goblin_game_halves_the_life_of_whoever_hid_the_fewest() {
    assert_eq!(choices_game([20, 20], [3, 5]), [8, 15]);
    assert_eq!(choices_game([20, 20], [5, 3]), [15, 8]);
    assert_eq!(choices_game([20, 20], [2, 2]), [9, 9]);
    assert_eq!(choices_game([3, 20], [5, 6]), [-2, 14]);
}

fn cards_12_red_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_12_red_activate(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let index = ability_index(s, source, fragment);
    activate(s, P0, source, index, targets, Payment::from_pool())
}

fn cards_12_red_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

#[test]
fn caldera_kavu_pumps_and_changes_colour() {
    let s = Scenario::new()
        .battlefield(P0, &[CALDERA_KAVU])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let kavu = cards_12_red_bf(&s, P0, &CALDERA_KAVU);
    let s = resolve_top(&cards_12_red_activate(&s, kavu, "+1/+1", vec![]).unwrap());
    assert_eq!(cards_12_red_pt(&s, kavu), (3, 3));
    let s = resolve_top(&cards_12_red_activate(&s, kavu, "color", vec![]).unwrap());
    // The colour is chosen on resolution.
    let s = option(&s, P0, 1);
    assert_eq!(s.characteristics(kavu).unwrap().colors, vec![Color::Blue]);
}

#[test]
fn deadapult_sacrifices_a_zombie_only() {
    let s = Scenario::new()
        .battlefield(P0, &[DEADAPULT, NIGHTSCAPE_FAMILIAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let apult = cards_12_red_bf(&s, P0, &DEADAPULT);
    let zombie = cards_12_red_bf(&s, P0, &NIGHTSCAPE_FAMILIAR);
    let bears = cards_12_red_bf(&s, P0, &GRIZZLY_BEARS);
    let go = |victim| {
        activate(
            &s,
            P0,
            apult,
            ability_index(&s, apult, "Zombie"),
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(victim)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(go(bears).is_err());
    let after = resolve_top(&go(zombie).unwrap());
    assert_eq!(after.player(P1).life, 18);
    assert!(after.find_in_graveyard(P0, &NIGHTSCAPE_FAMILIAR).is_some());
}

#[test]
fn flametongue_kavu_deals_four_on_entering() {
    let cast_kavu = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P1, theirs)
            .hand(P0, &[FLAMETONGUE_KAVU])
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = cast(&s, P0, &FLAMETONGUE_KAVU, vec![], Payment::from_pool());
        resolve_stack(&resolve_top(&s))
    };
    // Alone, it has to target itself.
    let s = cast_kavu(&[]);
    let kavu = cards_12_red_bf(&s, P0, &FLAMETONGUE_KAVU);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(kavu)]));
    assert!(s.find_in_graveyard(P0, &FLAMETONGUE_KAVU).is_some());
    let s = cast_kavu(&[CRAW_WURM]);
    let wurm = cards_12_red_bf(&s, P1, &CRAW_WURM);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(wurm)]));
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
    assert!(s.find_on_battlefield(P0, &FLAMETONGUE_KAVU).is_some());
}

#[test]
fn implode_destroys_a_land_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[IMPLODE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let forest = cards_12_red_bf(&s, P1, &FOREST);
    let bears = cards_12_red_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &IMPLODE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPLODE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn insolence_damages_the_controller_of_the_tapped_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[LLANOWAR_ELVES])
        .attached(P0, &INSOLENCE, P1, &LLANOWAR_ELVES)
        .build();
    let elves = cards_12_red_bf(&s, P1, &LLANOWAR_ELVES);
    let mana = s
        .characteristics(elves)
        .unwrap()
        .abilities
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let s = activate(&s, P1, elves, mana, vec![], Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

#[test]
fn insolence_ignores_an_already_tapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[INSOLENCE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = cards_12_red_bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &INSOLENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn kavu_recluse_turns_a_land_into_a_forest_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KAVU_RECLUSE])
        .battlefield(P1, &[ISLAND])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let recluse = cards_12_red_bf(&s, P0, &KAVU_RECLUSE);
    let island = cards_12_red_bf(&s, P1, &ISLAND);
    let s = resolve_top(
        &cards_12_red_activate(&s, recluse, "Forest", vec![Target::Object(island)]).unwrap(),
    );
    let chars = s.characteristics(island).unwrap();
    assert!(chars.has_subtype("Forest") && !chars.has_subtype("Island"));
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(s.characteristics(island).unwrap().has_subtype("Island"));
}

#[test]
fn keldon_mantle_regenerates_pumps_and_gives_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &KELDON_MANTLE, P0, &GRIZZLY_BEARS)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let mantle = cards_12_red_bf(&s, P0, &KELDON_MANTLE);
    let bears = cards_12_red_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cards_12_red_activate(&s, mantle, "+1/+0", vec![]).unwrap());
    assert_eq!(cards_12_red_pt(&s, bears), (3, 2));
    let s = resolve_top(&cards_12_red_activate(&s, mantle, "trample", vec![]).unwrap());
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = resolve_top(&cards_12_red_activate(&s, mantle, "Regenerate", vec![]).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn magma_burst_kicked_hits_two_different_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MAGMA_BURST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let forest = cards_12_red_bf(&s, P0, &FOREST);
    let island = cards_12_red_bf(&s, P0, &ISLAND);
    let giant = cards_12_red_bf(&s, P1, &HILL_GIANT);
    let kick = |lands: &[ObjectId]| Payment {
        additional: std::iter::once(AdditionalCost::Kicker { times: 1 })
            .chain(lands.iter().map(|l| AdditionalCost::Sacrifice(*l)))
            .collect(),
        ..Payment::from_pool()
    };
    let go = |targets: Vec<Target>, payment| try_cast(&s, P0, &MAGMA_BURST, targets, payment);
    let both = || vec![Target::Object(giant), Target::Player(P1)];
    // One land isn't enough, and the two targets must differ.
    assert!(go(both(), kick(&[forest])).is_err());
    assert!(
        go(
            vec![Target::Player(P1), Target::Player(P1)],
            kick(&[forest, island])
        )
        .is_err()
    );
    // Unkicked, there's no second target.
    assert!(go(both(), Payment::from_pool()).is_err());
    let plain = resolve_top(&go(vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(plain.player(P1).life, 17);
    let kicked = resolve_top(&go(both(), kick(&[forest, island])).unwrap());
    assert_eq!(kicked.player(P1).life, 17);
    assert!(kicked.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(kicked.find_in_graveyard(P0, &FOREST).is_some());
    assert!(kicked.find_in_graveyard(P0, &ISLAND).is_some());
}

#[test]
fn mire_kavu_is_bigger_with_your_own_swamp() {
    let size = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MIRE_KAVU])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        cards_12_red_pt(&s, cards_12_red_bf(&s, P0, &MIRE_KAVU))
    };
    assert_eq!(size(&[SWAMP], &[]), (4, 3));
    assert_eq!(size(&[FOREST], &[SWAMP]), (3, 2));
}

#[test]
fn mogg_jailer_cant_attack_past_a_small_untapped_creature() {
    let can_attack = |theirs: &[OracleId], tapped: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MOGG_JAILER])
            .battlefield(P1, theirs)
            .battlefield_tapped(P1, tapped)
            .build();
        let jailer = cards_12_red_bf(&s, P0, &MOGG_JAILER);
        try_declare_attack(&s, P0, &[jailer], P1).is_ok()
    };
    assert!(can_attack(&[], &[]));
    assert!(!can_attack(&[GRIZZLY_BEARS], &[]));
    assert!(can_attack(&[HILL_GIANT], &[]));
    assert!(can_attack(&[HILL_GIANT], &[GRIZZLY_BEARS]));
}

fn cards_12_red_fury(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[PLANESWALKERS_FURY])
        .hand(P1, hand)
        .mana(P0, ManaType::Red, 4)
        .build();
    let fury = cards_12_red_bf(&s, P0, &PLANESWALKERS_FURY);
    resolve_top(&cards_12_red_activate(&s, fury, "reveals", vec![Target::Player(P1)]).unwrap())
}

#[test]
fn planeswalkers_fury_deals_the_revealed_mana_value() {
    assert_eq!(cards_12_red_fury(&[HILL_GIANT]).player(P1).life, 16);
    assert_eq!(cards_12_red_fury(&[]).player(P1).life, 20);
}

#[test]
fn planeswalkers_fury_is_sorcery_speed_and_targets_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[PLANESWALKERS_FURY])
        .mana(P0, ManaType::Red, 4)
        .active_player(P1)
        .build();
    let fury = cards_12_red_bf(&s, P0, &PLANESWALKERS_FURY);
    let s = act(&s, GameAction::pass(P1));
    assert!(cards_12_red_activate(&s, fury, "reveals", vec![Target::Player(P1)]).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[PLANESWALKERS_FURY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let fury = cards_12_red_bf(&s, P0, &PLANESWALKERS_FURY);
    assert!(cards_12_red_activate(&s, fury, "reveals", vec![Target::Player(P0)]).is_err());
}

#[test]
fn singe_damages_and_turns_black_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SINGE])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = cards_12_red_bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SINGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::Black]);
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::Green]);
}

#[test]
fn slingshot_goblin_hits_only_blue_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SLINGSHOT_GOBLIN])
        .battlefield(P1, &[MERFOLK_OF_THE_PEARL_TRIDENT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goblin = cards_12_red_bf(&s, P0, &SLINGSHOT_GOBLIN);
    let merfolk = cards_12_red_bf(&s, P1, &MERFOLK_OF_THE_PEARL_TRIDENT);
    let bears = cards_12_red_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(cards_12_red_activate(&s, goblin, "blue", vec![Target::Object(bears)]).is_err());
    let s = resolve_top(
        &cards_12_red_activate(&s, goblin, "blue", vec![Target::Object(merfolk)]).unwrap(),
    );
    assert!(s.object(merfolk).is_none());
    assert!(s.object(goblin).unwrap().tapped);
}

#[test]
fn strafe_cant_target_a_red_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[STRAFE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = cards_12_red_bf(&s, P1, &HILL_GIANT);
    let bears = cards_12_red_bf(&s, P1, &GRIZZLY_BEARS);
    let go = |t| {
        try_cast(
            &s,
            P0,
            &STRAFE,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(go(giant).is_err());
    let after = resolve_top(&go(bears).unwrap());
    assert!(after.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn tahngarth_and_the_target_hit_each_other() {
    let s = Scenario::new()
        .battlefield(P0, &[TAHNGARTH_TALRUUM_HERO])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let tahngarth = cards_12_red_bf(&s, P0, &TAHNGARTH_TALRUUM_HERO);
    let giant = cards_12_red_bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(tahngarth, Keyword::Vigilance));
    let s = resolve_top(
        &cards_12_red_activate(&s, tahngarth, "power", vec![Target::Object(giant)]).unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.object(tahngarth).unwrap().damage, 3);
    assert!(s.object(tahngarth).unwrap().tapped);
}

/// Casts Thunderscape Battlemage with `kickers` paid and resolves it and its
/// abilities, the discard aimed at player 1 and the other at Deadapult.
fn cards_12_red_battlemage(kickers: &[usize]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DEADAPULT])
        .hand(P0, &[THUNDERSCAPE_BATTLEMAGE])
        .hand(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let payment = Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    };
    let apult = cards_12_red_bf(&s, P0, &DEADAPULT);
    let mut s = resolve_top(&cast(&s, P0, &THUNDERSCAPE_BATTLEMAGE, vec![], payment));
    while let Some(Decision::TriggerTargets { specs, .. }) = &s.pending {
        let target = if matches!(specs[0].filter, TargetFilter::Player(_)) {
            Target::Player(P1)
        } else {
            Target::Object(apult)
        };
        s = choose_targets(&s, P0, vec![target]);
    }
    let mut s = resolve_stack(&s);
    while matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let hand = s.player(P1).hand.iter().take(2).copied().collect();
        s = resolve_stack(&choose(&s, P1, hand));
    }
    s
}

#[test]
fn thunderscape_battlemage_each_kicker_has_its_own_ability() {
    for (kickers, hand, destroyed) in [
        (&[][..], 3, false),
        (&[0][..], 1, false),
        (&[1][..], 3, true),
        (&[0, 1][..], 1, true),
    ] {
        let s = cards_12_red_battlemage(kickers);
        assert_eq!(s.player(P1).hand.len(), hand, "{kickers:?}");
        assert_eq!(
            s.find_in_graveyard(P0, &DEADAPULT).is_some(),
            destroyed,
            "{kickers:?}"
        );
    }
}

#[test]
fn thunderscape_familiar_reduces_black_and_green_spells_once_each() {
    let can_cast = |board: &[OracleId], card: &OracleId, mana: &str, targets: Vec<Target>| {
        let s = pool_for(Scenario::new().battlefield(P0, board), P0, mana)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, std::slice::from_ref(card))
            .build();
        try_cast(&s, P0, card, targets, Payment::from_pool()).is_ok()
    };
    let one = [THUNDERSCAPE_FAMILIAR];
    let two = [THUNDERSCAPE_FAMILIAR, THUNDERSCAPE_FAMILIAR];
    assert!(!can_cast(&[], &GRIZZLY_BEARS, "{G}", vec![]));
    assert!(can_cast(&one, &GRIZZLY_BEARS, "{G}", vec![]));
    // Never touches coloured mana.
    assert!(!can_cast(&two, &GRIZZLY_BEARS, "{2}", vec![]));
    assert!(can_cast(&two, &CRAW_WURM, "{G}{G}{G}{G}", vec![]));
    assert!(!can_cast(&one, &HILL_GIANT, "{2}{R}", vec![]));
}
