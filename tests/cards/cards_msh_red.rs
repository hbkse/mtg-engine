//! Marvel Super Heroes (MSH) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn red_on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn red_resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn red_act(s: &GameState, action: GameAction) -> GameState {
    apply(s, action, &ApplyFlags::NONE).unwrap_or_else(|e| panic!("{e}"))
}

fn red_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Avengers Disassembled, both modes: 3 damage to each creature, and a
/// land destroyed whose controller may search for a basic land.
#[test]
fn avengers_disassembled_does_both() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, FOREST, SAVANNAH_LIONS])
        .library(P1, &[PLAINS])
        .hand(P0, &[AVENGERS_DISASSEMBLED])
        .mana(P0, ManaType::Red, 3)
        .build();
    let forest = red_on_bf(&s, P1, &FOREST);
    let angel = red_on_bf(&s, P1, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &AVENGERS_DISASSEMBLED).unwrap();
    let s = resolve_top(&red_act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(forest)])
            .modes(vec![0, 1])
            .build(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let s = option(&s, P1, 1);
    let plains = s.player(P1).library[0];
    let s = choose(&s, P1, vec![plains]);
    let plains = red_on_bf(&s, P1, &PLAINS);
    assert!(s.object(plains).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL) == Some(angel));
}

/// ... or just one.
#[test]
fn avengers_disassembled_one_mode() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[AVENGERS_DISASSEMBLED])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &AVENGERS_DISASSEMBLED).unwrap();
    let s = resolve_top(&red_act(
        &s,
        GameAction::cast(P0, card).modes(vec![0]).build(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.pending.is_none());
}

/// Crimson Operative exiles the top card, playable; prowess.
#[test]
fn crimson_operative_exiles_a_card_to_play() {
    let s = Scenario::new()
        .hand(P0, &[CRIMSON_OPERATIVE])
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRIMSON_OPERATIVE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let operative = red_on_bf(&s, P0, &CRIMSON_OPERATIVE);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = red_resolve_all(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.power(operative), Some(4), "prowess");
}

/// Death to Our Enemies: a noncreature spell makes a tapped Treasure and a
/// plan counter; the fourth sacrifices it, and it deals 7 damage divided
/// among one or two targets.
#[test]
fn death_to_our_enemies_plans_then_divides_seven_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_TO_OUR_ENEMIES, MOUNTAIN])
        .counters(
            P0,
            &DEATH_TO_OUR_ENEMIES,
            CounterKind::Named("plan".into()),
            3,
        )
        .battlefield(P1, &[BEAR_CUB, RUNE_SCARRED_DEMON])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let mountain = red_on_bf(&s, P0, &MOUNTAIN);
    let bear = red_on_bf(&s, P1, &BEAR_CUB);
    let demon = red_on_bf(&s, P1, &RUNE_SCARRED_DEMON);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(demon)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    let treasure = s
        .find_on_battlefield_named(P0, "Treasure Token")
        .expect("a Treasure");
    assert!(s.object(treasure).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &DEATH_TO_OUR_ENEMIES).is_some());
    let mut three = vec![Target::Object(demon); 4];
    three.extend([Target::Object(bear), Target::Player(P1), Target::Player(P1)]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: three
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "at most two targets"
    );
    let mut two = vec![Target::Object(demon); 5];
    two.extend([Target::Player(P1); 2]);
    let s = red_resolve_all(&choose_targets(&s, P0, two));
    assert!(
        s.find_in_graveyard(P1, &RUNE_SCARRED_DEMON).is_some(),
        "5 + 3"
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 18);
}

fn evils_thrall_steals(villain: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(villain))
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[EVILS_THRALL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = red_on_bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EVILS_THRALL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
    advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep)
}

/// Evil's Thrall: until end of turn, with a Villain of equal mana value.
#[test]
fn evils_thrall_steals_until_end_of_turn() {
    let s = evils_thrall_steals(&LOKI_LAUFEYSON);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB);
    assert!(bear.is_some(), "back to its owner");
}

/// ... until the end of your next turn with a Villain of greater mana value.
#[test]
fn evils_thrall_steals_longer_with_a_bigger_villain() {
    let s = evils_thrall_steals(&FIN_FANG_FOOM);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Fin Fang Foom copies a spell that targets an artifact or land, and
/// grows; a spell targeting only a creature doesn't count.
#[test]
fn fin_fang_foom_copies_spells_targeting_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[FIN_FANG_FOOM])
        .battlefield(P1, &[BASILISK_COLLAR, BASILISK_COLLAR, BEAR_CUB])
        .hand(P0, &[HULK_SMASH, LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let foom = red_on_bf(&s, P0, &FIN_FANG_FOOM);
    let bear = red_on_bf(&s, P1, &BEAR_CUB);
    let collars = s.find_all_on_battlefield(P1, &BASILISK_COLLAR);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
    let s = resolve_top(&s);
    let s = cast_mode(
        &s,
        P0,
        &HULK_SMASH,
        vec![Target::Object(collars[0])],
        Payment::from_pool(),
        Some(0),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(collars[1])]);
    let s = red_resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &BASILISK_COLLAR).is_none());
    assert_eq!(red_plus(&s, foom), 2);
}

/// Hawkeye's Bow: +1/+0 and reach; when the creature taps, 1 damage to
/// each opponent.
#[test]
fn hawkeyes_bow_pings_when_equipped_creature_taps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HAWKEYES_BOW, P0, &BEAR_CUB)
        .build();
    let bear = red_on_bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Reach));
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Hawkeye, Master Marksman: "Whenever Hawkeye becomes tapped, you may pay
/// {1} up to three times. When you do, choose up to that many —" (rules
/// 603.12a, 700.2d): paying twice, Net and Explosive.
#[test]
fn hawkeye_pays_twice_for_two_trick_arrows() {
    let s = Scenario::new()
        .battlefield(P0, &[HAWKEYE_MASTER_MARKSMAN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .build();
    let hawkeye = s.find_on_battlefield(P0, &HAWKEYE_MASTER_MARKSMAN).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[hawkeye], P1);
    assert_eq!(s.stack.len(), 1, "it became tapped attacking");
    let s = resolve_top(&s);
    // Not at all, once, twice or three times.
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
    let s = option(&s, P0, 2);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let s = option(&option(&s, P0, 0), P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.cant_block(bear));
}

/// Hawkeye, Young Avenger: noncombat damage to an opponent or their
/// permanents gets +X, X his power; to your own creature it doesn't.
#[test]
fn hawkeye_young_avenger_adds_his_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HAWKEYE_YOUNG_AVENGER, SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_STRIKE, LIGHTNING_STRIKE, LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let mine = red_on_bf(&s, P0, &SERRA_ANGEL);
    let theirs = red_on_bf(&s, P1, &SERRA_ANGEL);
    let strike = |s: &GameState, target| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_STRIKE,
            vec![target],
            Payment::from_pool(),
        ))
    };
    let s = strike(&s, Target::Player(P1));
    assert_eq!(s.player(P1).life, 15);
    let s = strike(&s, Target::Object(theirs));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s = strike(&s, Target::Object(mine));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Hex Magic: exile the hand, draw that many, and the exiled cards stay
/// playable.
#[test]
fn hex_magic_swaps_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[HEX_MAGIC, MOUNTAIN, BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HEX_MAGIC, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = red_act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Hire a Crew: a Villain token, then everyone gets +1/+0.
#[test]
fn hire_a_crew_makes_a_villain_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HIRE_A_CREW])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = red_on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &HIRE_A_CREW, vec![], Payment::from_pool()));
    let villain = red_on_bf(&s, P0, &cards::token_ids::VILLAIN);
    assert_eq!(s.power(villain), Some(3));
    assert!(s.has_keyword(villain, Keyword::Menace));
    assert_eq!(s.power(bear), Some(3));
}

/// HULK SMASH!: one mode ...
#[test]
fn hulk_smash_bites() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HULK_SMASH])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = red_on_bf(&s, P0, &SERRA_ANGEL);
    let theirs = red_on_bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HULK_SMASH,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// ... both with teamwork; a noncreature artifact only.
#[test]
fn hulk_smash_with_teamwork_does_both() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL, BASILISK_COLLAR])
        .hand(P0, &[HULK_SMASH])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = red_on_bf(&s, P0, &SERRA_ANGEL);
    let theirs = red_on_bf(&s, P1, &SERRA_ANGEL);
    let collar = red_on_bf(&s, P1, &BASILISK_COLLAR);
    let card = s.find_in_hand(P0, &HULK_SMASH).unwrap();
    let teamwork = Payment {
        additional: vec![AdditionalCost::Teamwork(vec![mine])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&red_act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Object(collar),
                Target::Object(mine),
                Target::Object(theirs),
            ])
            .payment(teamwork)
            .modes(vec![0, 1])
            .build(),
    ));
    assert!(s.find_on_battlefield(P1, &BASILISK_COLLAR).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Human Torch pings an opponent for each card drawn, with another Hero.
#[test]
fn human_torch_pings_on_draws_with_another_hero() {
    let base = Scenario::new()
        .battlefield(P0, &[HUMAN_TORCH_JOHNNY_STORM])
        .hand(P0, &[VISIONS_OF_VILLAINY])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 3);
    let s = base.clone().build();
    let s = red_resolve_all(&cast(
        &s,
        P0,
        &VISIONS_OF_VILLAINY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20, "no other Hero");
    let s = base.battlefield(P0, &[BRAVE_BRAWLER]).build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &VISIONS_OF_VILLAINY,
        vec![],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn human_torch_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMAN_TORCH_JOHNNY_STORM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let torch = red_on_bf(&s, P0, &HUMAN_TORCH_JOHNNY_STORM);
    let i = ability_index(&s, torch, "Power-up");
    let s = resolve_top(&activate(&s, P0, torch, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(red_plus(&s, torch), 3);
    assert!(s.has_keyword(torch, Keyword::Flying));
}

/// HYDRA Assault Robot pings when a Villain or an artifact enters, not a
/// Bear.
#[test]
fn hydra_assault_robot_pings_on_villains_and_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[HYDRA_ASSAULT_ROBOT])
        .hand(P0, &[BEAR_CUB, LOKI_LAUFEYSON, HAWKEYES_BOW])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let mut s = resolve_top(&cast(&s, P0, &LOKI_LAUFEYSON, vec![], Payment::from_pool()));
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let mut s = resolve_top(&cast(&s, P0, &HAWKEYES_BOW, vec![], Payment::from_pool()));
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Iron Fist gains a punch when a spell targets a creature you control.
#[test]
fn iron_fist_punches_after_a_spell_targets_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_FIST_LIVING_WEAPON])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let fist = red_on_bf(&s, P0, &IRON_FIST_LIVING_WEAPON);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(fist)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = red_resolve_all(&s);
    // The trigger's text quotes the granted ability's: find the activated one.
    let i = s
        .abilities_of(fist)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("the granted ability");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            fist,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 15);
}

/// Jessica Jones exiles as many cards as her power, playable this turn,
/// and gets a stun counter.
#[test]
fn jessica_jones_exiles_her_power_in_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[JESSICA_JONES_PRIVATE_EYE])
        .library(P0, &[MOUNTAIN, LIGHTNING_BOLT, ISLAND])
        .build();
    let jessica = red_on_bf(&s, P0, &JESSICA_JONES_PRIVATE_EYE);
    let i = ability_index(&s, jessica, "Exile the top X");
    let s = resolve_top(&activate(&s, P0, jessica, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(
        s.object(jessica)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        1
    );
    let mountain = exiled(&s, &MOUNTAIN);
    let s = red_act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// K'un-Lun Warrior: sacrifice an artifact or discard a card to draw.
#[test]
fn kun_lun_warrior_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[BASILISK_COLLAR])
        .hand(P0, &[KUN_LUN_WARRIOR, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KUN_LUN_WARRIOR,
        vec![],
        Payment::from_pool(),
    )));
    let collar = red_on_bf(&s, P0, &BASILISK_COLLAR);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 1);
    let sacrificed = choose(&s, P0, vec![collar]);
    assert!(sacrificed.find_in_graveyard(P0, &BASILISK_COLLAR).is_some());
    assert!(sacrificed.find_in_hand(P0, &ISLAND).is_some());
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let discarded = choose(&s, P0, vec![cub]);
    assert!(discarded.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(discarded.find_in_hand(P0, &ISLAND).is_some());
}

/// Kree Sentinel: reach, and basic landcycling {2}.
#[test]
fn kree_sentinel_landcycles() {
    let s = Scenario::new()
        .battlefield(P0, &[KREE_SENTINEL])
        .hand(P0, &[KREE_SENTINEL])
        .library(P0, &[SAVANNAH_LIONS, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let on_board = red_on_bf(&s, P0, &KREE_SENTINEL);
    assert!(s.has_keyword(on_board, Keyword::Reach));
    let sentinel = s.find_in_hand(P0, &KREE_SENTINEL).unwrap();
    let i = s
        .abilities_of(sentinel)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, sentinel, i, vec![], Payment::from_pool()).unwrap());
    let mountain = s.player(P0).library[1];
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &KREE_SENTINEL).is_some());
}

#[test]
fn lightning_strike_deals_three() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Loki Laufeyson copies the next instant or sorcery with mana value at
/// most his power this turn; a bigger one doesn't use it up.
#[test]
fn loki_laufeyson_copies_a_small_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LOKI_LAUFEYSON])
        .hand(P0, &[HEX_MAGIC, LIGHTNING_STRIKE])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let loki = red_on_bf(&s, P0, &LOKI_LAUFEYSON);
    let i = ability_index(&s, loki, "{1}, {T}");
    let s = resolve_top(&activate(&s, P0, loki, i, vec![], Payment::from_pool()).unwrap());
    // Hex Magic (mana value 3) exiles the Strike: cast Strike first.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "copied");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = red_resolve_all(&s);
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn loki_laufeyson_ignores_a_bigger_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LOKI_LAUFEYSON])
        .hand(P0, &[HEX_MAGIC])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let loki = red_on_bf(&s, P0, &LOKI_LAUFEYSON);
    let i = ability_index(&s, loki, "{1}, {T}");
    let s = resolve_top(&activate(&s, P0, loki, i, vec![], Payment::from_pool()).unwrap());
    let s = cast(&s, P0, &HEX_MAGIC, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "mana value 3 is more than his power");
}

#[test]
fn loki_laufeyson_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[LOKI_LAUFEYSON])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let loki = red_on_bf(&s, P0, &LOKI_LAUFEYSON);
    let i = ability_index(&s, loki, "Power-up");
    let s = resolve_top(&activate(&s, P0, loki, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(loki), Some(4));
}

/// Machinesmith Automaton grows when another artifact enters, not a
/// creature; trample.
#[test]
fn machinesmith_automaton_grows_on_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[MACHINESMITH_AUTOMATON])
        .hand(P0, &[BASILISK_COLLAR, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bot = red_on_bf(&s, P0, &MACHINESMITH_AUTOMATON);
    assert!(s.has_keyword(bot, Keyword::Trample));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a creature isn't an artifact");
    let s = resolve_top(&cast(
        &s,
        P0,
        &BASILISK_COLLAR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(red_plus(&s, bot), 1);
}

fn misty_knight_activation(s: &GameState, discard: ObjectId) -> GameState {
    let misty = red_on_bf(s, P0, &MISTY_KNIGHT_HERO_FOR_HIRE);
    let i = ability_index(s, misty, "Discard a card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(discard)],
        ..Payment::from_pool()
    };
    resolve_top(&activate(s, P0, misty, i, vec![], payment).unwrap())
}

/// Misty Knight draws one card for her own discard ...
#[test]
fn misty_knight_draws_for_her_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTY_KNIGHT_HERO_FOR_HIRE])
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = misty_knight_activation(&s, island);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// ... and for every card discarded earlier this turn.
#[test]
fn misty_knight_counts_earlier_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTY_KNIGHT_HERO_FOR_HIRE])
        .hand(P0, &[VISION_OF_LOVE, ISLAND])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &VISION_OF_LOVE, vec![], Payment::from_pool()));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
    let forest = s.player(P0).hand[0];
    let s = misty_knight_activation(&s, forest);
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "two discards this turn: two cards"
    );
}

/// Mjölnir: 4 damage to up to one creature as it enters.
#[test]
fn mjolnir_strikes_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MJOLNIR_HAMMER_OF_THOR, MJOLNIR_HAMMER_OF_THOR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = red_on_bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MJOLNIR_HAMMER_OF_THOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Equip worthy: a legendary non-Villain red or white creature only; the
/// equipped creature deals double damage.
#[test]
fn mjolnir_equips_the_worthy_and_doubles_damage() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MJOLNIR_HAMMER_OF_THOR, QUICKSILVER_BRASH_BLUR, RED_HULK],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hammer = red_on_bf(&s, P0, &MJOLNIR_HAMMER_OF_THOR);
    let quicksilver = red_on_bf(&s, P0, &QUICKSILVER_BRASH_BLUR);
    let hulk = red_on_bf(&s, P0, &RED_HULK);
    let i = s
        .abilities_of(hammer)
        .iter()
        .position(|a| matches!(a, Ability::EquipQuality { .. }))
        .unwrap();
    let equip = |target| {
        activate(
            &s,
            P0,
            hammer,
            i,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    let options =
        queries::target_options(&s, P0, &queries::TargetQuery::ability(hammer, i)).unwrap();
    assert_eq!(
        options[0].description,
        "target legendary non-Villain red or white creature you control"
    );
    assert!(equip(hulk).is_err(), "a Villain isn't worthy");
    let s = resolve_top(&equip(quicksilver).unwrap());
    assert_eq!(s.object(hammer).unwrap().attached_to, Some(quicksilver));
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[quicksilver], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18, "1 damage doubled");
}

/// Mjölnir from hand: discard it for 2 damage to each creature.
#[test]
fn mjolnir_is_discarded_to_sweep() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MJOLNIR_HAMMER_OF_THOR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hammer = s.find_in_hand(P0, &MJOLNIR_HAMMER_OF_THOR).unwrap();
    let angel = red_on_bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, hammer, "Discard this card");
    let s = resolve_top(&activate(&s, P0, hammer, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &MJOLNIR_HAMMER_OF_THOR).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Photon Blast Barrage is copied X times, each copy with its own target.
#[test]
fn photon_blast_barrage_copies_itself_x_times() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P0, &[PHOTON_BLAST_BARRAGE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = red_on_bf(&s, P1, &BEAR_CUB);
    let lions = red_on_bf(&s, P1, &SAVANNAH_LIONS);
    let angel = red_on_bf(&s, P1, &SERRA_ANGEL);
    let s = cast_x(
        &s,
        P0,
        &PHOTON_BLAST_BARRAGE,
        vec![Target::Object(angel)],
        2,
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    let mut new_targets = vec![bear, lions].into_iter();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(_) => choose_targets(&s, P0, vec![Target::Object(new_targets.next().unwrap())]),
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.object(bear).unwrap().damage, 1);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 1);
}

/// Quicksilver: haste; power-up gives a +1/+1 and a double strike counter.
#[test]
fn quicksilver_powers_up_with_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[QUICKSILVER_BRASH_BLUR])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let quicksilver = red_on_bf(&s, P0, &QUICKSILVER_BRASH_BLUR);
    assert!(s.has_keyword(quicksilver, Keyword::Haste));
    assert!(!s.has_keyword(quicksilver, Keyword::DoubleStrike));
    let i = ability_index(&s, quicksilver, "Power-up");
    let s = resolve_top(&activate(&s, P0, quicksilver, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(quicksilver), Some(2));
    assert!(s.has_keyword(quicksilver, Keyword::DoubleStrike));
}

/// Red Hulk, dealt damage, gets a counter, then deals damage equal to his
/// counters to any other target.
#[test]
fn red_hulk_hits_back_when_damaged() {
    let s = Scenario::new()
        .battlefield(P0, &[RED_HULK])
        .hand(P0, &[LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hulk = red_on_bf(&s, P0, &RED_HULK);
    assert!(s.has_keyword(hulk, Keyword::Reach));
    assert!(s.has_keyword(hulk, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(hulk)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(red_plus(&s, hulk), 1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(hulk)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "any other target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}

/// ... but not once lethal damage has killed him: no counter, no "when you
/// do".
#[test]
fn red_hulk_dead_does_not_hit_back() {
    let s = Scenario::new()
        .battlefield(P0, &[RED_HULK])
        .hand(P0, &[TRUCK_TOSS, LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let hulk = red_on_bf(&s, P0, &RED_HULK);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRUCK_TOSS,
        vec![Target::Object(hulk)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "enrage");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Object(hulk)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &RED_HULK).is_some());
    let s = red_resolve_all(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
}

fn repulsor_blast_cast(teamwork: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[REPULSOR_BLAST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let mine = red_on_bf(&s, P0, &SERRA_ANGEL);
    let theirs = red_on_bf(&s, P1, &SERRA_ANGEL);
    let payment = if teamwork {
        Payment {
            additional: vec![AdditionalCost::Teamwork(vec![mine])],
            ..Payment::from_pool()
        }
    } else {
        Payment::from_pool()
    };
    resolve_top(&cast(
        &s,
        P0,
        &REPULSOR_BLAST,
        vec![Target::Object(theirs)],
        payment,
    ))
}

/// Repulsor Blast: 5 damage to the creature; with teamwork, 2 more to its
/// controller.
#[test]
fn repulsor_blast_hits_the_controller_with_teamwork() {
    let s = repulsor_blast_cast(false);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 20);
    let s = repulsor_blast_cast(true);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).life, 18);
}

/// The Scarlet Witch: instants and sorceries of mana value 4 or more cost
/// {X} less, X her power; smaller ones don't.
#[test]
fn scarlet_witch_discounts_big_spells() {
    let base = Scenario::new()
        .hand(P0, &[TRUCK_TOSS, LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 2);
    let s = base.clone().build();
    assert!(
        try_cast(
            &s,
            P0,
            &TRUCK_TOSS,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = base.battlefield(P0, &[THE_SCARLET_WITCH]).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRUCK_TOSS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_STRIKE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "no mana left, and no discount below 4"
    );
}

fn speed_cast_strike(pay_it: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SPEED_YOUNG_AVENGER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let speed = red_on_bf(&s, P0, &SPEED_YOUNG_AVENGER);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, pay_it.then(Payment::from_pool));
    let s = if pay_it {
        resolve_top(&choose_targets(&s, P0, vec![Target::Object(speed)]))
    } else {
        s
    };
    let s = red_resolve_all(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[speed], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Speed: pay {1} when you cast a noncreature spell, and a creature with
/// haste can't be blocked except by creatures with haste ...
#[test]
fn speed_makes_a_hasty_creature_evasive() {
    let s = speed_cast_strike(true);
    let speed = red_on_bf(&s, P0, &SPEED_YOUNG_AVENGER);
    let bear = red_on_bf(&s, P1, &BEAR_CUB);
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: speed,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

/// ... unless you decline to pay.
#[test]
fn speed_unpaid_can_be_blocked() {
    let s = speed_cast_strike(false);
    let speed = red_on_bf(&s, P0, &SPEED_YOUNG_AVENGER);
    let bear = red_on_bf(&s, P1, &BEAR_CUB);
    block(&s, P1, bear, speed);
}

#[test]
fn stark_industries_executive_makes_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[STARK_INDUSTRIES_EXECUTIVE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let exec = red_on_bf(&s, P0, &STARK_INDUSTRIES_EXECUTIVE);
    let i = ability_index(&s, exec, "Treasure");
    let s = resolve_top(&activate(&s, P0, exec, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &cards::token_ids::TREASURE)
            .is_some()
    );
}

/// Super Speed: flash; first strike as it enters; +1/+0 and haste.
#[test]
fn super_speed_hastes_and_first_strikes() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P1, 1)
        .hand(P0, &[SUPER_SPEED])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = red_on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPER_SPEED,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(bear, Keyword::FirstStrike));
    assert!(s.has_keyword(bear, Keyword::Haste));
}

fn team_tactics_cast(teamwork: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[TEAM_TACTICS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = red_on_bf(&s, P0, &BEAR_CUB);
    let lions = red_on_bf(&s, P0, &SAVANNAH_LIONS);
    let payment = if teamwork {
        Payment {
            additional: vec![AdditionalCost::Teamwork(vec![lions])],
            ..Payment::from_pool()
        }
    } else {
        Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEAM_TACTICS,
        vec![Target::Object(bear)],
        payment,
    ));
    (s, bear)
}

/// Team Tactics: double strike; trample too with teamwork.
#[test]
fn team_tactics_adds_trample_with_teamwork() {
    let (s, bear) = team_tactics_cast(false);
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bear, Keyword::Trample));
    let (s, bear) = team_tactics_cast(true);
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

/// Thor exiles an instant from your graveyard, playable; noncreature spells
/// make him deal damage equal to their mana value.
#[test]
fn thor_replays_a_spell_and_strikes() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_STRIKE])
        .hand(P0, &[THOR_GOD_OF_THUNDER])
        .mana(P0, ManaType::Red, 7)
        .build();
    let strike = s.find_in_graveyard(P0, &LIGHTNING_STRIKE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOR_GOD_OF_THUNDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(strike)]));
    let thor = red_on_bf(&s, P0, &THOR_GOD_OF_THUNDER);
    assert!(s.has_keyword(thor, Keyword::Flying));
    let strike = exiled(&s, &LIGHTNING_STRIKE);
    let s = cast_from(
        &s,
        P0,
        strike,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = red_resolve_all(&s);
    assert_eq!(s.player(P1).life, 15, "3 from the Strike, 2 from Thor");
}

/// Truck Toss costs {2} less with a Vehicle.
#[test]
fn truck_toss_is_cheaper_with_a_vehicle() {
    let base = Scenario::new()
        .hand(P0, &[TRUCK_TOSS])
        .mana(P0, ManaType::Red, 2);
    let s = base.clone().build();
    assert!(
        try_cast(
            &s,
            P0,
            &TRUCK_TOSS,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = base.battlefield(P0, &[MOBILIZER_MECH]).build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRUCK_TOSS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
}

/// Vision of Love: sacrifice an artifact or discard a card to draw two;
/// or not.
#[test]
fn vision_of_love_draws_two_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BASILISK_COLLAR])
        .hand(P0, &[VISION_OF_LOVE, ISLAND])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &VISION_OF_LOVE, vec![], Payment::from_pool()));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 1);
    let collar = red_on_bf(&s, P0, &BASILISK_COLLAR);
    let sacrificed = choose(&s, P0, vec![collar]);
    assert!(sacrificed.find_in_graveyard(P0, &BASILISK_COLLAR).is_some());
    assert_eq!(sacrificed.player(P0).hand.len(), 3);
}

#[test]
fn volcanic_villain_powers_up() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLCANIC_VILLAIN])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let villain = red_on_bf(&s, P0, &VOLCANIC_VILLAIN);
    assert!(s.has_keyword(villain, Keyword::Haste));
    let i = ability_index(&s, villain, "Power-up");
    let s = resolve_top(&activate(&s, P0, villain, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(villain), Some(5));
}

/// Wonder Man, Hollywood Hero: each power-up ability of permanents its
/// controller controls can be activated an additional time (rule
/// 702.193a's "only once" is twice), his own included.
#[test]
fn wonder_man_allows_a_second_power_up() {
    let s = Scenario::new()
        .battlefield(P0, &[WONDER_MAN_HOLLYWOOD_HERO, BRAVE_BRAWLER])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 12)
        .build();
    let brawler = s.find_on_battlefield(P0, &BRAVE_BRAWLER).unwrap();
    let power_up = |s: &GameState| activate(s, P0, brawler, 1, vec![], Payment::from_pool());
    let s = resolve_top(&power_up(&s).unwrap());
    let s = resolve_top(&power_up(&s).unwrap());
    assert_eq!(s.power(brawler), Some(6));
    assert!(power_up(&s).is_err(), "twice at most");
}
