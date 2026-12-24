//! Behaviour tests for the colorless The Hobbit (HOB) cards (artifacts,
//! Equipment and colorless creatures), each checked against its oracle
//! text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Index (into `abilities_of`) of the source's `n`th activated ability.
fn activated_index(s: &GameState, source: ObjectId, n: usize) -> usize {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .nth(n)
        .map(|(i, _)| i)
        .expect("no such activated ability")
}

/// Index (into `abilities_of`) of the source's equip ability.
fn equip_index(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .expect("no equip ability")
}

/// Player 0's library card with this oracle id.
fn in_library(s: &GameState, card: &OracleId) -> ObjectId {
    *s.player(P0)
        .library
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} not in the library"))
}

/// Declares `attackers` against player 1, no blocks, to the combat damage
/// step (with whatever combat damage triggered on the stack).
fn attack_unblocked(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(&attack(s, P0, attackers, P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.turn.step, Step::CombatDamage);
    s
}

/// A 2/2 Dwarf creature card for the tests.
fn test_dwarf() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-dwarf"),
        "Test Dwarf",
        "{1}{R}",
        &["Dwarf"],
        2,
        2,
    )
}

#[test]
fn long_bodied_grey_dog_makes_a_tapped_treasure() {
    // "Flash. Reach. When this creature enters, create a tapped Treasure token."
    let s = Scenario::new()
        .hand(P0, &[LONG_BODIED_GREY_DOG])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LONG_BODIED_GREY_DOG,
        vec![],
        Payment::from_pool(),
    ));
    let dog = s.find_on_battlefield(P0, &LONG_BODIED_GREY_DOG).unwrap();
    assert!(s.has_keyword(dog, Keyword::Reach));
    let s = resolve_top(&s);
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    assert!(s.object(treasure).unwrap().tapped);
}

#[test]
fn old_thrush_gains_life_and_may_put_a_basic_land_on_top() {
    // "When this creature enters, you gain 2 life. You may search your
    // library for a basic land card, reveal it, then shuffle and put that
    // card on top."
    let s = Scenario::new()
        .hand(P0, &[OLD_THRUSH])
        .library(P0, &[LIGHTNING_BOLT, OPT, FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &OLD_THRUSH,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
    let s = option(&s, P0, 1);
    let forest = in_library(&s, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Forest");
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn troop_of_ponies_puts_one_land_onto_the_battlefield_tapped_and_one_into_hand() {
    // "{2}, {T}, Sacrifice this creature: Search your library for up to two
    // basic land cards, reveal them, put one onto the battlefield tapped and
    // the other into your hand, then shuffle."
    let s = Scenario::new()
        .battlefield(P0, &[TROOP_OF_PONIES])
        .library(P0, &[FOREST, LIGHTNING_BOLT, ISLAND, OPT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let troop = s.find_on_battlefield(P0, &TROOP_OF_PONIES).unwrap();
    let s = resolve_top(&activate(&s, P0, troop, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &TROOP_OF_PONIES).is_some());
    let forest = in_library(&s, &FOREST);
    let island = in_library(&s, &ISLAND);
    let s = choose(&s, P0, vec![forest, island]);
    // Which of the two goes onto the battlefield.
    let s = choose(&s, P0, vec![island]);
    let island = s
        .find_on_battlefield(P0, &ISLAND)
        .expect("the Island entered");
    assert!(s.object(island).unwrap().tapped);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn the_arkenstone_pumps_your_creatures_and_draws_at_your_end_step() {
    // "Creatures you control get +1/+1. At the beginning of your end step,
    // draw a card."
    let s = Scenario::new()
        .battlefield(P0, &[THE_ARKENSTONE_SEEK_THE_HEART, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[OPT])
        .step(Step::PostcombatMain)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

#[test]
fn seek_the_heart_finds_a_legendary_creature_card() {
    // "Seek the Heart {2}{W}: Search your library for a legendary creature
    // card, reveal it, put it into your hand, then shuffle."
    let s = Scenario::new()
        .hand(P0, &[THE_ARKENSTONE_SEEK_THE_HEART])
        .library(P0, &[BEAR_CUB, BILBO_LUCKWEARER_BURGLARS_PLOT])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand(P0, &THE_ARKENSTONE_SEEK_THE_HEART).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates.len(), 1, "only the legendary creature card"),
        other => panic!("expected a search, got {other:?}"),
    }
    let bilbo = in_library(&s, &BILBO_LUCKWEARER_BURGLARS_PLOT);
    let s = choose(&s, P0, vec![bilbo]);
    assert!(
        s.find_in_hand(P0, &BILBO_LUCKWEARER_BURGLARS_PLOT)
            .is_some()
    );
    let exiled = exiled(&s, &THE_ARKENSTONE_SEEK_THE_HEART);
    assert_eq!(s.object(exiled).unwrap().on_adventure, Some(P0));
}

#[test]
fn dwarven_mattock_attaches_to_a_dwarf_and_grants_ward() {
    // "When this Equipment enters, attach it to target Dwarf you control.
    // Equipped creature gets +2/+2 and has ward {1}."
    let s = Scenario::new()
        .hand(P0, &[DWARVEN_MATTOCK])
        .permanent(P0, test_dwarf())
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let dwarf = s.find_on_battlefield_named(P0, "Test Dwarf").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DWARVEN_MATTOCK,
        vec![],
        Payment::from_pool(),
    ));
    // Only the Dwarf is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(dwarf)]));
    assert_eq!((s.power(dwarf), s.toughness(dwarf)), (Some(4), Some(4)));
    let has_ward = s
        .abilities_of(dwarf)
        .iter()
        .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|x| x.starts_with("Ward {1}"))));
    assert!(has_ward, "equipped creature has ward {{1}}");
}

#[test]
fn giants_boulder_scries_filters_mana_and_destroys_a_permanent() {
    // "When this artifact enters, scry 2. {1}, {T}: Add one mana of any
    // color. {7}, {T}, Sacrifice this artifact: Destroy target permanent."
    let s = Scenario::new()
        .hand(P0, &[GIANTS_BOULDER])
        .library(P0, &[LIGHTNING_BOLT, OPT, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GIANTS_BOULDER,
        vec![],
        Payment::from_pool(),
    )));
    let bolt = in_library(&s, &LIGHTNING_BOLT);
    let s = choose(&s, P0, vec![bolt]);
    assert_eq!(s.player(P0).library.last(), Some(&bolt));

    let s = Scenario::new()
        .battlefield(P0, &[GIANTS_BOULDER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let boulder = s.find_on_battlefield(P0, &GIANTS_BOULDER).unwrap();
    let i = activated_index(&s, boulder, 0);
    let s = activate_for_mana(&s, P0, boulder, i, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(s.stack.is_empty(), "a mana ability");

    let s = Scenario::new()
        .battlefield(P0, &[GIANTS_BOULDER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let boulder = s.find_on_battlefield(P0, &GIANTS_BOULDER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = activated_index(&s, boulder, 1);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            boulder,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &GIANTS_BOULDER).is_some());
}

#[test]
fn glamdring_reduces_instants_and_sorceries_by_equipped_creatures_power() {
    // "Instant and sorcery spells you cast cost {X} less to cast, where X
    // is equipped creature's power."
    let build = |equipped: bool| {
        let sc = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[THINK_TWICE])
            .library(P0, &[OPT])
            .mana(P0, ManaType::Blue, 1);
        if equipped {
            sc.attached(P0, &GLAMDRING_FOE_HAMMER_GLEAM_OF_DEATH, P0, &BEAR_CUB)
        } else {
            sc.battlefield(P0, &[GLAMDRING_FOE_HAMMER_GLEAM_OF_DEATH])
        }
        .build()
    };
    // Think Twice ({1}{U}) costs {U} with a 2-power creature equipped.
    let s = resolve_top(&cast(
        &build(true),
        P0,
        &THINK_TWICE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(
        try_cast(
            &build(false),
            P0,
            &THINK_TWICE,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn gleam_of_death_puts_every_milled_instant_and_sorcery_into_hand() {
    // "Gleam of Death {3}{U}: Mill six cards, then put all instant and
    // sorcery cards from among them into your hand."
    let s = Scenario::new()
        .hand(P0, &[GLAMDRING_FOE_HAMMER_GLEAM_OF_DEATH])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                BEAR_CUB,
                OPT,
                FOREST,
                THINK_TWICE,
                ISLAND,
                PLAINS,
            ],
        )
        .graveyard(P0, &[CANCEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s
        .find_in_hand(P0, &GLAMDRING_FOE_HAMMER_GLEAM_OF_DEATH)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    for id in [LIGHTNING_BOLT, OPT, THINK_TWICE] {
        assert!(s.find_in_hand(P0, &id).is_some());
    }
    for id in [BEAR_CUB, FOREST, ISLAND, CANCEL] {
        assert!(
            s.find_in_graveyard(P0, &id).is_some(),
            "only the milled ones"
        );
    }
    assert_eq!(s.player(P0).library.len(), 1);
    exiled(&s, &GLAMDRING_FOE_HAMMER_GLEAM_OF_DEATH);
}

#[test]
fn key_to_the_side_door_makes_a_creature_unblockable() {
    // "{2}, {T}: Target creature can't be blocked this turn."
    let s = Scenario::new()
        .battlefield(P0, &[KEY_TO_THE_SIDE_DOOR, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let key = s.find_on_battlefield(P0, &KEY_TO_THE_SIDE_DOOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blocker = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            key,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn key_to_the_side_door_draws_two_for_a_legendary_card_named_like_your_legend() {
    // "{1}, {T}, Discard a legendary card with the same name as a legendary
    // permanent you control: Draw two cards."
    let s = Scenario::new()
        .battlefield(P0, &[KEY_TO_THE_SIDE_DOOR, BILBO_LUCKWEARER_BURGLARS_PLOT])
        .hand(
            P0,
            &[
                BILBO_LUCKWEARER_BURGLARS_PLOT,
                BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE,
            ],
        )
        .library(P0, &[OPT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let key = s.find_on_battlefield(P0, &KEY_TO_THE_SIDE_DOOR).unwrap();
    let i = activated_index(&s, key, 1);
    let discard = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    let other_bilbo = s
        .find_in_hand(P0, &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE)
        .unwrap();
    assert!(activate(&s, P0, key, i, vec![], discard(other_bilbo)).is_err());
    let same = s.find_in_hand(P0, &BILBO_LUCKWEARER_BURGLARS_PLOT).unwrap();
    let s = resolve_top(&activate(&s, P0, key, i, vec![], discard(same)).unwrap());
    assert!(
        s.find_in_graveyard(P0, &BILBO_LUCKWEARER_BURGLARS_PLOT)
            .is_some()
    );
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn my_precious_grants_hexproof_and_unblockability_and_equips_for_life() {
    // "Equipped creature has hexproof and can't be blocked. Equip—{2}, Pay
    // 2 life."
    let s = Scenario::new()
        .battlefield(P0, &[MY_PRECIOUS_ALLURE_OF_POWER, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let precious = s
        .find_on_battlefield(P0, &MY_PRECIOUS_ALLURE_OF_POWER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Hexproof));
    let i = equip_index(&s, precious);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            precious,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.object(precious).unwrap().attached_to, Some(bear));
    assert!(s.has_keyword(bear, Keyword::Hexproof));

    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MY_PRECIOUS_ALLURE_OF_POWER, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

#[test]
fn allure_of_power_sacrifices_a_creature_to_draw_two() {
    // "Allure of Power {1}{B}: As an additional cost to cast this spell,
    // sacrifice a creature. Draw two cards."
    let s = Scenario::new()
        .hand(P0, &[MY_PRECIOUS_ALLURE_OF_POWER])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[OPT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &MY_PRECIOUS_ALLURE_OF_POWER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(cast_adventure(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    exiled(&s, &MY_PRECIOUS_ALLURE_OF_POWER);
}

#[test]
fn orcrist_pumps_and_makes_treasures_for_creatures_of_the_chosen_type() {
    // "Equipped creature gets +2/+2 and has trample. Whenever equipped
    // creature deals combat damage to a player, choose a creature type.
    // Create a Treasure token for each creature you control of that type."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, SERRA_ANGEL])
        .attached(P0, &ORCRIST_GOBLIN_CLEAVER, P0, &SERRA_ANGEL)
        .step(Step::DeclareAttackers)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(6), Some(6)));
    assert!(s.has_keyword(angel, Keyword::Trample));
    let s = attack_unblocked(&s, &[angel]);
    assert_eq!(s.player(P1).life, 14);
    let s = resolve_top(&s);
    let s = name(&s, P0, "Bear");
    let treasures = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 2);
}

#[test]
fn sting_gets_hone_counters_for_the_opponents_creatures_and_attaches() {
    // "Flash. When Sting enters, put a hone counter on Sting for each
    // creature target opponent controls. Attach Sting to up to one target
    // creature you control."
    let s = Scenario::new()
        .hand(P0, &[STING_BILBOS_SWORD])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STING_BILBOS_SWORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1), Target::Object(bear)]);
    let s = resolve_top(&s);
    let sting = s.find_on_battlefield(P0, &STING_BILBOS_SWORD).unwrap();
    assert_eq!(s.object(sting).unwrap().counter(&CounterKind::hone()), 2);
    assert_eq!(s.object(sting).unwrap().attached_to, Some(bear));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
}

/// Casts The Black Arrow and resolves its enters trigger at `target`.
fn black_arrow_at(s: &GameState, target: Target) -> GameState {
    let s = resolve_top(&cast(s, P0, &THE_BLACK_ARROW, vec![], Payment::from_pool()));
    resolve_top(&choose_targets(&s, P0, vec![target]))
}

#[test]
fn the_black_arrow_destroys_a_dragon_it_damages() {
    // "Flash. When The Black Arrow enters, it deals 1 damage to any target.
    // If a Dragon is dealt damage this way, destroy it."
    let s = Scenario::new()
        .hand(P0, &[THE_BLACK_ARROW])
        .battlefield(P1, &[SHIVAN_DRAGON, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();

    let at_dragon = black_arrow_at(&s, Target::Object(dragon));
    assert!(at_dragon.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none());
    assert!(at_dragon.find_in_graveyard(P1, &SHIVAN_DRAGON).is_some());
    let arrow = at_dragon.find_on_battlefield(P0, &THE_BLACK_ARROW).unwrap();
    assert!(at_dragon.has_keyword(arrow, Keyword::Flash));

    let at_bear = black_arrow_at(&s, Target::Object(bear));
    assert_eq!(at_bear.object(bear).unwrap().damage, 1, "not a Dragon");
    assert!(at_bear.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());

    let at_player = black_arrow_at(&s, Target::Player(P1));
    assert_eq!(at_player.player(P1).life, 19);
    assert!(at_player.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());
}

#[test]
fn the_black_arrow_gives_plus_one_and_reach() {
    // "Equipped creature gets +1/+1 and has reach. Equip {1}"
    let s = Scenario::new()
        .battlefield(P0, &[THE_BLACK_ARROW, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let arrow = s.find_on_battlefield(P0, &THE_BLACK_ARROW).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Reach));
    let i = equip_index(&s, arrow);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            arrow,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Reach));
}

#[test]
fn thrors_map_finds_a_basic_land_and_loots() {
    // "When Thrór's Map enters, search your library for a basic land card,
    // reveal it, put it into your hand, then shuffle. {2}, {T}: Draw a card,
    // then discard a card."
    let s = Scenario::new()
        .hand(P0, &[THRORS_MAP])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THRORS_MAP,
        vec![],
        Payment::from_pool(),
    )));
    let forest = in_library(&s, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[THRORS_MAP])
        .hand(P0, &[FOREST])
        .library(P0, &[OPT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let map = s.find_on_battlefield(P0, &THRORS_MAP).unwrap();
    let i = activated_index(&s, map, 0);
    let s = resolve_top(&activate(&s, P0, map, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn well_worn_spatula_gains_life_and_pumps() {
    // "When this Equipment enters, you gain 2 life. Equipped creature gets
    // +1/+1. Equip {1}"
    let s = Scenario::new()
        .hand(P0, &[WELL_WORN_SPATULA])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WELL_WORN_SPATULA,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
    let spatula = s.find_on_battlefield(P0, &WELL_WORN_SPATULA).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = equip_index(&s, spatula);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spatula,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

/// Dwarven Mattock: "target Dwarf you control" can be a noncreature Dwarf
/// permanent (it just stays unattached, rule 301.5c).
#[test]
fn dwarven_mattock_can_target_a_noncreature_dwarf() {
    let s = Scenario::new()
        .hand(P0, &[DWARVEN_MATTOCK])
        .battlefield(P0, &[FIRDOCH_CORE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DWARVEN_MATTOCK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(core)]));
    let mattock = s.find_on_battlefield(P0, &DWARVEN_MATTOCK).unwrap();
    assert_eq!(s.object(mattock).unwrap().attached_to, None);
}
