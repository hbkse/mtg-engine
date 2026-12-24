//! Behaviour tests for the green Kaldheim (KHM) cards, each checked against
//! its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

/// Foretells `card` from P0's hand for {2} and moves to P0's next turn.
fn foretold_next_turn(s: &GameState, card: &OracleId, pay: &[ObjectId]) -> (GameState, ObjectId) {
    let hand_card = s.find_in_hand(P0, card).unwrap();
    let s = act(
        s,
        GameAction::Foretell {
            player: P0,
            card: hand_card,
            payment: Payment::tap(pay),
        },
    );
    let id = exiled(&s, card);
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    (g.s, id)
}

fn foretell_payment(lands: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(lands)
    }
}

/// Mammoth Growth: "Target creature gets +4/+4 until end of turn. Foretell {G}"
#[test]
fn mammoth_growth_gives_plus_four_plus_four() {
    let s = Scenario::new()
        .hand(P0, &[MAMMOTH_GROWTH])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAMMOTH_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(6), Some(6)));
}

#[test]
fn mammoth_growth_is_foretold_for_one_green() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MAMMOTH_GROWTH])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let (s, spell) = foretold_next_turn(&s, &MAMMOTH_GROWTH, &lands[..2]);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(cub)],
            foretell_payment(&lands[2..]),
        )
        .unwrap(),
    );
    assert_eq!(s.power(cub), Some(6));
}

/// Masked Vandal: "Changeling. When this creature enters, you may exile a
/// creature card from your graveyard. If you do, exile target artifact or
/// enchantment an opponent controls."
#[test]
fn masked_vandal_exiles_a_creature_card_to_exile_an_artifact_or_enchantment() {
    for pay in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[MASKED_VANDAL])
            .graveyard(P0, &[BEAR_CUB])
            .battlefield(P1, &[SOL_RING, SERRA_ANGEL])
            .mana(P0, ManaType::Green, 2)
            .build();
        let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(&s, P0, &MASKED_VANDAL, vec![], Payment::from_pool()));
        assert!(
            refused_targets(&s, vec![Target::Object(angel)]),
            "artifact or enchantment"
        );
        let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
        let s = resolve_top(&s);
        let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
        let s = choose(&s, P0, if pay { vec![cub] } else { vec![] });
        assert_eq!(s.find_on_battlefield(P1, &SOL_RING).is_none(), pay);
        assert_eq!(s.find_in_graveyard(P0, &BEAR_CUB).is_none(), pay);
    }
}

#[test]
fn masked_vandal_does_nothing_without_a_creature_card_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[MASKED_VANDAL])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(&s, P0, &MASKED_VANDAL, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Path to the World Tree.
#[test]
fn path_to_the_world_tree_fetches_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[PATH_TO_THE_WORLD_TREE])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATH_TO_THE_WORLD_TREE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(hand_has(&s, P0, &FOREST));
}

#[test]
fn path_to_the_world_tree_sacrifices_for_the_five_color_payoff() {
    let s = Scenario::new()
        .battlefield(P0, &[PATH_TO_THE_WORLD_TREE])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let path = s.find_on_battlefield(P0, &PATH_TO_THE_WORLD_TREE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, path, "You gain 2 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            path,
            index,
            vec![Target::Player(P1), Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P0, &PATH_TO_THE_WORLD_TREE).is_none());
    let bear = s.find_on_battlefield_named(P0, "Bear Token").unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(2)));
}

/// Ravenous Lindwurm: "When this creature enters, you gain 4 life."
#[test]
fn ravenous_lindwurm_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[RAVENOUS_LINDWURM])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_LINDWURM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Realmwalker.
#[test]
fn realmwalker_casts_creatures_of_the_chosen_type_from_the_top_of_your_library() {
    let s = Scenario::new()
        .hand(P0, &[REALMWALKER])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &REALMWALKER, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Bear");
    let walker = s.find_on_battlefield(P0, &REALMWALKER).unwrap();
    assert!(s.has_keyword(walker, Keyword::Changeling));
    let cub = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // The Angel is now on top: not a Bear.
    let angel = s.player(P0).library[0];
    assert!(cast_from(&s, P0, angel, vec![], Payment::from_pool()).is_err());
}

/// Rootless Yew.
#[test]
fn rootless_yew_fetches_a_big_creature_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[DAY_OF_JUDGMENT])
        .battlefield(P0, &[ROOTLESS_YEW])
        .library(P0, &[SERRA_ANGEL, RAVENOUS_LINDWURM, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAY_OF_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "only the 6/6");
    let s = choose(&s, P0, candidates);
    assert!(hand_has(&s, P0, &RAVENOUS_LINDWURM));
}

/// Roots of Wisdom.
#[test]
fn roots_of_wisdom_returns_a_land_or_elf_after_milling() {
    let s = Scenario::new()
        .hand(P0, &[ROOTS_OF_WISDOM])
        .graveyard(P0, &[ELVISH_MYSTIC, BEAR_CUB])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOTS_OF_WISDOM,
        vec![],
        Payment::from_pool(),
    ));
    let mystic = s.find_in_graveyard(P0, &ELVISH_MYSTIC).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![mystic])
    } else {
        s
    };
    assert!(hand_has(&s, P0, &ELVISH_MYSTIC));
    assert!(!hand_has(&s, P0, &SERRA_ANGEL), "no draw");
}

#[test]
fn roots_of_wisdom_draws_when_there_is_no_land_or_elf() {
    let s = Scenario::new()
        .hand(P0, &[ROOTS_OF_WISDOM])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOTS_OF_WISDOM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(hand_has(&s, P0, &SERRA_ANGEL));
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "three milled and the spell"
    );
}

#[test]
fn roots_of_wisdom_returns_a_land_milled_this_way() {
    let s = Scenario::new()
        .hand(P0, &[ROOTS_OF_WISDOM])
        .library(P0, &[ISLAND, BEAR_CUB, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOTS_OF_WISDOM,
        vec![],
        Payment::from_pool(),
    ));
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![island])
    } else {
        s
    };
    assert!(hand_has(&s, P0, &ISLAND));
}

/// Rune of Might.
#[test]
fn rune_of_might_draws_and_pumps_a_creature_with_trample() {
    let s = Scenario::new()
        .hand(P0, &[RUNE_OF_MIGHT])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUNE_OF_MIGHT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn rune_of_might_on_an_equipment_pumps_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, GOLDVEIN_PICK])
        .attached(P0, &GOLDVEIN_PICK, P0, &BEAR_CUB)
        .attached(P0, &RUNE_OF_MIGHT, P0, &GOLDVEIN_PICK)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    // Goldvein Pick gives +1/+1 and the Rune another +1/+1 with trample.
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(!s.has_keyword(lions, Keyword::Trample));
}

/// Sarulf's Packmate: "When this creature enters, draw a card. Foretell {1}{G}"
#[test]
fn sarulfs_packmate_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[SARULFS_PACKMATE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SARULFS_PACKMATE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn sarulfs_packmate_is_foretold_for_two_and_cast_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[SARULFS_PACKMATE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lands = s.find_all_on_battlefield(P0, &FOREST);
    let (s, card) = foretold_next_turn(&s, &SARULFS_PACKMATE, &lands[..2]);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], foretell_payment(&lands[2..])).unwrap());
    assert!(s.find_on_battlefield(P0, &SARULFS_PACKMATE).is_some());
}

/// Sculptor of Winter: "{T}: Untap target snow land."
#[test]
fn sculptor_of_winter_untaps_a_snow_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SCULPTOR_OF_WINTER])
        .battlefield_tapped(P0, &[SNOW_COVERED_FOREST, FOREST])
        .build();
    let sculptor = s.find_on_battlefield(P0, &SCULPTOR_OF_WINTER).unwrap();
    let snow = s.find_on_battlefield(P0, &SNOW_COVERED_FOREST).unwrap();
    let plain = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, sculptor, "Untap target snow land");
    assert!(
        activate(
            &s,
            P0,
            sculptor,
            index,
            vec![Target::Object(plain)],
            Payment::default()
        )
        .is_err(),
        "a snow land"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sculptor,
            index,
            vec![Target::Object(snow)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(snow).unwrap().tapped);
}

/// Spirit of the Aldergard.
#[test]
fn spirit_of_the_aldergard_fetches_a_snow_land_and_grows_with_snow_permanents() {
    let s = Scenario::new()
        .hand(P0, &[SPIRIT_OF_THE_ALDERGARD])
        .battlefield(P0, &[SNOW_COVERED_FOREST, SCULPTOR_OF_WINTER, FOREST])
        .library(P0, &[FOREST, SNOW_COVERED_FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIRIT_OF_THE_ALDERGARD,
        vec![],
        Payment::from_pool(),
    ));
    let spirit = s.find_on_battlefield(P0, &SPIRIT_OF_THE_ALDERGARD).unwrap();
    assert_eq!(s.power(spirit), Some(2), "two other snow permanents");
    let s = resolve_top(&s);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "only the snow land");
    let s = choose(&s, P0, candidates);
    assert!(hand_has(&s, P0, &SNOW_COVERED_FOREST));
}

/// Struggle for Skemfar.
#[test]
fn struggle_for_skemfar_adds_a_counter_then_fights() {
    let s = Scenario::new()
        .hand(P0, &[STRUGGLE_FOR_SKEMFAR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STRUGGLE_FOR_SKEMFAR,
            vec![Target::Object(cub), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you don't control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRUGGLE_FOR_SKEMFAR,
        vec![Target::Object(cub), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(cub).unwrap().damage, 2);
}

#[test]
fn struggle_for_skemfar_works_without_a_second_target() {
    let s = Scenario::new()
        .hand(P0, &[STRUGGLE_FOR_SKEMFAR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRUGGLE_FOR_SKEMFAR,
        vec![Target::Object(cub), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(3));
}

/// Toski, Bearer of Secrets.
#[test]
fn toski_is_indestructible_and_attacks_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[TOSKI_BEARER_OF_SECRETS])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let toski = s.find_on_battlefield(P0, &TOSKI_BEARER_OF_SECRETS).unwrap();
    assert!(s.has_keyword(toski, Keyword::Indestructible));
    let not_attacking = apply(
        &s,
        GameAction::declare_attackers(P0, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(not_attacking.is_err(), "must attack");
    // Toski's 1 damage to the player draws a card.
    let s = attack(&s, P0, &[toski], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn toski_draws_for_any_creature_of_yours_hitting_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[TOSKI_BEARER_OF_SECRETS, BEAR_CUB])
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let toski = s.find_on_battlefield(P0, &TOSKI_BEARER_OF_SECRETS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[toski, cub], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2, "one per creature");
}

#[test]
fn toski_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[TOSKI_BEARER_OF_SECRETS])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &TOSKI_BEARER_OF_SECRETS,
        vec![],
        Payment::from_pool(),
    );
    let toski = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    // The spell may be targeted, but it isn't countered.
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(toski)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(
        s.find_on_battlefield(P0, &TOSKI_BEARER_OF_SECRETS)
            .is_some()
    );
}

/// Tyvar Kell.
#[test]
fn tyvar_kell_lets_your_elves_tap_for_black() {
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_KELL, ELVISH_MYSTIC])
        .battlefield(P1, &[ELVISH_MYSTIC])
        .build();
    let mine = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let black_after = |s: &GameState, id: ObjectId| {
        (0..4)
            .filter_map(|i| activate(s, P0, id, i, vec![], Payment::default()).ok())
            .map(|n| n.player(P0).mana_pool.get(ManaType::Black))
            .max()
            .unwrap_or(0)
    };
    assert_eq!(
        black_after(&s, mine),
        1,
        "an Elf you control taps for {{B}}"
    );
    let theirs = s.find_on_battlefield(P1, &ELVISH_MYSTIC).unwrap();
    assert_eq!(black_after(&s, theirs), 0, "not an opponent's Elf");
}

#[test]
fn tyvar_kell_plus_one_grows_untaps_and_gives_deathtouch_to_an_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_KELL])
        .battlefield_tapped(P0, &[ELVISH_MYSTIC])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let tyvar = s.find_on_battlefield(P0, &TYVAR_KELL).unwrap();
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, tyvar, "up to one target Elf");
    assert!(
        activate(
            &s,
            P0,
            tyvar,
            index,
            vec![Target::Object(cub)],
            Payment::default()
        )
        .is_err(),
        "an Elf"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tyvar,
            index,
            vec![Target::Object(mystic)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(mystic), Some(2));
    assert!(!s.object(mystic).unwrap().tapped);
    assert!(s.has_keyword(mystic, Keyword::Deathtouch));
    assert_eq!(s.object(tyvar).unwrap().counter(&CounterKind::Loyalty), 4);
}

#[test]
fn tyvar_kell_zero_makes_an_elf_warrior() {
    let s = Scenario::new().battlefield(P0, &[TYVAR_KELL]).build();
    let tyvar = s.find_on_battlefield(P0, &TYVAR_KELL).unwrap();
    let index = ability_index(&s, tyvar, "Elf Warrior");
    let s = resolve_top(&activate(&s, P0, tyvar, index, vec![], Payment::default()).unwrap());
    let elf = s
        .find_on_battlefield_named(P0, "Elf Warrior Token")
        .unwrap();
    assert_eq!((s.power(elf), s.toughness(elf)), (Some(1), Some(1)));
}

#[test]
fn tyvar_kell_emblem_gives_elf_spells_haste_and_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_KELL])
        .counters(P0, &TYVAR_KELL, CounterKind::Loyalty, 3)
        .hand(P0, &[ELVISH_MYSTIC, BEAR_CUB])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Green, 3)
        .build();
    let tyvar = s.find_on_battlefield(P0, &TYVAR_KELL).unwrap();
    let index = ability_index(&s, tyvar, "emblem");
    let s = resolve_top(&activate(&s, P0, tyvar, index, vec![], Payment::default()).unwrap());
    // A non-Elf spell: nothing.
    let cub = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(cub.stack.len(), 1);
    let s = cast(&s, P0, &ELVISH_MYSTIC, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "BC in hand plus two drawn");
    let s = resolve_top(&s);
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    assert!(s.has_keyword(mystic, Keyword::Haste));
}

/// Canopy Tactician.
#[test]
fn canopy_tactician_pumps_other_elves_and_taps_for_three_green() {
    let s = Scenario::new()
        .battlefield(P0, &[CANOPY_TACTICIAN, ELVISH_MYSTIC, BEAR_CUB])
        .battlefield(P1, &[ELVISH_MYSTIC])
        .build();
    let tactician = s.find_on_battlefield(P0, &CANOPY_TACTICIAN).unwrap();
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &ELVISH_MYSTIC).unwrap();
    assert_eq!(s.power(mystic), Some(2));
    assert_eq!(s.power(tactician), Some(3), "other Elves only");
    assert_eq!(s.power(cub), Some(2));
    assert_eq!(s.power(theirs), Some(1));
}

#[test]
fn canopy_tactician_adds_three_green() {
    let s = Scenario::new().battlefield(P0, &[CANOPY_TACTICIAN]).build();
    let tactician = s.find_on_battlefield(P0, &CANOPY_TACTICIAN).unwrap();
    let produced = (0..4)
        .filter_map(|i| activate(&s, P0, tactician, i, vec![], Payment::default()).ok())
        .map(|n| n.player(P0).mana_pool.get(ManaType::Green))
        .max()
        .unwrap();
    assert_eq!(produced, 3);
}

/// Elven Ambush: "Create a 1/1 green Elf Warrior creature token for each Elf
/// you control."
#[test]
fn elven_ambush_makes_a_warrior_for_each_elf_you_control() {
    let s = Scenario::new()
        .hand(P0, &[ELVEN_AMBUSH])
        .battlefield(P0, &[ELVISH_MYSTIC, CANOPY_TACTICIAN, BEAR_CUB])
        .battlefield(P1, &[ELVISH_MYSTIC])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ELVEN_AMBUSH, vec![], Payment::from_pool()));
    let warriors = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Elf Warrior Token")
        .count();
    assert_eq!(warriors, 2);
}

/// Gladewalker Ritualist: "Changeling. Whenever another creature you control
/// named Gladewalker Ritualist enters, draw a card."
#[test]
fn gladewalker_ritualist_draws_for_another_ritualist() {
    let s = Scenario::new()
        .battlefield(P0, &[GLADEWALKER_RITUALIST])
        .hand(P0, &[GLADEWALKER_RITUALIST, BEAR_CUB])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Green, 6)
        .build();
    // Another creature: no draw.
    let cub = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let cub = resolve_top(&cub);
    assert!(cub.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLADEWALKER_RITUALIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "the Bear Cub and one drawn");
    let first = s.find_all_on_battlefield(P0, &GLADEWALKER_RITUALIST)[0];
    assert!(s.has_keyword(first, Keyword::Changeling));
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

fn declare_step() -> Scenario {
    Scenario::new().step(Step::DeclareAttackers)
}

fn attack_from_step(s: &GameState, attackers: &[ObjectId]) -> GameState {
    settle(&attack(s, P0, attackers, P1))
}

fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// Runs to P0's next upkeep (the game starts in P1's end step).
fn to_my_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && s.priority.is_some()
    })
}

fn at_my_upkeep() -> Scenario {
    Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P1, 5)
}

// ---------------------------------------------------------------------------
// Arachnoform

/// "Enchanted creature gets +2/+2, has reach, and is every creature type."
#[test]
fn arachnoform_pumps_and_makes_a_changeling() {
    let s = Scenario::new()
        .hand(P0, &[ARACHNOFORM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &ARACHNOFORM, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Reach));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Elf") && c.has_subtype("Giant"));
}

// ---------------------------------------------------------------------------
// Battle Mammoth

/// "Whenever a permanent you control becomes the target of a spell or ability
/// an opponent controls, you may draw a card." Not for your own spells.
#[test]
fn battle_mammoth_draws_when_an_opponent_targets_your_permanent() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BATTLE_MAMMOTH, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn battle_mammoth_ignores_your_own_targeting_and_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_MAMMOTH, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.player(P0).hand.is_empty());
}

// ---------------------------------------------------------------------------
// Blizzard Brawl

fn brawl_position(snow: usize) -> GameState {
    Scenario::new()
        .hand(P0, &[BLIZZARD_BRAWL])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P0, &vec![SNOW_COVERED_FOREST; snow])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .build()
}

/// "If you control three or more snow permanents, the creature you control
/// gets +1/+0 and gains indestructible until end of turn. Then those
/// creatures fight each other."
#[test]
fn blizzard_brawl_with_three_snow_permanents_pumps_and_protects() {
    let s = brawl_position(3);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_settle(
        &s,
        &BLIZZARD_BRAWL,
        vec![Target::Object(giant), Target::Object(angel)],
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.has_keyword(giant, Keyword::Indestructible));
}

#[test]
fn blizzard_brawl_without_snow_is_a_plain_fight() {
    let s = brawl_position(2);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_settle(
        &s,
        &BLIZZARD_BRAWL,
        vec![Target::Object(giant), Target::Object(angel)],
    );
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

// ---------------------------------------------------------------------------
// Elderleaf Mentor, Elven Bow, Elvish Warmaster

#[test]
fn elderleaf_mentor_makes_an_elf_warrior() {
    let s = Scenario::new()
        .hand(P0, &[ELDERLEAF_MENTOR])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_settle(&s, &ELDERLEAF_MENTOR, vec![]);
    assert_eq!(count_named(&s, P0, "Elf Warrior Token"), 1);
}

/// "When this Equipment enters, you may pay {2}. If you do, create a 1/1
/// green Elf Warrior creature token, then attach this Equipment to it.
/// Equipped creature gets +1/+2 and has reach."
#[test]
fn elven_bow_makes_an_equipped_elf_when_you_pay() {
    let s = Scenario::new()
        .hand(P0, &[ELVEN_BOW])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ELVEN_BOW, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = settle(&pay(&s, P0, Some(Payment::from_pool())));
    let elf = s
        .permanents()
        .find(|o| o.card.name == "Elf Warrior Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(elf), Some(2));
    assert_eq!(s.toughness(elf), Some(3));
    assert!(s.has_keyword(elf, Keyword::Reach));
}

#[test]
fn elven_bow_does_nothing_if_you_do_not_pay() {
    let s = Scenario::new()
        .hand(P0, &[ELVEN_BOW])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ELVEN_BOW, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = settle(&pay(&s, P0, None));
    assert_eq!(count_named(&s, P0, "Elf Warrior Token"), 0);
}

/// "Whenever one or more other Elves you control enter, create a 1/1 green
/// Elf Warrior creature token. This ability triggers only once each turn."
#[test]
fn elvish_warmaster_triggers_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_WARMASTER])
        .hand(P0, &[GRIZZLED_OUTRIDER, JASPERA_SENTINEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = cast_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(
        count_named(&s, P0, "Elf Warrior Token"),
        0,
        "a Bear isn't an Elf"
    );
    let s = cast_settle(&s, &GRIZZLED_OUTRIDER, vec![]);
    assert_eq!(count_named(&s, P0, "Elf Warrior Token"), 1);
    let s = cast_settle(&s, &JASPERA_SENTINEL, vec![]);
    assert_eq!(
        count_named(&s, P0, "Elf Warrior Token"),
        1,
        "only once each turn"
    );
}

#[test]
fn elvish_warmaster_pumps_your_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_WARMASTER, GRIZZLY_BEARS])
        .battlefield(P1, &[JASPERA_SENTINEL])
        .mana(P0, ManaType::Green, 7)
        .build();
    let warmaster = s.find_on_battlefield(P0, &ELVISH_WARMASTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &JASPERA_SENTINEL).unwrap();
    let index = ability_index(&s, warmaster, "Elves you control get");
    let s = settle(&activate(&s, P0, warmaster, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(warmaster), Some(4));
    assert!(s.has_keyword(warmaster, Keyword::Deathtouch));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(1));
}

// ---------------------------------------------------------------------------
// Esika, God of the Tree // The Prismatic Bridge

#[test]
fn esika_taps_for_mana_and_helps_other_legends() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ESIKA_GOD_OF_THE_TREE_THE_PRISMATIC_BRIDGE,
                SYR_FAREN_THE_HENGEHAMMER,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let esika = s
        .find_on_battlefield(P0, &ESIKA_GOD_OF_THE_TREE_THE_PRISMATIC_BRIDGE)
        .unwrap();
    let faren = s
        .find_on_battlefield(P0, &SYR_FAREN_THE_HENGEHAMMER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(esika, Keyword::Vigilance));
    assert!(s.has_keyword(faren, Keyword::Vigilance));
    assert!(!s.has_keyword(bears, Keyword::Vigilance));
    assert_eq!(mana_abilities(&s, esika).len(), 1);
    assert_eq!(mana_abilities(&s, faren).len(), 1);
    assert_eq!(mana_abilities(&s, bears).len(), 0);
    let i = mana_abilities(&s, faren)[0];
    let s = activate_for_mana(&s, P0, faren, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// The Prismatic Bridge: "At the beginning of your upkeep, reveal cards from
/// the top of your library until you reveal a creature or planeswalker card.
/// Put that card onto the battlefield and the rest on the bottom."
#[test]
fn the_prismatic_bridge_puts_the_first_creature_onto_the_battlefield() {
    let s = at_my_upkeep()
        .battlefield_transformed(P0, &[ESIKA_GOD_OF_THE_TREE_THE_PRISMATIC_BRIDGE])
        .library(P0, &[ISLAND, LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST, FOREST])
        .build();
    let s = to_my_upkeep(&s);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(find_in_library(&s, P0, &ISLAND).is_some());
    assert!(find_in_library(&s, P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
}

// ---------------------------------------------------------------------------
// Esika's Chariot

#[test]
fn esikas_chariot_makes_two_cats() {
    let s = Scenario::new()
        .hand(P0, &[ESIKAS_CHARIOT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_settle(&s, &ESIKAS_CHARIOT, vec![]);
    assert_eq!(count_named(&s, P0, "Cat Token"), 2);
}

/// "Crew 4" with the two Cats, then "whenever Esika's Chariot attacks,
/// create a token that's a copy of target token you control."
#[test]
fn esikas_chariot_crews_and_copies_a_token_when_it_attacks() {
    let cat = || cards::token(&cards::token_ids::CAT_2_2_GREEN).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[ESIKAS_CHARIOT, GRIZZLY_BEARS])
        .permanent(P0, cat())
        .permanent(P0, cat())
        .build();
    let chariot = s.find_on_battlefield(P0, &ESIKAS_CHARIOT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cats: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Cat Token")
        .map(|o| o.id)
        .collect();
    let crew_index = ability_index(&s, chariot, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            chariot,
            crew_index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(cats.clone())],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(chariot), Some(4));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[chariot], P1);
    // Bears isn't a token, so it can't be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(cats[0])]));
    assert_eq!(count_named(&s, P0, "Cat Token"), 3);
}

// ---------------------------------------------------------------------------
// Glittering Frost

#[test]
fn glittering_frost_makes_the_land_snow_and_adds_extra_mana() {
    let s = Scenario::new()
        .hand(P0, &[GLITTERING_FROST])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast_settle(&s, &GLITTERING_FROST, vec![Target::Object(forest)]);
    let c = s.characteristics(forest).unwrap();
    assert!(c.supertypes.contains(&Supertype::Snow));
    let i = mana_abilities(&s, forest)[0];
    let s = activate_for_mana(&s, P0, forest, i, Payment::default(), ManaType::Green).unwrap();
    // The land's own mana plus the additional mana of any color.
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

// ---------------------------------------------------------------------------
// Gnottvold Recluse, Grizzled Outrider

#[test]
fn gnottvold_recluse_and_grizzled_outrider_are_as_printed() {
    let s = Scenario::new()
        .battlefield(P0, &[GNOTTVOLD_RECLUSE, GRIZZLED_OUTRIDER])
        .build();
    let recluse = s.find_on_battlefield(P0, &GNOTTVOLD_RECLUSE).unwrap();
    let outrider = s.find_on_battlefield(P0, &GRIZZLED_OUTRIDER).unwrap();
    assert!(s.has_keyword(recluse, Keyword::Reach));
    assert_eq!((s.power(recluse), s.toughness(recluse)), (Some(4), Some(2)));
    assert_eq!(
        (s.power(outrider), s.toughness(outrider)),
        (Some(5), Some(5))
    );
}

// ---------------------------------------------------------------------------
// Guardian Gladewalker

#[test]
fn guardian_gladewalker_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[GUARDIAN_GLADEWALKER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIAN_GLADEWALKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    let walker = s.find_on_battlefield(P0, &GUARDIAN_GLADEWALKER).unwrap();
    assert!(s.characteristics(walker).unwrap().has_subtype("Elf"));
}

// ---------------------------------------------------------------------------
// Horizon Seeker

#[test]
fn horizon_seeker_boast_fetches_a_basic_land() {
    let s = declare_step()
        .battlefield(P0, &[HORIZON_SEEKER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let seeker = s.find_on_battlefield(P0, &HORIZON_SEEKER).unwrap();
    let index = ability_index(&s, seeker, "Boast");
    let s = attack_from_step(&s, &[seeker]);
    let s = settle(&activate(&s, P0, seeker, index, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        settle(&choose(&s, P0, vec![forest]))
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

// ---------------------------------------------------------------------------
// In Search of Greatness

fn greatness_position() -> GameState {
    at_my_upkeep()
        .battlefield(P0, &[IN_SEARCH_OF_GREATNESS, GRIZZLY_BEARS])
        .hand(P0, &[LOST_LEGION, HILL_GIANT])
        .unknown_library(P0, 5)
        .build()
}

/// "You may cast a permanent spell from your hand with mana value equal to 1
/// plus the greatest mana value among other permanents you control without
/// paying its mana cost. If you don't, scry 1." Bears are mana value 2, so
/// the mana value 3 Lost Legion qualifies and the mana value 4 Hill Giant
/// doesn't.
#[test]
fn in_search_of_greatness_casts_the_exact_mana_value_for_free() {
    let s = to_my_upkeep(&greatness_position());
    let s = resolve_top(&s);
    let legion = s.find_in_hand(P0, &LOST_LEGION).unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P0, giant, vec![], free()).is_err());
    let s = cast_from(&s, P0, legion, vec![], free()).unwrap();
    let s = settle(&s);
    // Lost Legion's own scry; no scry from Greatness since it was cast.
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ) {
        keep_all(&s)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &LOST_LEGION).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Not casting it: scry 1.
#[test]
fn in_search_of_greatness_scries_if_you_do_not_cast() {
    let s = to_my_upkeep(&greatness_position());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.find_in_hand(P0, &LOST_LEGION).is_some());
    assert!(s.find_on_battlefield(P0, &LOST_LEGION).is_none());
}

// ---------------------------------------------------------------------------
// Jaspera Sentinel

/// "{T}, Tap an untapped creature you control: Add one mana of any color."
#[test]
fn jaspera_sentinel_taps_another_creature_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[JASPERA_SENTINEL, GRIZZLY_BEARS])
        .build();
    let sentinel = s.find_on_battlefield(P0, &JASPERA_SENTINEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Reach));
    let i = mana_abilities(&s, sentinel)[0];
    let tap_bears = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears])],
        ..Payment::default()
    };
    assert!(
        activate_for_mana(&s, P0, sentinel, i, Payment::default(), ManaType::Red).is_err(),
        "needs a creature to tap"
    );
    let s = activate_for_mana(&s, P0, sentinel, i, tap_bears, ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(s.object(bears).unwrap().tapped);
}

// ---------------------------------------------------------------------------
// King Harald's Revenge

#[test]
fn king_haralds_revenge_pumps_by_creature_count_and_forces_a_block() {
    let s = Scenario::new()
        .hand(P0, &[KING_HARALDS_REVENGE])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &KING_HARALDS_REVENGE, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.toughness(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

// ---------------------------------------------------------------------------
// Kolvori, God of Kinship // The Ringhart Crest

/// "As long as you control three or more legendary creatures, Kolvori gets
/// +4/+2 and has vigilance." Kolvori counts herself.
#[test]
fn kolvori_grows_with_three_legendary_creatures() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST])
            .battlefield(P0, others)
            .battlefield(P1, &[AYARA_FIRST_OF_LOCTHWAIN])
            .build()
    };
    let s = build(&[SYR_FAREN_THE_HENGEHAMMER]);
    let kolvori = s
        .find_on_battlefield(P0, &KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST)
        .unwrap();
    assert_eq!((s.power(kolvori), s.toughness(kolvori)), (Some(2), Some(4)));
    assert!(!s.has_keyword(kolvori, Keyword::Vigilance));
    let s = build(&[SYR_FAREN_THE_HENGEHAMMER, SYR_KONRAD_THE_GRIM]);
    let kolvori = s
        .find_on_battlefield(P0, &KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST)
        .unwrap();
    assert_eq!((s.power(kolvori), s.toughness(kolvori)), (Some(6), Some(6)));
    assert!(s.has_keyword(kolvori, Keyword::Vigilance));
}

/// "{1}{G}, {T}: Look at the top six cards of your library. You may reveal a
/// legendary creature card from among them and put it into your hand. Put
/// the rest on the bottom of your library in a random order."
#[test]
fn kolvori_finds_a_legendary_creature_in_the_top_six() {
    let s = Scenario::new()
        .battlefield(P0, &[KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                ISLAND,
                SYR_FAREN_THE_HENGEHAMMER,
                FOREST,
                FOREST,
                FOREST,
                AYARA_FIRST_OF_LOCTHWAIN,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let kolvori = s
        .find_on_battlefield(P0, &KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST)
        .unwrap();
    let faren = find_in_library(&s, P0, &SYR_FAREN_THE_HENGEHAMMER).unwrap();
    let ayara = find_in_library(&s, P0, &AYARA_FIRST_OF_LOCTHWAIN).unwrap();
    let index = ability_index(&s, kolvori, "Look at the top six");
    let s = activate(&s, P0, kolvori, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ayara]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the seventh card isn't among the top six"
    );
    let s = settle(&choose(&s, P0, vec![faren]));
    assert!(s.find_in_hand(P0, &SYR_FAREN_THE_HENGEHAMMER).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
}

/// The Ringhart Crest: "{T}: Add {G}. Spend this mana only to cast a creature
/// spell of the chosen type or a legendary creature spell."
#[test]
fn the_ringhart_crest_mana_is_restricted() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST,
                JASPERA_SENTINEL,
                BLIZZARD_BRAWL,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = try_cast_back_face(
        &s,
        P0,
        &KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = name(&s, P0, "Elf");
    let s = settle(&s);
    let crest = s
        .find_on_battlefield(P0, &KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST)
        .unwrap();
    let i = mana_abilities(&s, crest)[0];
    let s = act(&s, GameAction::activate(P0, crest, i).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    // Not for a noncreature spell...
    assert!(
        try_cast(
            &s,
            P0,
            &BLIZZARD_BRAWL,
            vec![Target::Object(giant), Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    // ... nor a creature of another type.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    // An Elf creature spell is fine.
    assert!(try_cast(&s, P0, &JASPERA_SENTINEL, vec![], Payment::from_pool()).is_ok());
}

// ---------------------------------------------------------------------------
// Littjara Glade-Warden

#[test]
fn littjara_glade_warden_exiles_a_creature_card_for_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[LITTJARA_GLADE_WARDEN, GRIZZLY_BEARS])
        .graveyard(P0, &[SAVANNAH_LIONS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let warden = s.find_on_battlefield(P0, &LITTJARA_GLADE_WARDEN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(s.characteristics(warden).unwrap().has_subtype("Elf"));
    let index = ability_index(&s, warden, "Put two +1/+1 counters");
    let exile = |id| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            warden,
            index,
            vec![Target::Object(bears)],
            exile(bolt)
        )
        .is_err(),
        "not a creature card"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            warden,
            index,
            vec![Target::Object(bears)],
            exile(lions),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 2);
}

/// Vorinclex, Monstrous Raider: your counters are doubled, an opponent's
/// halved (rounded down), on permanents and players alike.
#[test]
fn vorinclex_doubles_yours_and_halves_theirs() {
    let s = Scenario::new()
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER, GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let vorinclex = s
        .find_on_battlefield(P0, &VORINCLEX_MONSTROUS_RAIDER)
        .unwrap();
    assert!(s.has_keyword(vorinclex, Keyword::Trample));
    assert!(s.has_keyword(vorinclex, Keyword::Haste));
    // P1 puts three +1/+1 counters on their creature: one.
    let grow = CardDefinition::instant(OracleId::new("test-grow"), "Grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P1, grow.clone())
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &OracleId::new("test-grow"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // P0 puts three: six.
    let s = Scenario::new()
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER, GRIZZLY_BEARS])
        .card_in_hand(P0, grow)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-grow"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        6
    );
}

/// Icehide Troll: {S}{S}: +2/+0, indestructible, and it taps.
#[test]
fn icehide_troll_hardens() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ICEHIDE_TROLL, SNOW_COVERED_FOREST, SNOW_COVERED_FOREST],
        )
        .build();
    let troll = s.find_on_battlefield(P0, &ICEHIDE_TROLL).unwrap();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = resolve_top(&activate(&s, P0, troll, 0, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!(s.power(troll), Some(4));
    assert!(s.has_keyword(troll, Keyword::Indestructible));
    assert!(s.object(troll).unwrap().tapped);
}

/// Blessing of Frost: X counters (the {S} spent) distributed, then a card
/// per creature with power 4 or greater.
#[test]
fn blessing_of_frost_distributes_snow_counters() {
    let s = Scenario::new()
        .hand(P0, &[BLESSING_OF_FROST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SNOW_COVERED_FOREST; 4])
        .library(P0, &[FOREST; 3])
        .build();
    let lands = s.find_all_on_battlefield(P0, &SNOW_COVERED_FOREST);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLESSING_OF_FROST,
        vec![],
        Payment::tap(&lands),
    ));
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::DistributeCounters { .. },
            ..
        }) => act(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears, bears, bears, bears],
            },
        ),
        _ => s,
    };
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert_eq!(
        s.player(P0).hand.len(),
        1,
        "one creature with power 4 or greater"
    );
}

/// Boreal Outrider: a creature spell paid with snow mana of its color
/// enters with an additional +1/+1 counter.
#[test]
fn boreal_outrider_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[BOREAL_OUTRIDER, SNOW_COVERED_FOREST, FOREST])
        .build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&lands));
    let s = advance_until(&s, |s| s.stack.is_empty());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

// ---------------------------------------------------------------------------

/// King Harald's Revenge: the creature must be blocked if able.
#[test]
fn king_haralds_revenge_must_be_blocked_if_able() {
    let s = Scenario::new()
        .hand(P0, &[KING_HARALDS_REVENGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &KING_HARALDS_REVENGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let none = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(none.is_err(), "must block if able");
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: lions,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_ok());
}

/// The Ringhart Crest: its mana also pays for a legendary creature spell of
/// another type.
#[test]
fn the_ringhart_crest_mana_pays_for_a_legendary_creature_spell() {
    let legend = CardDefinition::creature(
        OracleId::new("test-legend"),
        "Test Legend",
        "{G}",
        &["Human"],
        1,
        1,
    )
    .legendary();
    let s = Scenario::new()
        .hand(P0, &[KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST])
        .card_in_hand(P0, legend)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = try_cast_back_face(
        &s,
        P0,
        &KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = name(&s, P0, "Elf");
    let s = settle(&s);
    let crest = s
        .find_on_battlefield(P0, &KOLVORI_GOD_OF_KINSHIP_THE_RINGHART_CREST)
        .unwrap();
    let i = mana_abilities(&s, crest)[0];
    let s = act(&s, GameAction::activate(P0, crest, i).build());
    assert!(
        try_cast(
            &s,
            P0,
            &OracleId::new("test-legend"),
            vec![],
            Payment::from_pool()
        )
        .is_ok(),
        "a legendary creature spell, though not an Elf"
    );
}

/// Vorinclex: a planeswalker entering with loyalty counters, counters on a
/// player, and a single counter halved to nothing.
#[test]
fn vorinclex_doubles_and_halves_loyalty_and_player_counters() {
    let poison = CardDefinition::instant(OracleId::new("test-poison"), "Poison", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::poison_counters(PlayerRef::Target(0), 3),
    );
    let one = CardDefinition::instant(OracleId::new("test-one"), "One", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    );
    // Yours: Jace enters with 6 loyalty.
    let s = Scenario::new()
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER])
        .hand(P0, &[JACE_BELEREN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(&s, P0, &JACE_BELEREN, vec![], Payment::from_pool()));
    let jace = s.find_on_battlefield(P0, &JACE_BELEREN).unwrap();
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 6);
    // The opponent's: half of 3, rounded down.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER])
        .hand(P1, &[JACE_BELEREN])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(&s, P1, &JACE_BELEREN, vec![], Payment::from_pool()));
    let jace = s.find_on_battlefield(P1, &JACE_BELEREN).unwrap();
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 1);
    // Counters on a player: you double, an opponent halves.
    let s = Scenario::new()
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER])
        .card_in_hand(P0, poison.clone())
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-poison"),
        vec![Target::Player(P1)],
        Payment::default(),
    ));
    assert_eq!(s.player(P1).poison(), 6);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER])
        .card_in_hand(P1, poison)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &OracleId::new("test-poison"),
        vec![Target::Player(P0)],
        Payment::default(),
    ));
    assert_eq!(s.player(P0).poison(), 1);
    // One counter from an opponent: half is zero.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P1, one)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &OracleId::new("test-one"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Boreal Outrider: snow mana of another color, or no snow mana, adds nothing.
#[test]
fn boreal_outrider_needs_snow_mana_of_the_spells_color() {
    let build = |lands: &[OracleId]| {
        let mut cards = vec![BOREAL_OUTRIDER];
        cards.extend_from_slice(lands);
        Scenario::new()
            .hand(P0, &[GRIZZLY_BEARS])
            .battlefield(P0, &cards)
            .build()
    };
    let counters = |s: &GameState| {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    let pay = |s: &GameState| {
        let lands = s
            .permanents()
            .filter(|o| o.card.is_land())
            .map(|o| o.id)
            .collect::<Vec<_>>();
        settle(&cast(s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&lands)))
    };
    // Snow {U} pays the generic part: not a color of the green spell.
    let s = pay(&build(&[SNOW_COVERED_ISLAND, FOREST]));
    assert_eq!(counters(&s), 0);
    // No snow mana at all.
    let s = pay(&build(&[FOREST, FOREST]));
    assert_eq!(counters(&s), 0);
}

/// Elven Ambush: "for each Elf you control" counts Elf permanents, a
/// noncreature changeling artifact too.
#[test]
fn elven_ambush_counts_a_noncreature_elf() {
    let s = Scenario::new()
        .hand(P0, &[ELVEN_AMBUSH])
        .battlefield(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ELVEN_AMBUSH, vec![], Payment::from_pool()));
    let tokens = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Elf Warrior Token")
        .count();
    assert_eq!(tokens, 1);
}

/// P0's Old-Growth Troll, killed: it returns as an Aura on their Forest.
fn troll_on_a_forest() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[OLD_GROWTH_TROLL, FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let troll = s.find_on_battlefield(P0, &OLD_GROWTH_TROLL).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(troll)]);
    cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(troll)])
}

/// Old-Growth Troll: when it dies it's an Aura enchantment on a Forest you
/// control, not a creature, and that Forest taps for {G}{G}.
#[test]
fn old_growth_troll_returns_as_an_aura_on_your_forest() {
    let s = troll_on_a_forest();
    let aura = s.find_on_battlefield(P0, &OLD_GROWTH_TROLL).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(forest));
    let c = s.characteristics(aura).unwrap();
    assert_eq!(c.types, vec![CardType::Enchantment]);
    assert_eq!(c.subtypes, vec!["Aura".to_string()]);
    // It keeps its own abilities.
    assert!(s.has_keyword(aura, Keyword::Trample));
    // The land's own mana ability is its first.
    let s = activate(&s, P0, forest, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Old-Growth Troll: the enchanted Forest can be sacrificed for a tapped
/// 4/4 Troll Warrior with trample; the Aura dies as a noncreature and
/// stays in the graveyard.
#[test]
fn old_growth_trolls_forest_becomes_a_troll_warrior() {
    let s = troll_on_a_forest();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, forest, "Troll Warrior");
    let s = settle(&activate(&s, P0, forest, i, vec![], Payment::from_pool()).unwrap());
    let token = s
        .find_on_battlefield_named(P0, "Troll Warrior Token")
        .unwrap();
    assert!(s.object(token).unwrap().tapped);
    assert_eq!((s.power(token), s.toughness(token)), (Some(4), Some(4)));
    assert!(s.has_keyword(token, Keyword::Trample));
    assert!(s.find_on_battlefield(P0, &OLD_GROWTH_TROLL).is_none());
    assert!(s.find_in_graveyard(P0, &OLD_GROWTH_TROLL).is_some());
    assert!(s.stack.is_empty());
}

/// Old-Growth Troll: with no Forest you control it stays in the graveyard
/// (rule 303.4g).
#[test]
fn old_growth_troll_without_a_forest_stays_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[OLD_GROWTH_TROLL, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let troll = s.find_on_battlefield(P0, &OLD_GROWTH_TROLL).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(troll)]);
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(troll)]);
    assert!(s.find_in_graveyard(P0, &OLD_GROWTH_TROLL).is_some());
}
