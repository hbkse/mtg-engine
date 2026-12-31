//! Behaviour tests for the red cards of the core sets (Alpha to Core Set
//! 2021): each test puts the card in a position and checks it does what its
//! oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

/// The amounts of the `SourceDealtDamage` events recorded since `first`
/// (one per source per simultaneous damage event, rule 120.3).
fn source_damage_since(s: &GameState, first: usize) -> Vec<u32> {
    s.history.this_turn[first..]
        .iter()
        .filter_map(|e| match e {
            GameEvent::SourceDealtDamage { amount, .. } => Some(*amount as u32),
            _ => None,
        })
        .collect()
}

/// Passes until the declare attackers decision.
fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Passes until something is on the stack in `step`.
fn to_trigger_in(s: &GameState, step: Step) -> GameState {
    advance_until(s, |s| s.turn.step == step && !s.stack.is_empty())
}

#[test]
fn abbot_of_keral_keep_exiles_the_top_card_to_play_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[ABBOT_OF_KERAL_KEEP])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABBOT_OF_KERAL_KEEP,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Prowess: a noncreature spell pumps it.
    let s = Scenario::new()
        .battlefield(P0, &[ABBOT_OF_KERAL_KEEP])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let abbot = bf(&s, P0, &ABBOT_OF_KERAL_KEEP);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(abbot), Some(3));
    assert_eq!(s.toughness(abbot), Some(2));
}

#[test]
fn academy_raider_may_rummage_after_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ACADEMY_RAIDER])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let raider = bf(&s, P0, &ACADEMY_RAIDER);
    assert!(s.has_keyword(raider, Keyword::Intimidate));
    let s = attack(&to_attackers(&s), P0, &[raider], P1);
    let s = to_trigger_in(&s, Step::CombatDamage);
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&s, P0, vec![forest]);
    assert!(in_graveyard(&yes, P0, &FOREST));
    assert!(yes.find_in_hand(P0, &ISLAND).is_some());
    let no = choose(&s, P0, vec![]);
    assert!(no.find_in_hand(P0, &FOREST).is_some());
    assert!(no.find_in_hand(P0, &ISLAND).is_none());
}

#[test]
fn act_of_treason_steals_untaps_and_hastes() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[ACT_OF_TREASON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACT_OF_TREASON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let o = s.object(bear).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn act_on_impulse_lets_you_play_the_top_three() {
    let s = Scenario::new()
        .hand(P0, &[ACT_ON_IMPULSE])
        .library(P0, &[FOREST, LIGHTNING_BOLT, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ACT_ON_IMPULSE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).library.len(), 1);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn aether_flash_damages_each_entering_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[AETHER_FLASH])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enchantment triggers");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
}

/// "You can't play lands. Sacrifice a land: Draw two cards. Activate only
/// once each turn."
#[test]
fn aggressive_mining_trades_lands_for_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[AGGRESSIVE_MINING, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 5)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let play = GameAction::play_land(P0, forest).build();
    assert!(apply(&s, play, &ApplyFlags::NONE).is_err());
    let mining = bf(&s, P0, &AGGRESSIVE_MINING);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let i = ability_index(&s, mining, "Draw two");
    let sacrifice = |s: &GameState, land: ObjectId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(land)],
            ..Payment::default()
        };
        activate(s, P0, mining, i, vec![], payment)
    };
    let s = resolve_top(&sacrifice(&s, lands[0]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
    assert!(sacrifice(&s, lands[1]).is_err(), "once each turn");
}

#[test]
fn ali_baba_taps_a_wall() {
    let s = Scenario::new()
        .battlefield(P0, &[ALI_BABA])
        .battlefield(P1, &[WALL_OF_JUNK, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let baba = bf(&s, P0, &ALI_BABA);
    let wall = bf(&s, P1, &WALL_OF_JUNK);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, baba, "Tap target Wall");
    assert!(
        activate(
            &s,
            P0,
            baba,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a Bear isn't a Wall"
    );
    let s = activate(
        &s,
        P0,
        baba,
        i,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(wall).unwrap().tapped);
}

#[test]
fn altac_bloodseeker_pumps_when_an_opponents_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAC_BLOODSEEKER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let altac = bf(&s, P0, &ALTAC_BLOODSEEKER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the bear died");
    let s = resolve_top(&s);
    assert_eq!(s.power(altac), Some(4));
    assert_eq!(s.toughness(altac), Some(1));
    assert!(s.has_keyword(altac, Keyword::FirstStrike));
    assert!(s.has_keyword(altac, Keyword::Haste));
}

#[test]
fn altac_bloodseeker_ignores_your_own_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAC_BLOODSEEKER, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

#[test]
fn ambush_party_anaba_bodyguard_and_balduvian_barbarians() {
    let s = Scenario::new()
        .battlefield(P0, &[AMBUSH_PARTY, ANABA_BODYGUARD, BALDUVIAN_BARBARIANS])
        .build();
    let party = bf(&s, P0, &AMBUSH_PARTY);
    assert!(s.has_keyword(party, Keyword::FirstStrike));
    assert!(s.has_keyword(party, Keyword::Haste));
    assert!(s.has_keyword(bf(&s, P0, &ANABA_BODYGUARD), Keyword::FirstStrike));
    let barbarians = bf(&s, P0, &BALDUVIAN_BARBARIANS);
    assert_eq!(s.power(barbarians), Some(3));
    assert_eq!(s.toughness(barbarians), Some(2));
}

#[test]
fn anaba_shaman_pings_any_target() {
    let s = Scenario::new()
        .battlefield(P0, &[ANABA_SHAMAN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shaman = bf(&s, P0, &ANABA_SHAMAN);
    let i = ability_index(&s, shaman, "1 damage to any target");
    let s = activate(
        &s,
        P0,
        shaman,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(shaman).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn anarchist_may_return_a_sorcery_card() {
    let s = Scenario::new()
        .hand(P0, &[ANARCHIST])
        .graveyard(P0, &[ACT_OF_TREASON, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let treason = s.find_in_graveyard(P0, &ACT_OF_TREASON).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(&s, P0, &ANARCHIST, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // An instant isn't a sorcery card.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bolt)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(treason)]));
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &ACT_OF_TREASON).is_some());
    let no = option(&s, P0, 0);
    assert!(in_graveyard(&no, P0, &ACT_OF_TREASON));
}

#[test]
fn ancient_hellkite_pings_only_while_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_HELLKITE, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let hellkite = bf(&s, P0, &ANCIENT_HELLKITE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(MOUNTAIN))
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, hellkite, "Activate only if");
    let ping = |s: &GameState, m: usize| {
        activate(
            s,
            P0,
            hellkite,
            i,
            vec![Target::Object(bear)],
            Payment::tap(&mountains[m..m + 1]),
        )
    };
    assert!(ping(&s, 0).is_err(), "not attacking");
    let s = attack(&to_attackers(&s), P0, &[hellkite], P1);
    let s = resolve_top(&ping(&s, 0).unwrap());
    let s = resolve_top(&ping(&s, 1).unwrap());
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn apex_of_power_exiles_seven_and_adds_ten_mana_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[APEX_OF_POWER])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Red, 10)
        .build();
    let mut s = resolve_top(&cast(&s, P0, &APEX_OF_POWER, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).library.len(), 1);
    if s.pending.is_some() {
        // The color: red is the fourth of white, blue, black, red, green.
        s = option(&s, P0, 3);
    }
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 10);
    // Spells among them may be cast; lands can't be played.
    let forest = exiled(&s, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

#[test]
fn arc_runner_is_sacrificed_at_the_end_step() {
    let s = Scenario::new().battlefield(P0, &[ARC_RUNNER]).build();
    assert!(s.has_keyword(bf(&s, P0, &ARC_RUNNER), Keyword::Haste));
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    assert!(in_graveyard(&s, P0, &ARC_RUNNER));
}

#[test]
fn arcane_teachings_pumps_and_grants_a_pinger() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ARCANE_TEACHINGS, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    let i = ability_index(&s, bear, "1 damage to any target");
    let s = activate(
        &s,
        P0,
        bear,
        i,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn arms_dealer_sacrifices_a_goblin_for_four_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMS_DEALER, COURAGEOUS_GOBLIN, BEAR_CUB])
        .battlefield(P1, &[AMBUSH_PARTY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let dealer = bf(&s, P0, &ARMS_DEALER);
    let goblin = bf(&s, P0, &COURAGEOUS_GOBLIN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let party = bf(&s, P1, &AMBUSH_PARTY);
    let i = ability_index(&s, dealer, "Sacrifice a Goblin");
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            dealer,
            i,
            vec![Target::Object(party)],
            sacrificing(bear)
        )
        .is_err(),
        "a Bear isn't a Goblin"
    );
    let s = activate(
        &s,
        P0,
        dealer,
        i,
        vec![Target::Object(party)],
        sacrificing(goblin),
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &COURAGEOUS_GOBLIN));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &AMBUSH_PARTY));
}

#[test]
fn atog_eats_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ATOG, WALL_OF_JUNK])
        .build();
    let atog = bf(&s, P0, &ATOG);
    let wall = bf(&s, P0, &WALL_OF_JUNK);
    let i = ability_index(&s, atog, "Sacrifice an artifact");
    let s = activate(
        &s,
        P0,
        atog,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(wall)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(atog), Some(3));
    assert_eq!(s.toughness(atog), Some(4));
}

#[test]
fn avaricious_dragon_draws_extra_then_discards_the_hand() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[AVARICIOUS_DRAGON])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .build();
    let s = to_trigger_in(&s, Step::Draw);
    assert_eq!(s.player(P0).hand.len(), 1, "the normal draw");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "an additional card");
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn awaken_the_ancient_makes_a_giant_of_a_mountain() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .attached(P0, &AWAKEN_THE_ANCIENT, P0, &MOUNTAIN)
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let c = s.characteristics(mountain).unwrap();
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Giant"));
    assert!(c.has_subtype("Mountain"));
    assert_eq!(c.colors, vec![Color::Red]);
    assert_eq!(s.power(mountain), Some(7));
    assert_eq!(s.toughness(mountain), Some(7));
    assert!(s.has_keyword(mountain, Keyword::Haste));
}

#[test]
fn balduvian_horde_needs_a_random_discard() {
    let s = Scenario::new()
        .hand(P0, &[BALDUVIAN_HORDE, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALDUVIAN_HORDE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let paid = option(&s, P0, 0);
    assert!(in_graveyard(&paid, P0, &FOREST));
    assert!(paid.find_on_battlefield(P0, &BALDUVIAN_HORDE).is_some());
    let declined = option(&s, P0, 1);
    assert!(in_graveyard(&declined, P0, &BALDUVIAN_HORDE));
    // No card in hand: it can't be paid, so it's sacrificed.
    let s = Scenario::new()
        .hand(P0, &[BALDUVIAN_HORDE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALDUVIAN_HORDE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BALDUVIAN_HORDE));
}

#[test]
fn combust_deals_unpreventable_damage_to_a_white_or_blue_creature() {
    let s = Scenario::new()
        .hand(P0, &[COMBUST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMBUST,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn combust_ignores_prevention_shields() {
    let s = Scenario::new()
        .hand(P0, &[COMBUST])
        .hand(P1, &[REMEDY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &COMBUST,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &REMEDY,
        vec![Target::Object(angel); 5],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn banefire_with_x_five_ignores_prevention() {
    for (x, life) in [(5, 15), (4, 17)] {
        let s = Scenario::new()
            .hand(P0, &[BANEFIRE])
            .battlefield(P1, &[URZAS_ARMOR])
            .mana(P0, ManaType::Red, 6)
            .build();
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &BANEFIRE,
            vec![Target::Player(P1)],
            x,
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).life, life);
    }
}

#[test]
fn rock_hydra_loses_counters_instead_of_taking_damage() {
    let s = Scenario::new()
        .hand(P0, &[ROCK_HYDRA, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ROCK_HYDRA,
        vec![],
        4,
        Payment::from_pool().with_pool(vec![0, 1, 2, 3, 4, 5]),
    ));
    let hydra = s.find_on_battlefield(P0, &ROCK_HYDRA).unwrap();
    assert_eq!(
        s.object(hydra)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    ));
    let o = s.object(hydra).unwrap();
    assert_eq!(o.damage, 0);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 1);
}

#[test]
fn rock_hydra_shields_itself_for_r() {
    let s = Scenario::new()
        .battlefield(P0, &[ROCK_HYDRA])
        .counters(P0, &ROCK_HYDRA, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hydra = s.find_on_battlefield(P0, &ROCK_HYDRA).unwrap();
    let index = ability_index(&s, hydra, "Prevent the next 1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hydra,
            index,
            vec![],
            Payment::from_pool().with_pool(vec![0]),
        )
        .unwrap(),
    );
    // Two counters and the shield: all 3 damage is prevented, but the
    // counters are gone and the 0/0 dies.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &ROCK_HYDRA).is_some());
    assert!(
        !s.continuous_effects
            .iter()
            .any(|e| matches!(e.kind, ContinuousEffectKind::PreventionShield(_))),
        "the shield was used"
    );
}

#[test]
fn fiery_emancipation_triples_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FIERY_EMANCIPATION])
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
    assert_eq!(s.player(P1).life, 11);
}

#[test]
fn alpine_moon_strips_opponents_lands_with_the_chosen_name() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[ALPINE_MOON])
        .battlefield(P1, &[PETRIFIED_HAMLET, FOREST])
        .battlefield(P0, &[PETRIFIED_HAMLET])
        .build();
    let s = resolve_top(&cast(&s, P0, &ALPINE_MOON, vec![], Payment::from_pool()));
    let try_name = |n: &str| {
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: n.into(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_name("Forest").is_err(), "a basic land");
    assert!(try_name("Lightning Bolt").is_err(), "not a land");
    let s = name(&s, P0, "Petrified Hamlet");
    let theirs = s.find_on_battlefield(P1, &PETRIFIED_HAMLET).unwrap();
    let mine = s.find_on_battlefield(P0, &PETRIFIED_HAMLET).unwrap();
    let abilities = |id| s.characteristics(id).unwrap().abilities.clone();
    assert_eq!(abilities(theirs).len(), 1, "only the granted mana ability");
    assert!(abilities(mine).len() > 1, "yours are unaffected");
    let s = act(&s, GameAction::pass(P0));
    let s = apply(
        &s,
        GameAction::activate(P1, theirs, 0)
            .mana_choice(ManaType::Blue)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Blue), 1);
}

// ----- Barrage of Expendables to Borderland Marauder --------------------------

/// Answers a trigger's target choice if the engine asks for one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

#[test]
fn barrage_of_expendables_sacrifices_a_creature_for_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BARRAGE_OF_EXPENDABLES, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let barrage = bf(&s, P0, &BARRAGE_OF_EXPENDABLES);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, barrage, "Sacrifice a creature");
    let s = activate(
        &s,
        P0,
        barrage,
        i,
        vec![Target::Player(P1)],
        sacrificing(bear),
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn sliver_lords_pump_grant_menace_and_haste_to_your_slivers_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_SLIVER, BELLIGERENT_SLIVER, BEAR_CUB])
        .battlefield(P1, &[BLUR_SLIVER])
        .hand(P0, &[BLUR_SLIVER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let battle = bf(&s, P0, &BATTLE_SLIVER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BLUR_SLIVER);
    // Battle Sliver: Sliver creatures you control get +2/+0, itself included.
    assert_eq!(s.power(battle), Some(5));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(2));
    // Belligerent Sliver: your Slivers have menace.
    assert!(s.has_keyword(battle, Keyword::Menace));
    assert!(!s.has_keyword(bear, Keyword::Menace));
    assert!(!s.has_keyword(theirs, Keyword::Menace));
    // P1's Blur Sliver gives haste only to P1's Slivers.
    assert!(!s.has_keyword(battle, Keyword::Haste));
    // P0's own Blur Sliver, cast this turn, attacks at once.
    let s = resolve_top(&cast(&s, P0, &BLUR_SLIVER, vec![], Payment::from_pool()));
    let blur = bf(&s, P0, &BLUR_SLIVER);
    assert!(s.has_keyword(battle, Keyword::Haste));
    assert_eq!(s.power(blur), Some(4));
    let s = attack(&to_attackers(&s), P0, &[blur], P1);
    assert!(s.object(blur).unwrap().is_attacking());
}

/// "Beacon of Destruction deals 5 damage to any target. Shuffle Beacon of
/// Destruction into its owner's library."
#[test]
fn beacon_of_destruction_deals_five_and_shuffles_itself_away() {
    let s = Scenario::new()
        .hand(P0, &[BEACON_OF_DESTRUCTION])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEACON_OF_DESTRUCTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
    assert!(s.stack.is_empty());
    assert!(!in_graveyard(&s, P0, &BEACON_OF_DESTRUCTION));
    assert!(find_in_library(&s, P0, &BEACON_OF_DESTRUCTION).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// "Blastfire Bolt deals 5 damage to target creature. Destroy all Equipment
/// attached to that creature."
#[test]
fn blastfire_bolt_deals_five_and_destroys_that_creatures_equipment() {
    let s = Scenario::new()
        .battlefield(P1, &[COLOSSAL_DREADMAW, LEONIN_SCIMITAR])
        .battlefield(P1, &[SAVANNAH_LIONS, VULSHOK_MORNINGSTAR])
        .attached(P1, &LEONIN_SCIMITAR, P1, &COLOSSAL_DREADMAW)
        .attached(P1, &VULSHOK_MORNINGSTAR, P1, &SAVANNAH_LIONS)
        .hand(P0, &[BLASTFIRE_BOLT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let dreadmaw = bf(&s, P1, &COLOSSAL_DREADMAW);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLASTFIRE_BOLT,
        vec![Target::Object(dreadmaw)],
        Payment::from_pool(),
    ));
    // A 7/7 with the Scimitar, a 6/6 with 5 damage once it's gone.
    assert!(s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).is_some());
    assert_eq!(s.object(dreadmaw).unwrap().damage, 5);
    assert!(in_graveyard(&s, P1, &LEONIN_SCIMITAR));
    assert!(s.find_on_battlefield(P1, &VULSHOK_MORNINGSTAR).is_some());
}

#[test]
fn bedlam_stops_all_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[BEDLAM, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn bellows_lizard_pumps_for_one_red_and_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BELLOWS_LIZARD])
        .mana(P0, ManaType::Red, 4)
        .build();
    let lizard = bf(&s, P0, &BELLOWS_LIZARD);
    let i = ability_index(&s, lizard, "+1/+0");
    let s = resolve_top(&activate(&s, P0, lizard, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, lizard, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(lizard), Some(3));
    assert_eq!(s.toughness(lizard), Some(1));
}

#[test]
fn berserkers_and_bloodrock_cyclops_attack_each_combat() {
    for card in &[BERSERKERS_OF_BLOOD_RIDGE, BLOODROCK_CYCLOPS] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(card))
            .build();
        let creature = bf(&s, P0, card);
        let s = to_attackers(&s);
        assert!(
            apply(
                &s,
                GameAction::declare_attackers(P0, vec![]).build(),
                &ApplyFlags::NONE
            )
            .is_err(),
            "{card} must attack"
        );
        let s = attack(&s, P0, &[creature], P1);
        assert!(s.object(creature).unwrap().is_attacking());
    }
}

#[test]
fn bird_maiden_flies() {
    let s = Scenario::new().battlefield(P0, &[BIRD_MAIDEN]).build();
    let maiden = bf(&s, P0, &BIRD_MAIDEN);
    assert!(s.has_keyword(maiden, Keyword::Flying));
    assert_eq!(s.power(maiden), Some(1));
    assert_eq!(s.toughness(maiden), Some(2));
}

#[test]
fn blaze_deals_x_damage() {
    let s = Scenario::new()
        .hand(P0, &[BLAZE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(in_graveyard(&s, P0, &BLAZE));
}

#[test]
fn blood_lust_leaves_a_small_creature_at_one_toughness() {
    // Toughness 2: +4/-1.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BLOOD_LUST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOOD_LUST,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(6));
    assert_eq!(s.toughness(bear), Some(1));
}

#[test]
fn blood_lust_gives_a_big_creature_plus_four_minus_four() {
    // Toughness 5: +4/-4.
    let s = Scenario::new()
        .battlefield(P0, &[BONE_PIT_BRUTE])
        .hand(P0, &[BLOOD_LUST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let brute = bf(&s, P0, &BONE_PIT_BRUTE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOOD_LUST,
        vec![Target::Object(brute)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(brute), Some(8));
    assert_eq!(s.toughness(brute), Some(1));
}

#[test]
fn bloodcrazed_goblin_attacks_only_after_an_opponent_was_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODCRAZED_GOBLIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let goblin = bf(&s, P0, &BLOODCRAZED_GOBLIN);
    let declare = |s: &GameState| {
        apply(
            &to_attackers(s),
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: goblin,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&s).is_err(), "no opponent was dealt damage");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(declare(&s).is_ok());
}

#[test]
fn bloodfire_colossus_sacrifices_to_hit_everything_for_six() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODFIRE_COLOSSUS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let colossus = bf(&s, P0, &BLOODFIRE_COLOSSUS);
    let i = ability_index(&s, colossus, "6 damage");
    let s = activate(&s, P0, colossus, i, vec![], Payment::from_pool()).unwrap();
    assert!(in_graveyard(&s, P0, &BLOODFIRE_COLOSSUS));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.player(P1).life, 14);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

#[test]
fn bloodshot_cyclops_flings_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODSHOT_CYCLOPS, SERRA_ANGEL])
        .build();
    let cyclops = bf(&s, P0, &BLOODSHOT_CYCLOPS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let i = ability_index(&s, cyclops, "sacrificed creature's power");
    let s = activate(
        &s,
        P0,
        cyclops,
        i,
        vec![Target::Player(P1)],
        sacrificing(angel),
    )
    .unwrap();
    assert!(s.object(cyclops).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn bogardan_firefiend_deals_two_to_a_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BOGARDAN_FIREFIEND])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let fiend = bf(&s, P0, &BOGARDAN_FIREFIEND);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(fiend)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P0, &BOGARDAN_FIREFIEND));
    let s = trigger_targets(&s, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn bogardan_hellkite_divides_five_damage_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[BOGARDAN_HELLKITE])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 8)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOGARDAN_HELLKITE,
        vec![],
        Payment::from_pool(),
    ));
    let hellkite = bf(&s, P0, &BOGARDAN_HELLKITE);
    assert!(s.has_keyword(hellkite, Keyword::Flash));
    assert!(s.has_keyword(hellkite, Keyword::Flying));
    let s = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(angel),
            Target::Object(angel),
            Target::Object(angel),
            Target::Object(lions),
            Target::Player(P1),
        ],
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn boggart_brute_has_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[BOGGART_BRUTE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let brute = bf(&s, P0, &BOGGART_BRUTE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&to_attackers(&s), P0, &[brute], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: brute
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "one blocker can't block a creature with menace"
    );
}

#[test]
fn boil_and_boiling_seas_destroy_all_islands() {
    for card in &[BOIL, BOILING_SEAS] {
        let s = Scenario::new()
            .battlefield(P0, &[ISLAND])
            .battlefield(P1, &[ISLAND, ISLAND, MOUNTAIN])
            .hand(P0, std::slice::from_ref(card))
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
        assert!(s.find_on_battlefield(P0, &ISLAND).is_none());
        assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
        assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_some());
    }
}

#[test]
fn bolt_hound_pumps_the_other_creatures_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLT_HOUND, BEAR_CUB])
        .build();
    let hound = bf(&s, P0, &BOLT_HOUND);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(hound, Keyword::Haste));
    let s = attack(&to_attackers(&s), P0, &[hound], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(hound), Some(2));
}

#[test]
fn bone_pit_brute_pumps_a_creature_on_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BONE_PIT_BRUTE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &BONE_PIT_BRUTE, vec![], Payment::from_pool()));
    let brute = bf(&s, P0, &BONE_PIT_BRUTE);
    assert!(s.has_keyword(brute, Keyword::Menace));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(6));
    assert_eq!(s.toughness(bear), Some(2));
}

#[test]
fn bonebreaker_giant_is_a_four_four() {
    let s = Scenario::new()
        .hand(P0, &[BONEBREAKER_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BONEBREAKER_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    let giant = bf(&s, P0, &BONEBREAKER_GIANT);
    assert_eq!(s.power(giant), Some(4));
    assert_eq!(s.toughness(giant), Some(4));
}

#[test]
fn borderland_marauder_gets_plus_two_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[BORDERLAND_MARAUDER])
        .build();
    let marauder = bf(&s, P0, &BORDERLAND_MARAUDER);
    let s = attack(&to_attackers(&s), P0, &[marauder], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(marauder), Some(3));
    assert_eq!(s.toughness(marauder), Some(2));
}

/// Relentless Assault: the attackers untap, and a combat phase and a main
/// phase follow this main phase.
#[test]
fn relentless_assault_untaps_attackers_for_another_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[RELENTLESS_ASSAULT])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(bear).unwrap().tapped);
    let s = Scenario::new().mana(P0, ManaType::Red, 4).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELENTLESS_ASSAULT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.object(bear).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.number, 1, "another combat this turn");
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
}

/// Wall of Dust: the creature it blocks can't attack during its
/// controller's next turn, and can again after it.
#[test]
fn wall_of_dust_stops_the_blocked_creature_attacking_next_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[WALL_OF_DUST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_DUST).unwrap();
    let s = advance_until(&attack(&s, P0, &[bear], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P1, wall, bear));
    assert!(!s.cant_attack(bear), "not this turn");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.cant_attack(bear));
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.cant_attack(bear));
}

/// Orcish Farmer: the land is a Swamp until its controller's next untap
/// step.
#[test]
fn orcish_farmer_makes_a_swamp_until_its_controllers_untap_step() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[ORCISH_FARMER])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let farmer = s.find_on_battlefield(P0, &ORCISH_FARMER).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            farmer,
            0,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let is_swamp = |s: &GameState| {
        s.characteristics(forest)
            .unwrap()
            .subtypes
            .iter()
            .any(|t| t == "Swamp")
    };
    assert!(is_swamp(&s));
    let s = advance_until(&s, |s| s.turn.number == 1 && s.turn.step == Step::End);
    assert!(is_swamp(&s), "past this turn's end step");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!is_swamp(&s));
}

// ----- Combat -----

/// Passes until the defending player is asked for blockers.
fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn blocks(s: &GameState, pairs: &[(ObjectId, ObjectId)]) -> GameState {
    act(
        s,
        GameAction::declare_blockers(
            P1,
            pairs
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
    )
}

#[test]
fn dwarven_soldier_gets_plus_0_2_once_when_blocked_by_orcs() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DWARVEN_SOLDIER])
        .battlefield(P1, &[TACKLE_ARTIST, TACKLE_ARTIST])
        .build();
    let soldier = s.find_on_battlefield(P0, &DWARVEN_SOLDIER).unwrap();
    let orcs = s.find_all_on_battlefield(P1, &TACKLE_ARTIST);
    let s = to_blockers(&attack(&s, P0, &[soldier], P1));
    let s = blocks(&s, &[(orcs[0], soldier), (orcs[1], soldier)]);
    // Rule 509.3c: once, however many Orcs block it.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.toughness(soldier), Some(3));
}

#[test]
fn dwarven_soldier_blocking_a_non_orc_doesnt_trigger() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, TACKLE_ARTIST])
        .battlefield(P1, &[DWARVEN_SOLDIER])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let orc = s.find_on_battlefield(P0, &TACKLE_ARTIST).unwrap();
    let soldier = s.find_on_battlefield(P1, &DWARVEN_SOLDIER).unwrap();
    let attacked = to_blockers(&attack(&s, P0, &[bear, orc], P1));
    let s = blocks(&attacked, &[(soldier, bear)]);
    assert!(s.stack.is_empty());
    // Rule 509.3a: blocking an Orc does.
    let s = blocks(&attacked, &[(soldier, orc)]);
    assert_eq!(s.stack.len(), 1);
}

fn declare_attack(s: &GameState, attackers: &[ObjectId]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            P0,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(P1),
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

fn try_blocks(s: &GameState, pairs: &[(ObjectId, ObjectId)]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(
            P1,
            pairs
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn jackal_familiar_cant_attack_or_block_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JACKAL_FAMILIAR, BEAR_CUB])
        .battlefield(P1, &[JACKAL_FAMILIAR, BEAR_CUB])
        .build();
    let jackal = s.find_on_battlefield(P0, &JACKAL_FAMILIAR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(declare_attack(&s, &[jackal]).is_err());
    let s = declare_attack(&s, &[jackal, bear]).unwrap();
    let s = to_blockers(&s);
    let their_jackal = s.find_on_battlefield(P1, &JACKAL_FAMILIAR).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(try_blocks(&s, &[(their_jackal, jackal)]).is_err());
    assert!(try_blocks(&s, &[(their_jackal, jackal), (their_bear, bear)]).is_ok());
}

#[test]
fn mogg_flunkies_cant_attack_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MOGG_FLUNKIES, BEAR_CUB])
        .build();
    let flunkies = s.find_on_battlefield(P0, &MOGG_FLUNKIES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(declare_attack(&s, &[flunkies]).is_err());
    assert!(declare_attack(&s, &[flunkies, bear]).is_ok());
}

#[test]
fn orcish_conscripts_needs_two_other_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORCISH_CONSCRIPTS, BEAR_CUB, BEAR_CUB])
        .build();
    let conscripts = s.find_on_battlefield(P0, &ORCISH_CONSCRIPTS).unwrap();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert!(declare_attack(&s, &[conscripts, bears[0]]).is_err());
    assert!(declare_attack(&s, &[conscripts, bears[0], bears[1]]).is_ok());
}

#[test]
fn orcish_conscripts_needs_two_other_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[ORCISH_CONSCRIPTS, BEAR_CUB, BEAR_CUB])
        .build();
    let attacker = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let conscripts = s.find_on_battlefield(P1, &ORCISH_CONSCRIPTS).unwrap();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&attack(&s, P0, &[attacker], P1));
    assert!(try_blocks(&s, &[(conscripts, attacker), (bears[0], attacker)]).is_err());
    assert!(
        try_blocks(
            &s,
            &[
                (conscripts, attacker),
                (bears[0], attacker),
                (bears[1], attacker)
            ]
        )
        .is_ok()
    );
}

#[test]
fn okk_needs_a_bigger_creature_alongside() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OKK, BEAR_CUB, OKK])
        .build();
    let okks = s.find_all_on_battlefield(P0, &OKK);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(declare_attack(&s, &[okks[0], bear]).is_err());
    // Another Okk has the same power, not greater.
    assert!(declare_attack(&s, &[okks[0], okks[1]]).is_err());
    assert!(declare_attack(&s, &[bear]).is_ok());
}

#[test]
fn errantry_gives_plus_3_0_and_attacking_only_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .attached(P0, &ERRANTRY, P0, &BEAR_CUB)
        .build();
    let aura = s.find_on_battlefield(P0, &ERRANTRY).unwrap();
    let enchanted = s.object(aura).unwrap().attached_to.unwrap();
    let other = s
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .find(|b| *b != enchanted)
        .unwrap();
    assert_eq!(s.power(enchanted), Some(5));
    assert!(declare_attack(&s, &[enchanted, other]).is_err());
    assert!(declare_attack(&s, &[enchanted]).is_ok());
    assert!(declare_attack(&s, &[other]).is_ok());
}

/// Casts `card` (paid with red mana), after a Lightning Bolt to the
/// opponent if `thirsty`; returns the permanent's +1/+1 counters.
fn bloodthirst_counters(card: &OracleId, thirsty: bool) -> u32 {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, card.clone()])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = if thirsty {
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    } else {
        s
    };
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, card).unwrap();
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ----- Bloodthirst creatures ------------------------------------------------------

/// "Bloodthirst N": N +1/+1 counters if an opponent was dealt damage this
/// turn.
#[test]
fn red_bloodthirst_creatures() {
    for (card, n) in [
        (BLOOD_OGRE, 1),
        (STORMBLOOD_BERSERKER, 2),
        (GOREHORN_MINOTAURS, 2),
        (FURYBORN_HELLKITE, 6),
    ] {
        assert_eq!(bloodthirst_counters(&card, false), 0, "{card}");
        assert_eq!(bloodthirst_counters(&card, true), n, "{card}");
    }
}

// ----- Renown 1 creatures ------------------------------------------------------------

/// "Renown 1": after combat damage to a player, a +1/+1 counter and
/// renowned; each keeps its other keyword.
#[test]
fn red_renown_creatures() {
    for (card, keyword) in [
        (AKROAN_SERGEANT, Some(Keyword::FirstStrike)),
        (FIREFIEND_ELEMENTAL, Some(Keyword::Haste)),
        (SCAB_CLAN_BERSERKER, Some(Keyword::Haste)),
        (ACOLYTE_OF_THE_INFERNO, None),
        (GOBLIN_GLORY_CHASER, None),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        if let Some(k) = keyword {
            assert!(s.has_keyword(id, k), "{card}");
        }
        let s = resolve_top(&hit_unblocked(&s, id));
        assert!(is_renowned(&s, id), "{card}");
        let counters = s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
        assert_eq!(counters, 1, "{card}");
    }
}

// ----- Goblin Glory Chaser -----------------------------------------------------------

/// "As long as this creature is renowned, it has menace."
#[test]
fn goblin_glory_chaser_has_menace_once_renowned() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_GLORY_CHASER])
        .build();
    let goblin = s.find_on_battlefield(P0, &GOBLIN_GLORY_CHASER).unwrap();
    assert!(!s.has_keyword(goblin, Keyword::Menace));
    let s = resolve_top(&hit_unblocked(&s, goblin));
    assert!(s.has_keyword(goblin, Keyword::Menace));
}

// ----- Scab-Clan Berserker ------------------------------------------------------------

/// "Whenever an opponent casts a noncreature spell, if this creature is
/// renowned, this creature deals 2 damage to that player."
#[test]
fn scab_clan_berserker_punishes_noncreature_spells_once_renowned() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAB_CLAN_BERSERKER])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let berserker = s.find_on_battlefield(P0, &SCAB_CLAN_BERSERKER).unwrap();
    let bolt = |s: &GameState| {
        let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(s);
        let s = act(&s, GameAction::pass(P0));
        cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
    };
    // Not renowned: no trigger.
    let s1 = bolt(&s);
    assert_eq!(s1.stack.len(), 1);
    let s = resolve_top(&hit_unblocked(&s, berserker));
    assert_eq!(s.player(P1).life, 18);
    let s = bolt(&s);
    assert_eq!(s.stack.len(), 2, "the Bolt and the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

// ----- Acolyte of the Inferno ---------------------------------------------------------

/// "Whenever this creature becomes blocked by a creature, it deals 2
/// damage to that creature."
#[test]
fn acolyte_of_the_inferno_burns_each_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[ACOLYTE_OF_THE_INFERNO])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let acolyte = s.find_on_battlefield(P0, &ACOLYTE_OF_THE_INFERNO).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[acolyte], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = [BEAR_CUB, SAVANNAH_LIONS]
        .iter()
        .map(|b| BlockDeclaration {
            blocker: s.find_on_battlefield(P1, b).unwrap(),
            attacker: acolyte,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    assert_eq!(s.stack.len(), 2, "once for each blocker");
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// Smoke: in the untap step a player untaps one of their creatures (their
/// other permanents all untap).
#[test]
fn smoke_lets_players_untap_only_one_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[SMOKE])
        .battlefield_tapped(P0, &[FOREST, BEAR_CUB, SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let both = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![forest, bear, lions],
        },
        &ApplyFlags::NONE,
    );
    assert!(both.is_err(), "one creature only");
    let s = choose(&s, P0, vec![forest, bear]);
    let tapped = |id| s.object(id).unwrap().tapped;
    assert!(!tapped(forest) && !tapped(bear) && tapped(lions));
}

/// Soul of Shandalar: 3 to a player and 3 to a creature they control, from
/// the battlefield or, exiling it, from the graveyard (the creature is "up
/// to one").
#[test]
fn soul_of_shandalar_blasts_a_player_and_their_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_SHANDALAR])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let soul = s.find_on_battlefield(P0, &SOUL_OF_SHANDALAR).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, soul, "This creature deals 3 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            soul,
            index,
            vec![Target::Player(P1), Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());

    let s = Scenario::new()
        .graveyard(P0, &[SOUL_OF_SHANDALAR])
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_graveyard(P0, &SOUL_OF_SHANDALAR).unwrap();
    let index = ability_index(&s, card, "Exile this card from your graveyard");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            index,
            vec![Target::Player(P1), Target::Unchosen],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Soul of Shandalar")
    );
}

/// Soulblast: "As an additional cost to cast this spell, sacrifice all
/// creatures you control. Soulblast deals damage to any target equal to the
/// total power of the sacrificed creatures."
#[test]
fn soulblast_sacrifices_everything_for_their_total_power() {
    let s = Scenario::new()
        .hand(P0, &[SOULBLAST])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast(
        &s,
        P0,
        &SOULBLAST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert_eq!(resolve_top(&s).player(P1).life, 20 - 2 - 2);
}

/// Grim Lavamancer: "{R}, {T}, Exile two cards from your graveyard: This
/// creature deals 2 damage to any target."
#[test]
fn grim_lavamancer_exiles_two_different_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_LAVAMANCER, MOUNTAIN])
        .graveyard(P0, &[FOREST, BEAR_CUB])
        .build();
    let mancer = s.find_on_battlefield(P0, &GRIM_LAVAMANCER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let cards = s.player(P0).graveyard.clone();
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::tap(&[mountain])
    };
    let target = vec![Target::Player(P1)];
    assert!(
        activate(
            &s,
            P0,
            mancer,
            0,
            target.clone(),
            pay(&[cards[0], cards[0]])
        )
        .is_err()
    );
    let s = activate(&s, P0, mancer, 0, target, pay(&cards)).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// Crimson Hellkite: "{X}, {T}: This creature deals X damage to target
/// creature. Spend only red mana on X."
#[test]
fn crimson_hellkite_spends_only_red_on_x() {
    let board = |red: u32| {
        Scenario::new()
            .battlefield(P0, &[CRIMSON_HELLKITE])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Red, red)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = board(1);
    let kite = s.find_on_battlefield(P0, &CRIMSON_HELLKITE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let target = vec![Target::Object(cub)];
    assert!(activate_x(&s, P0, kite, 1, target.clone(), Payment::from_pool(), 2).is_err());
    let s = board(2);
    let kite = s.find_on_battlefield(P0, &CRIMSON_HELLKITE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = activate_x(
        &s,
        P0,
        kite,
        1,
        vec![Target::Object(cub)],
        Payment::from_pool(),
        2,
    )
    .unwrap();
    assert!(resolve_top(&s).find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Fireball: "This spell costs {1} more to cast for each target beyond the
/// first. Fireball deals X damage divided evenly, rounded down, among any
/// number of targets."
#[test]
fn fireball_costs_more_per_extra_target_and_divides_evenly() {
    let s = Scenario::new()
        .hand(P0, &[FIREBALL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 7)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand(P0, &FIREBALL).unwrap();
    let targets = vec![
        Target::Object(cub),
        Target::Object(lions),
        Target::Player(P1),
    ];
    let fire = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.clone())
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // X=5: {5}{R} plus {2} for two extra targets is 8 mana.
    assert!(fire(5).is_err());
    let s = resolve_top(&fire(4).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.player(P1).life, 19, "4 / 3 rounded down");
    assert_eq!(s.object(cub).unwrap().damage, 1);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// Fireball's ruling: "The division involves only targets that are still
/// legal as Fireball resolves": with one of its two targets gone, the
/// player is dealt all of X.
#[test]
fn fireball_divides_among_the_targets_still_legal() {
    let s = Scenario::new()
        .hand(P0, &[FIREBALL, UNSUMMON])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_x(
        &s,
        P0,
        &FIREBALL,
        vec![Target::Object(cub), Target::Player(P1)],
        4,
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16, "all 4 to the one legal target");
}

/// Thieves' Auction: every nontoken permanent is exiled; starting with its
/// caster, the players take one each, tapped, until none is left (an odd
/// number: its caster takes the last).
#[test]
fn thieves_auction_redistributes_every_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[THIEVES_AUCTION])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THIEVES_AUCTION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 3);
    let s = choose(&s, P0, vec![exiled(&s, &SAVANNAH_LIONS)]);
    let s = choose(&s, P1, vec![exiled(&s, &BEAR_CUB)]);
    // The Forest is the last one: nothing left to choose for P1 after it.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    for id in [lions, bear, forest] {
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(s.exile.is_empty());
}

/// Thieves' Auction's ruling: an Aura can't be chosen while there's nothing
/// it could enchant ("You can't pick a card that can't legally be returned
/// to the battlefield"): with no creature back yet, the opponent's only
/// choice is the Bear Cub, and the Pacifism goes onto it last.
#[test]
fn thieves_auction_chooses_an_aura_only_once_it_can_enchant() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .hand(P0, &[THIEVES_AUCTION])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THIEVES_AUCTION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 3);
    let s = choose(&s, P0, vec![exiled(&s, &FOREST)]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(bear));
    assert!(s.exile.is_empty());
}

/// Terror of the Peaks: "Spells your opponents cast that target this
/// creature cost an additional 3 life to cast."
#[test]
fn terror_of_the_peaks_taxes_spells_targeting_it_in_life() {
    let board = |life: i32| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[TERROR_OF_THE_PEAKS])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .life(P1, life)
            .build()
    };
    let s = board(2);
    let terror = s.find_on_battlefield(P0, &TERROR_OF_THE_PEAKS).unwrap();
    let t = vec![Target::Object(terror)];
    assert!(try_cast(&s, P1, &LIGHTNING_BOLT, t.clone(), Payment::from_pool()).is_err());
    let s = board(20);
    let s = cast(&s, P1, &LIGHTNING_BOLT, t, Payment::from_pool());
    assert_eq!(s.player(P1).life, 17);
    // Targeting a player costs nothing more.
    let s = board(20);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P1).life, 20);
}

/// Manabarbs: "Whenever a player taps a land for mana, this enchantment
/// deals 1 damage to that player": not a mana ability, so it goes on the
/// stack (rule 605.1b).
#[test]
fn manabarbs_punishes_tapping_lands_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MANABARBS])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = activate(&s, P1, mountain, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 1);
    assert_eq!(s.stack.len(), 1, "the trigger uses the stack");
    assert_eq!(resolve_top(&s).player(P1).life, 19);
}

// ----- Brash Taunter to Chandra's Outrage -----

/// Passes until a trigger asks for targets or is on the stack.
fn to_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
    })
}

#[test]
fn brash_taunter_redirects_damage_it_is_dealt_to_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[BRASH_TAUNTER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let taunter = bf(&s, P0, &BRASH_TAUNTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(taunter)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(taunter).is_some(), "indestructible");
}

#[test]
fn brash_taunter_fights_and_passes_on_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BRASH_TAUNTER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let taunter = bf(&s, P0, &BRASH_TAUNTER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, taunter, "fights another target creature");
    assert!(
        activate(
            &s,
            P0,
            taunter,
            i,
            vec![Target::Object(taunter)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = activate(
        &s,
        P0,
        taunter,
        i,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(bear).unwrap().damage, 1);
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn brassclaw_orcs_cant_block_power_two_or_greater() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BRASH_TAUNTER])
        .battlefield(P1, &[BRASSCLAW_ORCS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let taunter = bf(&s, P0, &BRASH_TAUNTER);
    let orcs = bf(&s, P1, &BRASSCLAW_ORCS);
    let s = to_blockers(&attack(&s, P0, &[bear, taunter], P1));
    assert!(try_blocks(&s, &[(orcs, bear)]).is_err());
    assert!(try_blocks(&s, &[(orcs, taunter)]).is_ok());
}

#[test]
fn brothers_of_fire_pings_a_target_and_you() {
    let s = Scenario::new()
        .battlefield(P0, &[BROTHERS_OF_FIRE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let brothers = bf(&s, P0, &BROTHERS_OF_FIRE);
    let i = ability_index(&s, brothers, "1 damage to you");
    let s = activate(
        &s,
        P0,
        brothers,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn burn_bright_pumps_your_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, CANYON_MINOTAUR])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BURN_BRIGHT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let minotaur = bf(&s, P0, &CANYON_MINOTAUR);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &BURN_BRIGHT, vec![], Payment::from_pool()));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
    assert_eq!(s.power(minotaur), Some(5));
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn burning_anger_grants_a_power_sized_pinger() {
    let s = Scenario::new()
        .battlefield(P0, &[CANYON_MINOTAUR])
        .attached(P0, &BURNING_ANGER, P0, &CANYON_MINOTAUR)
        .build();
    let minotaur = bf(&s, P0, &CANYON_MINOTAUR);
    let i = ability_index(&s, minotaur, "damage equal to its power");
    let s = activate(
        &s,
        P0,
        minotaur,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(minotaur).unwrap().tapped);
    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

#[test]
fn burning_inquiry_each_player_draws_three_then_discards_three_at_random() {
    let s = Scenario::new()
        .hand(P0, &[BURNING_INQUIRY])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, FOREST])
        .library(P1, &[FOREST, ISLAND, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_INQUIRY,
        vec![],
        Payment::from_pool(),
    ));
    for p in [P0, P1] {
        assert!(s.player(p).hand.is_empty());
        assert_eq!(s.player(p).library.len(), 1);
    }
    assert_eq!(s.player(P0).graveyard.len(), 4, "three cards and the spell");
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

#[test]
fn burrowing_and_canyon_wildcat_have_mountainwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BURROWING, P0, &BEAR_CUB)
        .battlefield(P0, &[CANYON_WILDCAT, CANYON_MINOTAUR])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let cat = bf(&s, P0, &CANYON_WILDCAT);
    let minotaur = bf(&s, P0, &CANYON_MINOTAUR);
    assert!(s.has_keyword(bear, Keyword::Mountainwalk));
    assert!(s.has_keyword(cat, Keyword::Mountainwalk));
    assert_eq!(s.power(minotaur), Some(3));
    assert_eq!(s.toughness(minotaur), Some(3));
}

#[test]
fn burst_of_speed_hastes_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BURST_OF_SPEED])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &BURST_OF_SPEED, vec![], Payment::from_pool()));
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
}

#[test]
fn call_of_the_full_moon_pumps_and_tramples() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CALL_OF_THE_FULL_MOON, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn call_of_the_full_moon_is_sacrificed_after_a_two_spell_turn() {
    let base = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CALL_OF_THE_FULL_MOON, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bolt = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    let two = bolt(&bolt(&base));
    let s = advance_until(&two, |s| s.turn.number == 2 && !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &CALL_OF_THE_FULL_MOON));
    // One spell last turn: no trigger.
    let one = bolt(&base);
    let s = advance_until(&one, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.find_on_battlefield(P0, &CALL_OF_THE_FULL_MOON).is_some());
}

#[test]
fn capricious_efreet_destroys_one_of_its_targets_at_random() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CAPRICIOUS_EFREET, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, CANYON_MINOTAUR, MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let minotaur = bf(&s, P1, &CANYON_MINOTAUR);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = to_trigger(&s);
    assert_eq!(s.turn.step, Step::Upkeep);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine), Target::Object(mountain)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "a land isn't a nonland permanent"
    );
    let all = choose_targets(
        &s,
        P0,
        vec![
            Target::Object(mine),
            Target::Object(theirs),
            Target::Object(minotaur),
        ],
    );
    let all = resolve_top(&all);
    let gone = [mine, theirs, minotaur]
        .iter()
        .filter(|id| all.object(**id).is_none())
        .count();
    assert_eq!(gone, 1, "exactly one of them is destroyed");
    // With only your own permanent chosen, it's the one destroyed.
    let alone = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mine)]));
    assert!(in_graveyard(&alone, P0, &BEAR_CUB));
    assert!(alone.object(theirs).is_some());
}

#[test]
fn catalyst_elemental_sacrifices_for_two_red() {
    let s = Scenario::new()
        .battlefield(P0, &[CATALYST_ELEMENTAL])
        .build();
    let cat = bf(&s, P0, &CATALYST_ELEMENTAL);
    let s = activate(&s, P0, cat, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(in_graveyard(&s, P0, &CATALYST_ELEMENTAL));
}

#[test]
fn cavalier_of_flame_pumps_and_hastes_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALIER_OF_FLAME, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cavalier = bf(&s, P0, &CAVALIER_OF_FLAME);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, cavalier, "gain haste");
    let s = resolve_top(&activate(&s, P0, cavalier, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(cavalier), Some(7));
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn cavalier_of_flame_rummages_any_number_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[CAVALIER_OF_FLAME, FOREST, ISLAND, MOUNTAIN])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAVALIER_OF_FLAME,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest, island]);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 3, "the Mountain and two Bears");
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn cavalier_of_flame_burns_opponents_and_their_planeswalkers_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALIER_OF_FLAME])
        .battlefield(P1, &[CHANDRA_TORCH_OF_DEFIANCE])
        .graveyard(P0, &[MOUNTAIN, FOREST, LIGHTNING_BOLT])
        .hand(P0, &[FOOLISH_FATE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cavalier = bf(&s, P0, &CAVALIER_OF_FLAME);
    let chandra = bf(&s, P1, &CHANDRA_TORCH_OF_DEFIANCE);
    let loyalty = s.object(chandra).unwrap().counter(&CounterKind::Loyalty);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOOLISH_FATE,
        vec![Target::Object(cavalier)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18, "two land cards");
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(
        s.object(chandra).unwrap().counter(&CounterKind::Loyalty),
        loyalty - 2
    );
}

#[test]
fn cave_people_trade_toughness_for_power_and_grant_mountainwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVE_PEOPLE, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cave = bf(&s, P0, &CAVE_PEOPLE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, cave, "gains mountainwalk");
    let granted = resolve_top(
        &activate(
            &s,
            P0,
            cave,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(granted.has_keyword(bear, Keyword::Mountainwalk));
    let s = attack(&to_attackers(&s), P0, &[cave], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(cave), Some(2));
    assert_eq!(s.toughness(cave), Some(2));
}

#[test]
fn chandras_embercat_mana_casts_elementals_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRAS_EMBERCAT])
        .hand(P0, &[CHANDRAS_MAGMUTT, CANYON_WILDCAT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cat = bf(&s, P0, &CHANDRAS_EMBERCAT);
    let s = activate(&s, P0, cat, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(
        try_cast(&s, P0, &CANYON_WILDCAT, vec![], Payment::from_pool()).is_err(),
        "a Cat isn't an Elemental"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANDRAS_MAGMUTT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CHANDRAS_MAGMUTT).is_some());
}

/// A planeswalker card with the name a Chandra card searches for.
fn permanents_named(id: &str, name: &str) -> CardDefinition {
    CardDefinition::planeswalker(OracleId::new(id), name, "{4}{R}", "Chandra", 4)
}

#[test]
fn chandras_firemaw_may_fetch_chandra_flames_catalyst() {
    let s = Scenario::new()
        .hand(P0, &[CHANDRAS_FIREMAW])
        .card_in_graveyard(
            P0,
            permanents_named("test-catalyst", "Chandra, Flame's Catalyst"),
        )
        .card_in_graveyard(P0, permanents_named("test-fury", "Chandra, Flame's Fury"))
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANDRAS_FIREMAW,
        vec![],
        Payment::from_pool(),
    ));
    let firemaw = bf(&s, P0, &CHANDRAS_FIREMAW);
    assert!(s.has_keyword(firemaw, Keyword::Haste));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&option(&s, P0, 1), P0, 1); // yes; the graveyard
    let fury = s
        .find_in_graveyard_named(P0, "Chandra, Flame's Fury")
        .unwrap();
    let catalyst = s
        .find_in_graveyard_named(P0, "Chandra, Flame's Catalyst")
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![fury],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only the named card"
    );
    let s = choose(&s, P0, vec![catalyst]);
    assert!(
        s.find_in_hand_named(P0, "Chandra, Flame's Catalyst")
            .is_some()
    );
}

#[test]
fn chandras_flame_wave_burns_a_player_and_their_creatures_then_fetches_chandra() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, CANYON_MINOTAUR])
        .hand(P0, &[CHANDRAS_FLAME_WAVE])
        .card_in_graveyard(P0, permanents_named("test-fury", "Chandra, Flame's Fury"))
        .mana(P0, ManaType::Red, 5)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let minotaur = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANDRAS_FLAME_WAVE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1); // the graveyard
    let fury = s
        .find_in_graveyard_named(P0, "Chandra, Flame's Fury")
        .unwrap();
    let s = choose(&s, P0, vec![fury]);
    assert_eq!(s.player(P1).life, 18);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.object(minotaur).unwrap().damage, 2);
    assert_eq!(s.object(mine).unwrap().damage, 0);
    assert!(s.find_in_hand_named(P0, "Chandra, Flame's Fury").is_some());
}

#[test]
fn chandras_ignition_hits_each_other_creature_and_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[CANYON_MINOTAUR, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CHANDRAS_IGNITION])
        .mana(P0, ManaType::Red, 5)
        .build();
    let minotaur = bf(&s, P0, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANDRAS_IGNITION,
        vec![Target::Object(minotaur)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.object(minotaur).unwrap().damage, 0);
}

#[test]
fn chandras_incinerator_costs_less_after_noncombat_damage() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, CHANDRAS_INCINERATOR])
        .mana(P0, ManaType::Red, 4)
        .build();
    assert!(
        try_cast(&s, P0, &CHANDRAS_INCINERATOR, vec![], Payment::from_pool()).is_err(),
        "six mana before any damage"
    );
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
        &CHANDRAS_INCINERATOR,
        vec![],
        Payment::from_pool(),
    ));
    let incinerator = bf(&s, P0, &CHANDRAS_INCINERATOR);
    assert!(s.has_keyword(incinerator, Keyword::Trample));
}

#[test]
fn chandras_incinerator_passes_noncombat_damage_on_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRAS_INCINERATOR])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let minotaur = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(minotaur)]));
    assert!(in_graveyard(&s, P1, &CANYON_MINOTAUR));
}

#[test]
fn chandras_magmutt_pings_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRAS_MAGMUTT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mutt = bf(&s, P0, &CHANDRAS_MAGMUTT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, mutt, "target player or planeswalker");
    assert!(
        activate(
            &s,
            P0,
            mutt,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature"
    );
    let s = activate(
        &s,
        P0,
        mutt,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 19);
}

#[test]
fn chandras_outrage_hits_the_creature_and_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[CANYON_MINOTAUR])
        .hand(P0, &[CHANDRAS_OUTRAGE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let minotaur = bf(&s, P1, &CANYON_MINOTAUR);
    let first = s.history.this_turn.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANDRAS_OUTRAGE,
        vec![Target::Object(minotaur)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &CANYON_MINOTAUR));
    assert_eq!(s.player(P1).life, 18);
    // Rules 120.3 / 608.2h: one instruction, one damage event.
    assert_eq!(source_damage_since(&s, first), vec![6]);
}

fn activate_loyalty(
    s: &GameState,
    walker: &OracleId,
    cost: &str,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_on_battlefield(P0, walker).unwrap();
    let i = ability_index(s, id, cost);
    activate(s, P0, id, i, targets, Payment::from_pool()).unwrap()
}

fn loyalty_of(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

#[test]
fn chandras_pyreling_grows_when_a_source_you_control_burns_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRAS_PYRELING])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let pyreling = bf(&s, P0, &CHANDRAS_PYRELING);
    let bear = bf(&s, P1, &BEAR_CUB);
    // Damage to a creature doesn't count.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(pyreling), Some(2));
    assert!(s.has_keyword(pyreling, Keyword::DoubleStrike));
}

#[test]
fn chandras_spitfire_gets_plus_three_when_an_opponent_is_dealt_noncombat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRAS_SPITFIRE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spitfire = bf(&s, P0, &CHANDRAS_SPITFIRE);
    assert!(s.has_keyword(spitfire, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(spitfire), Some(4));
    // Combat damage doesn't.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHANDRAS_SPITFIRE])
        .build();
    let spitfire = bf(&s, P0, &CHANDRAS_SPITFIRE);
    let s = attack(&s, P0, &[spitfire], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.power(spitfire), Some(1));
}

#[test]
fn cinder_wall_is_destroyed_at_end_of_combat_after_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[CINDER_WALL])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let wall = bf(&s, P1, &CINDER_WALL);
    assert!(s.has_keyword(wall, Keyword::Defender));
    let s = blocks(&to_blockers(&attack(&s, P0, &[bear], P1)), &[(wall, bear)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert!(s.find_on_battlefield(P1, &CINDER_WALL).is_some(), "not yet");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &CINDER_WALL));
}

#[test]
fn circle_of_flame_burns_attackers_without_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVANNAH_LIONS, CHANDRAS_SPITFIRE])
        .battlefield(P1, &[CIRCLE_OF_FLAME])
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let spitfire = bf(&s, P0, &CHANDRAS_SPITFIRE);
    let s = attack(&s, P0, &[lions, spitfire], P1);
    assert_eq!(s.stack.len(), 1, "only the creature without flying");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &SAVANNAH_LIONS));
    assert_eq!(s.object(spitfire).unwrap().damage, 0);
}

#[test]
fn clear_a_path_destroys_only_a_creature_with_defender() {
    let s = Scenario::new()
        .battlefield(P1, &[CINDER_WALL, BEAR_CUB])
        .hand(P0, &[CLEAR_A_PATH])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let wall = bf(&s, P1, &CINDER_WALL);
    assert!(
        try_cast(
            &s,
            P0,
            &CLEAR_A_PATH,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_A_PATH,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &CINDER_WALL));
}

#[test]
fn cleaver_riot_gives_your_creatures_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CLEAVER_RIOT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLEAVER_RIOT, vec![], Payment::from_pool()));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::DoubleStrike));
    assert!(s.has_keyword(bf(&s, P0, &SAVANNAH_LIONS), Keyword::DoubleStrike));
    assert!(!s.has_keyword(bf(&s, P1, &BEAR_CUB), Keyword::DoubleStrike));
}

#[test]
fn cobblebrute_is_a_five_two() {
    let s = Scenario::new().battlefield(P0, &[COBBLEBRUTE]).build();
    let brute = bf(&s, P0, &COBBLEBRUTE);
    assert_eq!((s.power(brute), s.toughness(brute)), (Some(5), Some(2)));
}

#[test]
fn cone_of_flame_deals_one_two_and_three_to_three_different_targets() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[CONE_OF_FLAME])
        .mana(P0, ManaType::Red, 5)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    // "Another target" and "a third target": all different.
    let same = vec![Target::Player(P1), Target::Player(P1), Target::Object(bear)];
    assert!(try_cast(&s, P0, &CONE_OF_FLAME, same, Payment::from_pool()).is_err());
    let first = s.history.this_turn.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONE_OF_FLAME,
        vec![
            Target::Object(lions),
            Target::Object(bear),
            Target::Player(P1),
        ],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(source_damage_since(&s, first), vec![6]);
}

#[test]
fn conquer_takes_control_of_the_enchanted_land() {
    let s = Scenario::new()
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[CONQUER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONQUER,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(mountain).unwrap().controller, P0);
}

#[test]
fn craterize_destroys_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[CRATERIZE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRATERIZE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &FOREST));
}

#[test]
fn crimson_mage_gives_your_creature_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[CRIMSON_MAGE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = bf(&s, P0, &CRIMSON_MAGE);
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, mage, "{R}: Target creature");
    assert!(
        activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(lions, Keyword::Haste));
}

#[test]
fn chaoslace_makes_a_spell_red_and_the_permanent_stays_red() {
    let s = Scenario::new()
        .hand(P0, &[SAVANNAH_LIONS, CHAOSLACE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let lions_spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHAOSLACE,
        vec![Target::Object(lions_spell)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(s.characteristics(lions).unwrap().colors, vec![Color::Red]);
    // A permanent, for good.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CHAOSLACE])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHAOSLACE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Red]);
}

#[test]
fn chandras_phoenix_returns_when_red_burn_or_a_red_planeswalker_hits_an_opponent() {
    let s = Scenario::new()
        .graveyard(P0, &[CHANDRAS_PHOENIX])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    // Burning a creature doesn't.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &CHANDRAS_PHOENIX).is_some());
    // A red planeswalker you control.
    let s = Scenario::new()
        .graveyard(P0, &[CHANDRAS_PHOENIX])
        .battlefield(P0, &[CHANDRA_NOVICE_PYROMANCER])
        .build();
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_NOVICE_PYROMANCER,
        "−2",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &CHANDRAS_PHOENIX).is_some());
}

#[test]
fn chandra_novice_pyromancer_pumps_elementals_adds_mana_and_burns() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_NOVICE_PYROMANCER, COBBLEBRUTE, BEAR_CUB])
        .build();
    let walker = bf(&s, P0, &CHANDRA_NOVICE_PYROMANCER);
    let brute = bf(&s, P0, &COBBLEBRUTE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let up = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_NOVICE_PYROMANCER,
        "+1",
        vec![],
    ));
    assert_eq!(loyalty_of(&up, walker), 6);
    assert_eq!(up.power(brute), Some(7));
    assert_eq!(up.power(bear), Some(2));
    let mana = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_NOVICE_PYROMANCER,
        "−1",
        vec![],
    ));
    assert_eq!(mana.player(P0).mana_pool.total(), 2);
    let burn = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_NOVICE_PYROMANCER,
        "−2",
        vec![Target::Object(bear)],
    ));
    assert!(in_graveyard(&burn, P0, &BEAR_CUB));
    assert_eq!(loyalty_of(&burn, walker), 3);
}

#[test]
fn chandra_flames_fury_burns_a_creature_and_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMES_FURY])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &CHANDRA_FLAMES_FURY, CounterKind::Loyalty, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let one = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_FLAMES_FURY,
        "+1",
        vec![Target::Player(P1)],
    ));
    assert_eq!(one.player(P1).life, 18);
    let two = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_FLAMES_FURY,
        "−2",
        vec![Target::Object(bear)],
    ));
    assert!(in_graveyard(&two, P1, &BEAR_CUB));
    assert_eq!(two.player(P1).life, 18);
    let ult = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_FLAMES_FURY,
        "−8",
        vec![Target::Player(P1)],
    ));
    assert_eq!(ult.player(P1).life, 10);
    assert!(in_graveyard(&ult, P1, &BEAR_CUB));
    assert!(in_graveyard(&ult, P1, &SAVANNAH_LIONS));
    assert!(
        ult.find_in_graveyard(P0, &CHANDRA_FLAMES_FURY).is_some(),
        "0 loyalty"
    );
}

#[test]
fn chandra_the_firebrand_copies_the_next_instant_and_hits_up_to_six_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_THE_FIREBRAND])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .counters(P0, &CHANDRA_THE_FIREBRAND, CounterKind::Loyalty, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let ping = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_THE_FIREBRAND,
        "+1",
        vec![Target::Player(P1)],
    ));
    assert_eq!(ping.player(P1).life, 19);
    // −2: the next instant is copied.
    let s2 = resolve_top(&activate_loyalty(&s, &CHANDRA_THE_FIREBRAND, "−2", vec![]));
    let mut s2 = cast(
        &s2,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s2.stack.len(), 2, "the bolt and the copy trigger");
    s2 = resolve_top(&s2);
    while matches!(s2.pending, Some(Decision::EffectChoice { .. })) {
        s2 = choose_targets(&s2, P0, vec![Target::Player(P1)]);
    }
    while !s2.stack.is_empty() {
        s2 = resolve_top(&s2);
    }
    assert_eq!(s2.player(P1).life, 14);
    // −6: each of up to six targets.
    let ult = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_THE_FIREBRAND,
        "−6",
        vec![
            Target::Player(P1),
            Target::Object(bear),
            Target::Object(lions),
        ],
    ));
    assert_eq!(ult.player(P1).life, 14);
    assert!(in_graveyard(&ult, P1, &BEAR_CUB));
    assert!(in_graveyard(&ult, P1, &SAVANNAH_LIONS));
}

#[test]
fn chandra_the_firebrands_copy_trigger_ends_with_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_THE_FIREBRAND])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&activate_loyalty(&s, &CHANDRA_THE_FIREBRAND, "−2", vec![]));
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(s.delayed_triggers.is_empty());
}

#[test]
fn conspicuous_snoop_casts_goblins_from_the_top_and_borrows_their_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSPICUOUS_SNOOP])
        .library(P0, &[FANATICAL_FIREBRAND, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let snoop = bf(&s, P0, &CONSPICUOUS_SNOOP);
    // It has the Goblin's "{T}, Sacrifice this creature" ability.
    let i = ability_index(&s, snoop, "Sacrifice this creature");
    let fired = resolve_top(
        &activate(
            &s,
            P0,
            snoop,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(fired.player(P1).life, 19);
    assert!(in_graveyard(&fired, P0, &CONSPICUOUS_SNOOP));
    // It casts the Goblin from the top of the library.
    let top = find_in_library(&s, P0, &FANATICAL_FIREBRAND).unwrap();
    let s = resolve_top(&cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &FANATICAL_FIREBRAND).is_some());
    // A Forest on top: no borrowed ability, and nothing to cast.
    assert!(s.abilities_of(snoop).iter().all(|a| match a {
        Ability::Activated(a) => !a.text.as_deref().unwrap_or("").contains("Sacrifice"),
        _ => true,
    }));
}

/// Answers a pending "you may cast [the card]" with a cast of it.
fn cast_offered(s: &GameState, targets: Vec<Target>, payment: Payment) -> GameState {
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected to cast the card, got {other:?}"),
    };
    cast_from(s, P0, card, targets, payment).unwrap()
}

#[test]
fn chandra_acolyte_of_flame_adds_loyalty_to_red_walkers() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_ACOLYTE_OF_FLAME, CHANDRA_NOVICE_PYROMANCER])
        .build();
    let acolyte = bf(&s, P0, &CHANDRA_ACOLYTE_OF_FLAME);
    let novice = bf(&s, P0, &CHANDRA_NOVICE_PYROMANCER);
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_ACOLYTE_OF_FLAME,
        "0: Put",
        vec![],
    ));
    assert_eq!(loyalty_of(&s, acolyte), 5);
    assert_eq!(loyalty_of(&s, novice), 6);
}

#[test]
fn chandra_acolyte_of_flame_makes_hasty_elementals_sacrificed_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_ACOLYTE_OF_FLAME])
        .build();
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_ACOLYTE_OF_FLAME,
        "0: Create",
        vec![],
    ));
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        assert!(s.has_keyword(*t, Keyword::Haste));
        assert_eq!(s.characteristics(*t).unwrap().colors, vec![Color::Red]);
    }
    let s = to_trigger_in(&s, Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 0);
}

/// With Doubling Season four Elementals are made and all are sacrificed.
#[test]
fn chandra_acolyte_of_flame_sacrifices_every_doubled_token() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_ACOLYTE_OF_FLAME, DOUBLING_SEASON])
        .build();
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_ACOLYTE_OF_FLAME,
        "0: Create",
        vec![],
    ));
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 4);
    let s = to_trigger_in(&s, Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 0);
}

#[test]
fn chandra_acolyte_of_flame_recasts_a_cheap_spell_and_exiles_it() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_ACOLYTE_OF_FLAME])
        .graveyard(P0, &[LIGHTNING_BOLT, CONE_OF_FLAME])
        .mana(P0, ManaType::Red, 1)
        .build();
    let walker = bf(&s, P0, &CHANDRA_ACOLYTE_OF_FLAME);
    let i = ability_index(&s, walker, "−2");
    let cone = s.find_in_graveyard(P0, &CONE_OF_FLAME).unwrap();
    assert!(
        activate(
            &s,
            P0,
            walker,
            i,
            vec![Target::Object(cone)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_ACOLYTE_OF_FLAME,
        "−2",
        vec![Target::Object(bolt)],
    ));
    let s = resolve_top(&cast_offered(
        &s,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &LIGHTNING_BOLT);
}

#[test]
fn chandra_flames_catalyst_burns_opponents_and_recasts_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMES_CATALYST])
        .graveyard(P0, &[LIGHTNING_BOLT, CANCEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let walker = bf(&s, P0, &CHANDRA_FLAMES_CATALYST);
    let up = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_FLAMES_CATALYST,
        "+1",
        vec![],
    ));
    assert_eq!(up.player(P1).life, 17);
    let i = ability_index(&s, walker, "−2");
    let cancel = s.find_in_graveyard(P0, &CANCEL).unwrap();
    assert!(
        activate(
            &s,
            P0,
            walker,
            i,
            vec![Target::Object(cancel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_FLAMES_CATALYST,
        "−2",
        vec![Target::Object(bolt)],
    ));
    let s = resolve_top(&cast_offered(
        &s,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &LIGHTNING_BOLT);
}

#[test]
fn chandra_flames_catalyst_ultimate_refills_and_makes_spells_from_hand_free() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMES_CATALYST])
        .counters(P0, &CHANDRA_FLAMES_CATALYST, CounterKind::Loyalty, 3)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST, ISLAND])
        .library(P0, &[CONE_OF_FLAME])
        .unknown_library(P0, 8)
        .build();
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_FLAMES_CATALYST,
        "−8",
        vec![],
    ));
    assert!(in_graveyard(&s, P0, &FOREST) && in_graveyard(&s, P0, &ISLAND));
    assert_eq!(s.player(P0).hand.len(), 7);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONE_OF_FLAME,
        vec![
            Target::Player(P1),
            Target::Player(P0),
            Target::Object(bf(&s, P1, &BEAR_CUB)),
        ],
        free(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn chandra_heart_of_fire_discards_and_exiles_three_to_play() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_HEART_OF_FIRE])
        .hand(P0, &[FOREST])
        .library(P0, &[LIGHTNING_BOLT, MOUNTAIN, ISLAND, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_HEART_OF_FIRE,
        "+1: Discard",
        vec![],
    ));
    assert!(in_graveyard(&s, P0, &FOREST));
    assert_eq!(s.player(P0).library.len(), 1);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn chandra_heart_of_fire_pings_and_ultimate_gathers_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_HEART_OF_FIRE])
        .counters(P0, &CHANDRA_HEART_OF_FIRE, CounterKind::Loyalty, 4)
        .graveyard(P0, &[LIGHTNING_BOLT, CANCEL])
        .library(P0, &[FOREST, SHOCK])
        .build();
    let ping = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_HEART_OF_FIRE,
        "+1: Chandra",
        vec![Target::Player(P1)],
    ));
    assert_eq!(ping.player(P1).life, 18);
    let s = resolve_top(&activate_loyalty(&s, &CHANDRA_HEART_OF_FIRE, "−9", vec![]));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![bolt, shock]);
    assert_eq!(s.player(P0).mana_pool.total(), 6);
    assert!(in_graveyard(&s, P0, &CANCEL));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let shock = exiled(&s, &SHOCK);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn chandra_awakened_inferno_cant_be_countered_and_curses_opponents() {
    let s = Scenario::new()
        .hand(P0, &[CHANDRA_AWAKENED_INFERNO, CANCEL])
        .mana(P0, ManaType::Red, 7)
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &CHANDRA_AWAKENED_INFERNO,
        vec![],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let walker = bf(&s, P0, &CHANDRA_AWAKENED_INFERNO);
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_AWAKENED_INFERNO,
        "+2",
        vec![],
    ));
    assert_eq!(loyalty_of(&s, walker), 8);
    let emblem = s.object(s.command[0]).unwrap();
    assert_eq!(emblem.controller, P1);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn chandra_awakened_inferno_sweeps_non_elementals_and_exiles_what_it_kills() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_AWAKENED_INFERNO])
        .battlefield(P1, &[BEAR_CUB, COBBLEBRUTE])
        .build();
    let brute = bf(&s, P1, &COBBLEBRUTE);
    let sweep = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_AWAKENED_INFERNO,
        "−3",
        vec![],
    ));
    assert!(in_graveyard(&sweep, P1, &BEAR_CUB));
    assert_eq!(sweep.object(brute).unwrap().damage, 0);
    let walker = bf(&s, P0, &CHANDRA_AWAKENED_INFERNO);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, walker, "−X");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            walker,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert!(!in_graveyard(&s, P1, &BEAR_CUB));
    exiled(&s, &BEAR_CUB);
    assert_eq!(loyalty_of(&s, walker), 4);
}

#[test]
fn chandra_fire_of_kaladesh_untaps_on_red_spells_and_flips_after_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let chandra = bf(&s, P0, &CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME);
    let i = ability_index(&s, chandra, "{T}: Chandra deals 1");
    let ping = |s: &GameState| {
        resolve_top(
            &activate(
                s,
                P0,
                chandra,
                i,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let shock = |s: &GameState| {
        let s = cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 2, "the untap trigger");
        resolve_top(&resolve_top(&s))
    };
    let s = ping(&s);
    assert!(s.object(chandra).unwrap().tapped);
    let s = shock(&s);
    assert!(!s.object(chandra).unwrap().tapped);
    let s = ping(&shock(&ping(&s)));
    assert_eq!(s.player(P1).life, 20 - 3 - 4);
    let flipped = bf(&s, P0, &CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME);
    assert_ne!(flipped, chandra, "a new object (rule 400.7)");
    assert_eq!(
        s.characteristics(flipped).unwrap().name,
        "Chandra, Roaring Flame"
    );
    assert_eq!(loyalty_of(&s, flipped), 4);
}

#[test]
fn chandra_fire_of_kaladesh_stays_after_less_than_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME])
        .build();
    let chandra = bf(&s, P0, &CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME);
    let i = ability_index(&s, chandra, "{T}: Chandra deals 1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            chandra,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        bf(&s, P0, &CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME),
        chandra
    );
}

#[test]
fn chandra_roaring_flame_burns_and_its_ultimate_curses_the_opponent() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME])
        .battlefield(P1, &[BEAR_CUB])
        .counters(
            P0,
            &CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME,
            CounterKind::Loyalty,
            3,
        )
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = &CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME;
    let up = resolve_top(&activate_loyalty(&s, id, "+1", vec![Target::Player(P1)]));
    assert_eq!(up.player(P1).life, 18);
    let bear = bf(&s, P1, &BEAR_CUB);
    let down = resolve_top(&activate_loyalty(&s, id, "−2", vec![Target::Object(bear)]));
    assert!(in_graveyard(&down, P1, &BEAR_CUB));
    let s = resolve_top(&activate_loyalty(&s, id, "−7", vec![]));
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.command.len(), 1);
    assert_eq!(s.object(s.command[0]).unwrap().controller, P1);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 11);
}

#[test]
fn chandra_pyromaster_pings_a_player_and_their_creature_which_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_PYROMASTER, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let walker = bf(&s, P0, &CHANDRA_PYROMASTER);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, walker, "+1");
    // The creature must be that player's.
    assert!(
        activate(
            &s,
            P0,
            walker,
            i,
            vec![Target::Player(P1), Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&activate_loyalty(
        &s,
        &CHANDRA_PYROMASTER,
        "+1",
        vec![Target::Player(P1), Target::Object(bear)],
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.object(bear).unwrap().damage, 1);
    let s = to_blockers(&attack(&to_attackers(&s), P0, &[lions], P1));
    assert!(try_blocks(&s, &[(bear, lions)]).is_err());
}

#[test]
fn chandra_pyromaster_exiles_the_top_card_to_play() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_PYROMASTER])
        .library(P0, &[MOUNTAIN])
        .build();
    let s = resolve_top(&activate_loyalty(&s, &CHANDRA_PYROMASTER, "0:", vec![]));
    let mountain = exiled(&s, &MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn chandra_pyromaster_ultimate_casts_three_free_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_PYROMASTER])
        .counters(P0, &CHANDRA_PYROMASTER, CounterKind::Loyalty, 3)
        .library(P0, &[FOREST, LIGHTNING_BOLT, FOREST, FOREST, FOREST])
        .unknown_library(P0, 8)
        .build();
    let mut s = resolve_top(&activate_loyalty(&s, &CHANDRA_PYROMASTER, "−7", vec![]));
    assert_eq!(s.exile.len(), 10);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        s = choose(&s, P0, vec![bolt]);
    }
    let mut cast_copies = 0;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    {
        s = cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap();
        cast_copies += 1;
    }
    assert_eq!(cast_copies, 3);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 11);
}

fn sacrificing_all(id: ObjectId, payment: Payment) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..payment
    }
}

/// Resolves the stack, giving each copy the offered new target.
fn resolve_all(s: &GameState, new_target: Target) -> GameState {
    let mut s = s.clone();
    loop {
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            s = choose_targets(&s, P0, vec![new_target]);
        } else if s.stack.is_empty() {
            return s;
        } else {
            s = resolve_top(&s);
        }
    }
}

#[test]
fn crimson_manticore_pings_only_an_attacking_or_blocking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRIMSON_MANTICORE, BEAR_CUB, MOUNTAIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let manticore = bf(&s, P0, &CRIMSON_MANTICORE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let mountain = bf(&s, P0, &MOUNTAIN);
    assert!(s.has_keyword(manticore, Keyword::Flying));
    let s = attack(&s, P0, &[bear], P1);
    let i = ability_index(&s, manticore, "attacking or blocking");
    assert!(
        activate(
            &s,
            P0,
            manticore,
            i,
            vec![Target::Object(lions)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "the Lions aren't in combat"
    );
    let s = activate(
        &s,
        P0,
        manticore,
        i,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(bear).unwrap().damage, 1);
}

#[test]
fn crimson_muckwader_grows_with_a_swamp_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[CRIMSON_MUCKWADER])
        .build();
    let muck = bf(&s, P0, &CRIMSON_MUCKWADER);
    assert_eq!((s.power(muck), s.toughness(muck)), (Some(2), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[CRIMSON_MUCKWADER, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let muck = bf(&s, P0, &CRIMSON_MUCKWADER);
    assert_eq!((s.power(muck), s.toughness(muck)), (Some(3), Some(2)));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let i = ability_index(&s, muck, "Regenerate");
    let s = resolve_top(&activate(&s, P0, muck, i, vec![], Payment::tap(&swamps)).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(muck)],
        Payment::from_pool(),
    ));
    let o = s.object(muck).expect("regenerated");
    assert!(o.tapped);
    assert_eq!(o.damage, 0);
}

#[test]
fn crowds_favor_is_convoked_for_plus_one_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[CANYON_MINOTAUR, BEAR_CUB])
        .hand(P0, &[CROWDS_FAVOR])
        .build();
    let minotaur = bf(&s, P0, &CANYON_MINOTAUR);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P0,
        &CROWDS_FAVOR,
        vec![Target::Object(bear)],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![minotaur])],
            ..Payment::default()
        },
    );
    assert!(
        s.object(minotaur).unwrap().tapped,
        "the red Minotaur paid {{R}}"
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn crucible_of_fire_pumps_only_your_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUCIBLE_OF_FIRE, DRAGON_HATCHLING, BEAR_CUB])
        .battlefield(P1, &[DRAGON_HATCHLING])
        .build();
    let mine = bf(&s, P0, &DRAGON_HATCHLING);
    let theirs = bf(&s, P1, &DRAGON_HATCHLING);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(4)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(0), Some(1)));
    assert_eq!(s.power(bear), Some(2));
}

#[test]
fn cryoclasm_destroys_a_plains_or_island_and_burns_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[PLAINS, MOUNTAIN])
        .hand(P0, &[CRYOCLASM])
        .mana(P0, ManaType::Red, 3)
        .build();
    let plains = bf(&s, P1, &PLAINS);
    let mountain = bf(&s, P1, &MOUNTAIN);
    assert!(
        try_cast(
            &s,
            P0,
            &CRYOCLASM,
            vec![Target::Object(mountain)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRYOCLASM,
        vec![Target::Object(plains)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &PLAINS));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn cyclops_gladiator_may_trade_damage_with_a_defending_creature() {
    let start = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CYCLOPS_GLADIATOR])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .build();
    let cyclops = bf(&start, P0, &CYCLOPS_GLADIATOR);
    let minotaur = bf(&start, P1, &CANYON_MINOTAUR);
    let s = trigger_targets(
        &attack(&start, P0, &[cyclops], P1),
        vec![Target::Object(minotaur)],
    );
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert!(in_graveyard(&yes, P1, &CANYON_MINOTAUR));
    assert_eq!(yes.object(cyclops).unwrap().damage, 3);
    let no = option(&s, P0, 0);
    assert_eq!(no.object(minotaur).unwrap().damage, 0);
    assert_eq!(no.object(cyclops).unwrap().damage, 0);
}

#[test]
fn cyclops_tyrant_has_intimidate_and_cant_block_small_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, CANYON_MINOTAUR])
        .battlefield(P1, &[CYCLOPS_TYRANT])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let minotaur = bf(&s, P0, &CANYON_MINOTAUR);
    let tyrant = bf(&s, P1, &CYCLOPS_TYRANT);
    assert!(s.has_keyword(tyrant, Keyword::Intimidate));
    let s = to_blockers(&attack(&s, P0, &[bear, minotaur], P1));
    assert!(try_blocks(&s, &[(tyrant, bear)]).is_err());
    assert!(try_blocks(&s, &[(tyrant, minotaur)]).is_ok());
}

#[test]
fn daggersail_aeronaut_flies_only_during_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DAGGERSAIL_AERONAUT])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &DAGGERSAIL_AERONAUT), Keyword::Flying));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DAGGERSAIL_AERONAUT])
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &DAGGERSAIL_AERONAUT), Keyword::Flying));
}

#[test]
fn dark_dweller_oracle_sacrifices_a_creature_to_play_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_DWELLER_ORACLE, BEAR_CUB])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let oracle = bf(&s, P0, &DARK_DWELLER_ORACLE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, oracle, "Exile the top card");
    let s = activate(
        &s,
        P0,
        oracle,
        i,
        vec![],
        sacrificing_all(bear, Payment::from_pool()),
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Detonate: X is announced before the target is chosen (601.2b-c), so an
/// artifact with mana value X is a legal target and one with another isn't;
/// it's destroyed and its controller takes X damage.
#[test]
fn detonate_destroys_an_artifact_with_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P1, &[CLOCKWORK_STEED])
        .hand(P0, &[DETONATE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let steed = s.find_on_battlefield(P1, &CLOCKWORK_STEED).unwrap();
    let card = s.find_in_hand(P0, &DETONATE).unwrap();
    let with_x = |x| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(steed)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(3).is_err(), "mana value 4, not 3");
    let s = resolve_top(&with_x(4).unwrap());
    assert!(s.find_on_battlefield(P1, &CLOCKWORK_STEED).is_none());
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn demanding_dragon_deals_five_unless_the_opponent_sacrifices_a_creature() {
    let start = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DEMANDING_DRAGON])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = bf(&start, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &start,
        P0,
        &DEMANDING_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    let sacrificed = choose(&s, P1, vec![bear]);
    assert!(in_graveyard(&sacrificed, P1, &BEAR_CUB));
    assert_eq!(sacrificed.player(P1).life, 20);
    let declined = choose(&s, P1, vec![]);
    assert!(declined.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(declined.player(P1).life, 15);
}

#[test]
fn demanding_dragon_deals_five_to_an_opponent_with_no_creature() {
    let s = Scenario::new()
        .hand(P0, &[DEMANDING_DRAGON])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMANDING_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert!(s.find_on_battlefield(P0, &DEMANDING_DRAGON).is_some());
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn demolish_destroys_an_artifact_or_a_land_but_not_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[WALL_OF_JUNK, MOUNTAIN, BEAR_CUB])
        .hand(P0, &[DEMOLISH])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &DEMOLISH,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    for card in [WALL_OF_JUNK, MOUNTAIN] {
        let target = bf(&s, P1, &card);
        let after = resolve_top(&cast(
            &s,
            P0,
            &DEMOLISH,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(in_graveyard(&after, P1, &card));
    }
}

#[test]
fn destructive_digger_sacrifices_an_artifact_or_land_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[DESTRUCTIVE_DIGGER, MOUNTAIN, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let digger = bf(&s, P0, &DESTRUCTIVE_DIGGER);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, digger, "Draw a card");
    assert!(
        activate(
            &s,
            P0,
            digger,
            i,
            vec![],
            sacrificing_all(bear, Payment::from_pool())
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            digger,
            i,
            vec![],
            sacrificing_all(mountain, Payment::from_pool()),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.object(digger).unwrap().tapped);
}

#[test]
fn destructive_force_sacrifices_five_lands_each_and_deals_five_to_each_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, BEAR_CUB],
        )
        .battlefield(P1, &[PLAINS, PLAINS, WALL_OF_JUNK])
        .hand(P0, &[DESTRUCTIVE_FORCE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let wall = bf(&s, P1, &WALL_OF_JUNK);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESTRUCTIVE_FORCE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(s.find_on_battlefield(P1, &PLAINS).is_none());
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(s.object(wall).unwrap().damage, 5);
}

#[test]
fn destructive_tampering_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[WALL_OF_JUNK])
        .hand(P0, &[DESTRUCTIVE_TAMPERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let wall = bf(&s, P1, &WALL_OF_JUNK);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DESTRUCTIVE_TAMPERING,
        vec![Target::Object(wall)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(in_graveyard(&s, P1, &WALL_OF_JUNK));
}

#[test]
fn destructive_tampering_stops_creatures_without_flying_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, CHANDRAS_SPITFIRE])
        .hand(P0, &[DESTRUCTIVE_TAMPERING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let spitfire = bf(&s, P1, &CHANDRAS_SPITFIRE);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &DESTRUCTIVE_TAMPERING,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let s = to_blockers(&attack(&to_attackers(&s), P0, &[bear], P1));
    assert!(try_blocks(&s, &[(lions, bear)]).is_err());
    assert!(try_blocks(&s, &[(spitfire, bear)]).is_ok());
}

#[test]
fn disintegrate_exiles_a_creature_despite_regeneration() {
    let s = Scenario::new()
        .battlefield(P1, &[DRUDGE_SKELETONS, SWAMP])
        .hand(P0, &[DISINTEGRATE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let skeletons = bf(&s, P1, &DRUDGE_SKELETONS);
    let swamp = bf(&s, P1, &SWAMP);
    let s = cast_x(
        &s,
        P0,
        &DISINTEGRATE,
        vec![Target::Object(skeletons)],
        3,
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, skeletons, "Regenerate");
    let s = activate(&s, P1, skeletons, i, vec![], Payment::tap(&[swamp])).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &DRUDGE_SKELETONS).is_none());
    assert!(!in_graveyard(&s, P1, &DRUDGE_SKELETONS));
    exiled(&s, &DRUDGE_SKELETONS);
}

#[test]
fn disintegrate_deals_x_to_a_player() {
    let s = Scenario::new()
        .hand(P0, &[DISINTEGRATE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DISINTEGRATE,
        vec![Target::Player(P1)],
        4,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn dismissive_pyromancer_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[DISMISSIVE_PYROMANCER])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pyro = bf(&s, P0, &DISMISSIVE_PYROMANCER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, pyro, "Discard a card");
    let s = activate(
        &s,
        P0,
        pyro,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &FOREST));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn dismissive_pyromancer_sacrifices_itself_for_four_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DISMISSIVE_PYROMANCER])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let pyro = bf(&s, P0, &DISMISSIVE_PYROMANCER);
    let minotaur = bf(&s, P1, &CANYON_MINOTAUR);
    let i = ability_index(&s, pyro, "4 damage");
    let s = activate(
        &s,
        P0,
        pyro,
        i,
        vec![Target::Object(minotaur)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &DISMISSIVE_PYROMANCER));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &CANYON_MINOTAUR));
}

#[test]
fn disorder_burns_white_creatures_and_their_controllers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[DISORDER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &DISORDER, vec![], Payment::from_pool()));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.object(theirs).unwrap().damage, 0);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20, "no white creature");
}

#[test]
fn double_vision_copies_only_the_first_instant_or_sorcery_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLE_VISION])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the bolt and the copy trigger");
    let s = resolve_all(&s, Target::Player(P1));
    assert_eq!(s.player(P1).life, 14);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "the second spell isn't copied");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 11);
}

#[test]
fn doublecast_copies_the_next_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[DOUBLECAST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DOUBLECAST, vec![], Payment::from_pool()));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the bolt and the copy trigger");
    let s = resolve_all(&s, Target::Player(P1));
    assert_eq!(s.player(P1).life, 14);
    assert!(s.delayed_triggers.is_empty());
}

#[test]
fn dragon_egg_hatches_a_firebreathing_dragon_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_EGG])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let egg = bf(&s, P0, &DRAGON_EGG);
    assert!(s.has_keyword(egg, Keyword::Defender));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(egg)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let dragon = s.find_on_battlefield_named(P0, "Dragon Token").unwrap();
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(2), Some(2)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(ability_index(&s, dragon, "+1/+0") > 0);
}

#[test]
fn dragon_hatchling_breathes_fire() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_HATCHLING])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hatchling = bf(&s, P0, &DRAGON_HATCHLING);
    assert!(s.has_keyword(hatchling, Keyword::Flying));
    let i = ability_index(&s, hatchling, "+1/+0");
    let s = resolve_top(&activate(&s, P0, hatchling, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, hatchling, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(hatchling), Some(2));
}

/// Dragon Whelp: each {R} pumps it; the fourth activation this turn also
/// sets up its sacrifice at the next end step, the third doesn't.
#[test]
fn dragon_whelp_is_sacrificed_after_four_activations() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_WHELP])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .build();
    let whelp = s.find_on_battlefield(P0, &DRAGON_WHELP).unwrap();
    let index = ability_index(&s, whelp, "gets +1/+0");
    let pump = |s: &GameState| {
        resolve_top(
            &activate(
                s,
                P0,
                whelp,
                index,
                vec![],
                Payment::from_pool().with_pool(vec![0]),
            )
            .unwrap(),
        )
    };
    let s = pump(&pump(&pump(&s)));
    assert_eq!(s.power(whelp), Some(5));
    assert!(s.delayed_triggers.is_empty(), "three times isn't enough");
    let s = pump(&s);
    assert_eq!(s.power(whelp), Some(6));
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &DRAGON_WHELP).is_none());
}

/// Dragon Whelp (rule 701.21a): the delayed "sacrifice this creature" is
/// the activating player's; if another player controls the Whelp by the
/// end step, it isn't sacrificed.
#[test]
fn dragon_whelp_given_away_isnt_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_WHELP])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let whelp = s.find_on_battlefield(P0, &DRAGON_WHELP).unwrap();
    let index = ability_index(&s, whelp, "gets +1/+0");
    let pump = |s: &GameState| {
        resolve_top(
            &activate(
                s,
                P0,
                whelp,
                index,
                vec![],
                Payment::from_pool().with_pool(vec![0]),
            )
            .unwrap(),
        )
    };
    let s = pump(&pump(&pump(&pump(&s))));
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = give_away(&s, P0, whelp);
    assert_eq!(s.object(whelp).unwrap().controller, P1);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P1, &DRAGON_WHELP).is_some());
}

#[test]
fn dragon_roost_makes_a_five_five_flying_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGON_ROOST])
        .mana(P0, ManaType::Red, 7)
        .build();
    let roost = bf(&s, P0, &DRAGON_ROOST);
    let i = ability_index(&s, roost, "Create a 5/5");
    let s = resolve_top(&activate(&s, P0, roost, i, vec![], Payment::from_pool()).unwrap());
    let dragon = s.find_on_battlefield_named(P0, "Dragon Token").unwrap();
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(5), Some(5)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
}

#[test]
fn duct_crawler_stops_a_creature_blocking_it() {
    let s = Scenario::new()
        .battlefield(P0, &[DUCT_CRAWLER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let crawler = bf(&s, P0, &DUCT_CRAWLER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let i = ability_index(&s, crawler, "can't block");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crawler,
            i,
            vec![Target::Object(bear)],
            Payment::tap(&mountains),
        )
        .unwrap(),
    );
    let s = to_blockers(&attack(&to_attackers(&s), P0, &[crawler], P1));
    assert!(try_blocks(&s, &[(bear, crawler)]).is_err());
    assert!(try_blocks(&s, &[(lions, crawler)]).is_ok());
}

#[test]
fn dwarven_catapult_divides_x_evenly_rounded_down_among_their_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB, CANYON_MINOTAUR])
        .hand(P0, &[DWARVEN_CATAPULT])
        .mana(P0, ManaType::Red, 8)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let minotaur = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DWARVEN_CATAPULT,
        vec![Target::Player(P1)],
        7,
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.object(minotaur).unwrap().damage, 2);
    assert_eq!(s.object(mine).unwrap().damage, 0);
    assert_eq!(s.player(P1).life, 20);
}

// ----- Dwarven Demolition Team to Final Fortune ---------------------------------

#[test]
fn dwarven_demolition_team_destroys_only_walls() {
    let s = Scenario::new()
        .battlefield(P0, &[DWARVEN_DEMOLITION_TEAM])
        .battlefield(P1, &[WALL_OF_FROST, BEAR_CUB])
        .build();
    let team = bf(&s, P0, &DWARVEN_DEMOLITION_TEAM);
    let wall = bf(&s, P1, &WALL_OF_FROST);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, team, "Destroy target Wall");
    assert!(
        activate(
            &s,
            P0,
            team,
            i,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        team,
        i,
        vec![Target::Object(wall)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &WALL_OF_FROST));
}

#[test]
fn dwarven_warriors_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[DWARVEN_WARRIORS, BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let warriors = bf(&s, P0, &DWARVEN_WARRIORS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, warriors, "can't be blocked");
    // Power 4 is too much.
    assert!(
        activate(
            &s,
            P0,
            warriors,
            i,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        warriors,
        i,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn dwarven_weaponsmith_sacrifices_an_artifact_in_your_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[DWARVEN_WEAPONSMITH, WALL_OF_JUNK, BEAR_CUB])
        .build();
    let smith = bf(&s, P0, &DWARVEN_WEAPONSMITH);
    let junk = bf(&s, P0, &WALL_OF_JUNK);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, smith, "Sacrifice an artifact");
    let paying = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    // A creature that isn't an artifact can't be sacrificed.
    assert!(activate(&s, P0, smith, i, vec![Target::Object(bear)], paying(bear)).is_err());
    let s2 = activate(&s, P0, smith, i, vec![Target::Object(bear)], paying(junk)).unwrap();
    let s2 = resolve_top(&s2);
    assert!(in_graveyard(&s2, P0, &WALL_OF_JUNK));
    assert_eq!(
        s2.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Not in the main phase.
    let s = Scenario::new()
        .battlefield(P0, &[DWARVEN_WEAPONSMITH, WALL_OF_JUNK, BEAR_CUB])
        .build();
    let smith = bf(&s, P0, &DWARVEN_WEAPONSMITH);
    let junk = bf(&s, P0, &WALL_OF_JUNK);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(activate(&s, P0, smith, i, vec![Target::Object(bear)], paying(junk)).is_err());
}

#[test]
fn earth_elemental_and_fearless_halberdier_are_vanilla() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTH_ELEMENTAL, FEARLESS_HALBERDIER])
        .build();
    let e = bf(&s, P0, &EARTH_ELEMENTAL);
    let h = bf(&s, P0, &FEARLESS_HALBERDIER);
    assert_eq!((s.power(e), s.toughness(e)), (Some(4), Some(5)));
    assert_eq!((s.power(h), s.toughness(h)), (Some(3), Some(2)));
}

/// Earthbind: it enters attached (303.4f), so its intervening "if" sees a
/// flyer: 2 damage and it loses flying; on a creature without flying it
/// doesn't trigger.
#[test]
fn earthbind_grounds_a_flyer() {
    let s = Scenario::new()
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .hand(P0, &[EARTHBIND, EARTHBIND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTHBIND,
        vec![Target::Object(air)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    assert_eq!(s.object(air).unwrap().damage, 2);
    assert!(!s.has_keyword(air, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTHBIND,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no flying, no trigger");
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn earth_servant_gets_toughness_for_each_mountain_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTH_SERVANT, MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let servant = bf(&s, P0, &EARTH_SERVANT);
    assert_eq!(s.power(servant), Some(4));
    assert_eq!(s.toughness(servant), Some(6));
}

#[test]
fn earthquake_hits_ground_creatures_and_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[EARTHQUAKE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EARTHQUAKE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.object(angel).unwrap().damage, 0);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn creature_burn_spells_deal_their_damage() {
    for (spell, mana, damage) in [
        (ELECTRIFY, 4, 4),
        (ENGULFING_ERUPTION, 4, 5),
        (FIERY_FINISH, 6, 7),
    ] {
        let s = Scenario::new()
            .battlefield(P1, &[GIGANTOSAURUS])
            .hand(P0, std::slice::from_ref(&spell))
            .mana(P0, ManaType::Red, mana)
            .build();
        let wurm = bf(&s, P1, &GIGANTOSAURUS);
        // A player isn't a legal target.
        assert!(
            try_cast(
                &s,
                P0,
                &spell,
                vec![Target::Player(P1)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &spell,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        ));
        assert_eq!(s.object(wurm).unwrap().damage, damage);
    }
}

#[test]
fn ember_hauler_sacrifices_to_deal_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBER_HAULER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hauler = bf(&s, P0, &EMBER_HAULER);
    let i = ability_index(&s, hauler, "2 damage to any target");
    let s = activate(
        &s,
        P0,
        hauler,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &EMBER_HAULER));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn embermaw_hellion_adds_one_to_your_other_red_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBERMAW_HELLION])
        .battlefield(P1, &[GIGANTOSAURUS])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hellion = bf(&s, P0, &EMBERMAW_HELLION);
    let wurm = bf(&s, P1, &GIGANTOSAURUS);
    assert!(s.has_keyword(hellion, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(wurm).unwrap().damage, 3);
    // An opponent's red source isn't boosted.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EMBERMAW_HELLION])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn enrage_gives_plus_x_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ENRAGE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ENRAGE,
        vec![Target::Object(bear)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(2));
}

#[test]
fn enthralling_victor_steals_a_small_creature_for_the_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ENTHRALLING_VICTOR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTHRALLING_VICTOR,
        vec![],
        Payment::from_pool(),
    ));
    // Serra Angel's power is too high.
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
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
    }
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    let o = s.object(bear).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn eternal_warrior_gives_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ETERNAL_WARRIOR])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(bear, Keyword::Vigilance));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETERNAL_WARRIOR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

/// Exquisite Firecraft: 4 damage; with spell mastery (two instant or
/// sorcery cards in its caster's graveyard) Counterspell can't counter it,
/// without, it can.
#[test]
fn exquisite_firecraft_cant_be_countered_with_spell_mastery() {
    let answered = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[EXQUISITE_FIRECRAFT])
            .graveyard(P0, graveyard)
            .hand(P1, &[COUNTERSPELL])
            .mana(P0, ManaType::Red, 3)
            .mana(P1, ManaType::Blue, 2)
            .build();
        let s = cast(
            &s,
            P0,
            &EXQUISITE_FIRECRAFT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let firecraft = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &COUNTERSPELL,
            vec![Target::Object(firecraft)],
            Payment::from_pool(),
        );
        resolve_top(&resolve_top(&s))
    };
    let mastery = answered(&[LIGHTNING_BOLT, LIGHTNING_BOLT]);
    assert_eq!(mastery.player(P1).life, 16);
    let without = answered(&[LIGHTNING_BOLT]);
    assert_eq!(without.player(P1).life, 20);
}

#[test]
fn fervor_gives_your_creatures_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[FERVOR, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert!(!s.has_keyword(lions, Keyword::Haste));
}

/// Final Fortune, then another extra turn created afterwards (taken
/// first, 500.7): its controller survives that turn's end step and loses
/// at the end step of Final Fortune's own extra turn.
#[test]
fn final_fortune_loses_at_the_end_of_its_own_extra_turn() {
    let walk = CardDefinition::sorcery(OracleId::new("test-walk"), "Walk", "{0}").spell(
        vec![],
        Effect::ExtraTurn {
            player: PlayerRef::Controller,
            rules: vec![],
        },
    );
    let s = Scenario::new()
        .hand(P0, &[FINAL_FORTUNE])
        .card_in_hand(P0, walk)
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &FINAL_FORTUNE, vec![], Payment::from_pool()));
    let walk = s.find_in_hand_named(P0, "Walk").unwrap();
    let s = resolve_top(&cast_from(&s, P0, walk, vec![], Payment::from_pool()).unwrap());
    let end_of = |turn: u32| move |s: &GameState| s.turn.number == turn && s.turn.step == Step::End;
    let s = advance_until(&s, end_of(2));
    assert_eq!(s.turn.active_player, P0);
    assert!(s.stack.is_empty(), "not the Walk's extra turn");
    let s = advance_until(&s, end_of(3));
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!s.player(P0).in_game());
}

#[test]
fn fiery_conclusion_sacrifices_a_creature_to_deal_five() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GIGANTOSAURUS])
        .hand(P0, &[FIERY_CONCLUSION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let wurm = bf(&s, P1, &GIGANTOSAURUS);
    // The sacrifice is required.
    assert!(
        try_cast(
            &s,
            P0,
            &FIERY_CONCLUSION,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIERY_CONCLUSION,
        vec![Target::Object(wurm)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(s.object(wurm).unwrap().damage, 5);
}

#[test]
fn fiery_hellhound_firebreathes() {
    let s = Scenario::new()
        .battlefield(P0, &[FIERY_HELLHOUND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hound = bf(&s, P0, &FIERY_HELLHOUND);
    let i = ability_index(&s, hound, "+1/+0");
    let s = activate(&s, P0, hound, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = activate(&s, P0, hound, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(hound), Some(4));
    assert_eq!(s.toughness(hound), Some(2));
}

#[test]
fn fiery_impulse_deals_three_with_spell_mastery() {
    for (graveyard, damage) in [(vec![LIGHTNING_BOLT], 2), (vec![LIGHTNING_BOLT, SHOCK], 3)] {
        let s = Scenario::new()
            .battlefield(P1, &[GIGANTOSAURUS])
            .graveyard(P0, &graveyard)
            .hand(P0, &[FIERY_IMPULSE])
            .mana(P0, ManaType::Red, 1)
            .build();
        let wurm = bf(&s, P1, &GIGANTOSAURUS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &FIERY_IMPULSE,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        ));
        assert_eq!(s.object(wurm).unwrap().damage, damage);
    }
}

/// Flameblast Dragon: paying {X}{R} with four Mountains is X = 3 (the {R}
/// is paid too, 107.3), so 3 damage; declining deals none.
#[test]
fn flameblast_dragon_pays_x_and_r_for_x_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[FLAMEBLAST_DRAGON, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .build();
    let dragon = s.find_on_battlefield(P0, &FLAMEBLAST_DRAGON).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = attack(&s, P0, &[dragon], P1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P1).life, 20);
    let paid = pay(&s, P0, Some(Payment::tap(&mountains)));
    assert_eq!(paid.player(P1).life, 17);
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
}

#[test]
fn fire_drake_pumps_only_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_DRAKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let drake = bf(&s, P0, &FIRE_DRAKE);
    assert!(s.has_keyword(drake, Keyword::Flying));
    let i = ability_index(&s, drake, "+1/+0");
    let s = resolve_top(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(drake), Some(2));
    assert!(activate(&s, P0, drake, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn fire_servant_doubles_red_instant_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_SERVANT])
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
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn fire_servant_leaves_creature_damage_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_SERVANT, FLAMEWAVE_INVOKER])
        .mana(P0, ManaType::Red, 8)
        .build();
    let invoker = bf(&s, P0, &FLAMEWAVE_INVOKER);
    let i = ability_index(&s, invoker, "5 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            invoker,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 15, "Flamewave Invoker deals 5");
}

#[test]
fn firebreathing_pumps_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FIREBREATHING, P0, &BEAR_CUB)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let aura = bf(&s, P0, &FIREBREATHING);
    let i = ability_index(&s, aura, "+1/+0");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
}

#[test]
fn firewing_phoenix_returns_from_the_graveyard_to_hand() {
    let s = Scenario::new()
        .graveyard(P0, &[FIREWING_PHOENIX])
        .mana(P0, ManaType::Red, 4)
        .build();
    let phoenix = s.find_in_graveyard(P0, &FIREWING_PHOENIX).unwrap();
    let i = ability_index(&s, phoenix, "Return this card");
    let s = resolve_top(&activate(&s, P0, phoenix, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FIREWING_PHOENIX).is_some());
    assert!(!in_graveyard(&s, P0, &FIREWING_PHOENIX));
}

#[test]
fn fissure_destroys_a_land_or_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .hand(P0, &[FISSURE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let bear = bf(&s, P1, &BEAR_CUB);
    let land = resolve_top(&cast(
        &s,
        P0,
        &FISSURE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&land, P1, &FOREST));
    let creature = resolve_top(&cast(
        &s,
        P0,
        &FISSURE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&creature, P1, &BEAR_CUB));
}

#[test]
fn fists_of_the_anvil_gives_plus_four_zero() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FISTS_OF_THE_ANVIL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FISTS_OF_THE_ANVIL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(6), Some(2)));
}

#[test]
fn fit_of_rage_gives_plus_three_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FIT_OF_RAGE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIT_OF_RAGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn flame_spirit_and_flowstone_creatures_pump_themselves() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAME_SPIRIT, FLOWSTONE_CRUSHER, FLOWSTONE_SHAMBLER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let spirit = bf(&s, P0, &FLAME_SPIRIT);
    let crusher = bf(&s, P0, &FLOWSTONE_CRUSHER);
    let shambler = bf(&s, P0, &FLOWSTONE_SHAMBLER);
    let mut s = s;
    for (id, text) in [(spirit, "+1/+0"), (crusher, "+1/-1"), (shambler, "+1/-1")] {
        let i = ability_index(&s, id, text);
        s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    }
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(3)));
    assert_eq!((s.power(crusher), s.toughness(crusher)), (Some(5), Some(3)));
    assert_eq!(
        (s.power(shambler), s.toughness(shambler)),
        (Some(3), Some(1))
    );
}

#[test]
fn flame_sweep_spares_only_your_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRD_MAIDEN, BEAR_CUB])
        .battlefield(P1, &[BIRD_MAIDEN])
        .hand(P0, &[FLAME_SWEEP])
        .mana(P0, ManaType::Red, 3)
        .build();
    let mine = bf(&s, P0, &BIRD_MAIDEN);
    let s = resolve_top(&cast(&s, P0, &FLAME_SWEEP, vec![], Payment::from_pool()));
    assert_eq!(s.object(mine).unwrap().damage, 0);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &BIRD_MAIDEN));
}

#[test]
fn flames_of_the_firebrand_divides_three_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[FLAMES_OF_THE_FIREBRAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLAMES_OF_THE_FIREBRAND,
        vec![
            Target::Object(bear),
            Target::Object(lions),
            Target::Player(P1),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bear).unwrap().damage, 1);
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn flameshadow_conjuring_copies_an_entering_creature_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMESHADOW_CONJURING, MOUNTAIN])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[mountain])));
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert_eq!(bears.len(), 2);
    let token = *bears
        .iter()
        .find(|id| s.object(**id).unwrap().card.is_token)
        .unwrap();
    assert!(s.has_keyword(token, Keyword::Haste));
    // The token entering doesn't trigger it again.
    assert!(s.stack.is_empty());
    let s = to_trigger_in(&s, Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 1);
}

/// Flameshadow Conjuring: with Doubling Season, both tokens are exiled at
/// the end step (rule 603.7c).
#[test]
fn flameshadow_conjuring_exiles_every_token_a_doubler_made() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMESHADOW_CONJURING, MOUNTAIN, DOUBLING_SEASON])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[mountain])));
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 3);
    let s = to_trigger_in(&s, Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 1);
}

#[test]
fn flamewave_invoker_hits_a_player_for_five() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEWAVE_INVOKER])
        .mana(P0, ManaType::Red, 8)
        .build();
    let invoker = bf(&s, P0, &FLAMEWAVE_INVOKER);
    let i = ability_index(&s, invoker, "5 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            invoker,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn flare_pings_and_draws_at_the_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FLARE])
        .library(P0, &[FOREST])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLARE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    // The next turn is the opponent's; its upkeep draws you the card.
    let s = to_trigger_in(&s, Step::Upkeep);
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn flashfires_destroys_all_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, MOUNTAIN])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P0, &[FLASHFIRES])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &FLASHFIRES, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(s.find_on_battlefield(P1, &PLAINS).is_none());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn fleshpulper_giant_may_destroy_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[FLESHPULPER_GIANT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLESHPULPER_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    let yes = option(&s, P0, 1);
    assert!(in_graveyard(&yes, P1, &BEAR_CUB));
    let no = option(&s, P0, 0);
    assert!(no.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn fling_throws_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[FLING])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLING,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(angel)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_graveyard(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn flowstone_slide_gives_every_creature_plus_x_minus_x() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[FLOWSTONE_SLIDE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FLOWSTONE_SLIDE,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(5), Some(3)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(1)));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

#[test]
fn forge_devil_pings_a_creature_and_you() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FORGE_DEVIL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(&s, P0, &FORGE_DEVIL, vec![], Payment::from_pool()));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(lions)]));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn form_of_the_dragon_sets_your_life_to_five_at_each_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[FORM_OF_THE_DRAGON])
        .life(P0, 12)
        .build();
    let s = to_trigger_in(&s, Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 5);
}

#[test]
fn form_of_the_dragon_burns_in_your_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FORM_OF_THE_DRAGON])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn form_of_the_dragon_stops_creatures_without_flying_attacking_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FORM_OF_THE_DRAGON])
        .battlefield(P1, &[BEAR_CUB, BIRD_MAIDEN])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let bird = bf(&s, P1, &BIRD_MAIDEN);
    let declare = |who: ObjectId| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: who,
                    target: AttackTarget::Player(P0),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(bear).is_err());
    assert!(declare(bird).is_ok());
}

#[test]
fn foundry_street_denizen_pumps_when_another_red_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUNDRY_STREET_DENIZEN])
        .hand(P0, &[GOBLIN_ASSAILANT, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let denizen = bf(&s, P0, &FOUNDRY_STREET_DENIZEN);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a green creature doesn't trigger it");
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_ASSAILANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(denizen), Some(2));
}

#[test]
fn fry_burns_only_a_white_or_blue_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[FRY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &FRY,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
}

#[test]
fn furious_rise_exiles_a_card_to_play_with_a_big_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FURIOUS_RISE, SERRA_ANGEL, MOUNTAIN])
        .library(P0, &[LIGHTNING_BOLT])
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = to_trigger_in(&s, Step::End);
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = act(
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::tap(&[mountain]))
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn furious_rise_does_nothing_without_power_four() {
    let s = Scenario::new()
        .battlefield(P0, &[FURIOUS_RISE, BEAR_CUB])
        .library(P0, &[LIGHTNING_BOLT])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

#[test]
fn furnace_of_rath_doubles_all_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[FURNACE_OF_RATH])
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
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn furnace_whelp_flies_and_breathes_fire() {
    let s = Scenario::new()
        .battlefield(P0, &[FURNACE_WHELP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let whelp = bf(&s, P0, &FURNACE_WHELP);
    assert!(s.has_keyword(whelp, Keyword::Flying));
    let i = ability_index(&s, whelp, "+1/+0");
    let s = resolve_top(&activate(&s, P0, whelp, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, whelp, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(whelp), Some(4));
}

#[test]
fn furor_of_the_bitten_pumps_and_forces_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FUROR_OF_THE_BITTEN, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.object(bear).unwrap().is_attacking());
}

#[test]
fn gadrak_attacks_only_with_four_artifacts() {
    for (clocks, can_attack) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[GADRAK_THE_CROWN_SCOURGE])
            .battlefield(P0, &vec![CLOCK_OF_OMENS; clocks])
            .build();
        let gadrak = bf(&s, P0, &GADRAK_THE_CROWN_SCOURGE);
        assert!(s.has_keyword(gadrak, Keyword::Flying));
        let s = to_attackers(&s);
        let declared = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: gadrak,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(declared.is_ok(), can_attack, "{clocks} artifacts");
    }
}

#[test]
fn gadrak_makes_a_treasure_for_each_nontoken_creature_that_died() {
    let s = Scenario::new()
        .battlefield(P0, &[GADRAK_THE_CROWN_SCOURGE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FLAME_SWEEP])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FLAME_SWEEP, vec![], Payment::from_pool()));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    let s = to_trigger_in(&s, Step::End);
    let s = resolve_top(&s);
    let treasures = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 2);
}

#[test]
fn generator_servant_mana_hastes_a_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GENERATOR_SERVANT])
        .hand(P0, &[GOBLIN_ASSAILANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let servant = bf(&s, P0, &GENERATOR_SERVANT);
    let s = activate(&s, P0, servant, 0, vec![], Payment::default()).unwrap();
    assert!(in_graveyard(&s, P0, &GENERATOR_SERVANT));
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_ASSAILANT,
        vec![],
        Payment::from_pool(),
    ));
    let assailant = bf(&s, P0, &GOBLIN_ASSAILANT);
    assert!(s.has_keyword(assailant, Keyword::Haste));
}

#[test]
fn ghirapur_aether_grid_taps_two_artifacts_to_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[GHIRAPUR_AETHER_GRID, CLOCK_OF_OMENS, CLOCK_OF_OMENS])
        .build();
    let grid = bf(&s, P0, &GHIRAPUR_AETHER_GRID);
    let clocks = s.find_all_on_battlefield(P0, &CLOCK_OF_OMENS);
    let i = ability_index(&s, grid, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            grid,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Tap(clocks.clone())],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(clocks.iter().all(|c| s.object(*c).unwrap().tapped));
}

#[test]
fn ghirapur_gearcrafter_makes_a_thopter() {
    let s = Scenario::new()
        .hand(P0, &[GHIRAPUR_GEARCRAFTER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHIRAPUR_GEARCRAFTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(1), Some(1)));
}

#[test]
fn ghitu_fire_eater_throws_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GHITU_FIRE_EATER])
        .attached(P0, &GIANT_STRENGTH, P0, &GHITU_FIRE_EATER)
        .build();
    let eater = bf(&s, P0, &GHITU_FIRE_EATER);
    assert_eq!(s.power(eater), Some(4), "Giant Strength gives +2/+2");
    let i = ability_index(&s, eater, "equal to its power");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            eater,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &GHITU_FIRE_EATER));
    assert_eq!(s.player(P1).life, 16, "its power as it last existed");
}

#[test]
fn glint_horn_buccaneer_loots_while_attacking_and_pings_on_discard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GLINT_HORN_BUCCANEER, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let buccaneer = bf(&s, P0, &GLINT_HORN_BUCCANEER);
    assert!(s.has_keyword(buccaneer, Keyword::Haste));
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, buccaneer, "Draw a card");
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::tap(&mountains)
    };
    assert!(
        activate(&s, P0, buccaneer, i, vec![], payment.clone()).is_err(),
        "not attacking"
    );
    let s = attack(&s, P0, &[buccaneer], P1);
    let s = activate(&s, P0, buccaneer, i, vec![], payment).unwrap();
    // The discard trigger is above the ability.
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn goblin_arsonist_may_ping_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_ARSONIST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let arsonist = bf(&s, P0, &GOBLIN_ARSONIST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(arsonist)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(option(&s, P0, 1).player(P1).life, 19);
    assert_eq!(option(&s, P0, 0).player(P1).life, 20);
}

#[test]
fn goblin_artillery_hits_a_target_and_you() {
    let s = Scenario::new().battlefield(P0, &[GOBLIN_ARTILLERY]).build();
    let artillery = bf(&s, P0, &GOBLIN_ARTILLERY);
    let i = ability_index(&s, artillery, "2 damage");
    let first = s.history.this_turn.len();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            artillery,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(source_damage_since(&s, first), vec![5]);
}

#[test]
fn goblin_assailant_and_chariot_are_plain_goblins() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_ASSAILANT, GOBLIN_CHARIOT])
        .build();
    let assailant = bf(&s, P0, &GOBLIN_ASSAILANT);
    let chariot = bf(&s, P0, &GOBLIN_CHARIOT);
    assert_eq!(
        (s.power(assailant), s.toughness(assailant)),
        (Some(2), Some(2))
    );
    assert!(!s.has_keyword(assailant, Keyword::Haste));
    assert!(s.has_keyword(chariot, Keyword::Haste));
}

#[test]
fn goblin_balloon_brigade_gains_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BALLOON_BRIGADE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let brigade = bf(&s, P0, &GOBLIN_BALLOON_BRIGADE);
    assert!(!s.has_keyword(brigade, Keyword::Flying));
    let i = ability_index(&s, brigade, "gains flying");
    let s = resolve_top(&activate(&s, P0, brigade, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(brigade, Keyword::Flying));
}

#[test]
fn goblin_battle_jester_stops_a_blocker_when_you_cast_a_red_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BATTLE_JESTER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let jester = bf(&s, P0, &GOBLIN_BATTLE_JESTER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = trigger_targets(&s, vec![Target::Object(bear)]);
    let s = resolve_top(&resolve_top(&s));
    let s = to_blockers(&attack(&to_attackers(&s), P0, &[jester], P1));
    assert!(try_blocks(&s, &[(bear, jester)]).is_err());
}

#[test]
fn goblin_bird_grabber_needs_a_flier_to_fly() {
    let base = Scenario::new()
        .battlefield(P0, &[GOBLIN_BIRD_GRABBER])
        .mana(P0, ManaType::Red, 1);
    let s = base.clone().build();
    let grabber = bf(&s, P0, &GOBLIN_BIRD_GRABBER);
    let i = ability_index(&s, grabber, "gains flying");
    assert!(activate(&s, P0, grabber, i, vec![], Payment::from_pool()).is_err());
    let s = base.battlefield(P0, &[BIRD_MAIDEN]).build();
    let grabber = bf(&s, P0, &GOBLIN_BIRD_GRABBER);
    let s = resolve_top(&activate(&s, P0, grabber, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(grabber, Keyword::Flying));
}

#[test]
fn goblin_brigand_attacks_each_combat() {
    let s = Scenario::new().battlefield(P0, &[GOBLIN_BRIGAND]).build();
    let brigand = bf(&s, P0, &GOBLIN_BRIGAND);
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[brigand], P1);
    assert!(s.object(brigand).unwrap().is_attacking());
}

#[test]
fn goblin_chieftain_pumps_and_hastes_your_other_goblins() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_CHIEFTAIN, GOBLIN_ASSAILANT, BEAR_CUB])
        .battlefield(P1, &[GOBLIN_ASSAILANT])
        .build();
    let chieftain = bf(&s, P0, &GOBLIN_CHIEFTAIN);
    let mine = bf(&s, P0, &GOBLIN_ASSAILANT);
    let theirs = bf(&s, P1, &GOBLIN_ASSAILANT);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert!(s.has_keyword(mine, Keyword::Haste));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Haste));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(chieftain), Some(2));
    assert!(s.has_keyword(chieftain, Keyword::Haste));
}

#[test]
fn goblin_digging_team_destroys_a_wall() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_DIGGING_TEAM])
        .battlefield(P1, &[WALL_OF_FROST, BEAR_CUB])
        .build();
    let team = bf(&s, P0, &GOBLIN_DIGGING_TEAM);
    let wall = bf(&s, P1, &WALL_OF_FROST);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, team, "Destroy target Wall");
    assert!(
        activate(
            &s,
            P0,
            team,
            i,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            team,
            i,
            vec![Target::Object(wall)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &GOBLIN_DIGGING_TEAM));
    assert!(in_graveyard(&s, P1, &WALL_OF_FROST));
}
fn blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn goblin_tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == "Goblin Token")
        .map(|o| o.id)
        .collect()
}

#[test]
fn goblin_diplomats_makes_each_creature_attack_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_DIPLOMATS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let diplomats = bf(&s, P0, &GOBLIN_DIPLOMATS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(!s.must_attack(bear));
    let i = ability_index(&s, diplomats, "attacks this turn");
    let s = resolve_top(&activate(&s, P0, diplomats, i, vec![], Payment::default()).unwrap());
    assert!(s.must_attack(bear));
    assert!(s.must_attack(lions), "each creature, whoever controls it");
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Bear Cub has to attack"
    );
}

#[test]
fn goblin_elite_infantry_shrinks_when_it_becomes_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_ELITE_INFANTRY])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let infantry = bf(&s, P0, &GOBLIN_ELITE_INFANTRY);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&to_attackers(&s), P0, &[infantry], P1);
    let s = block(&blockers(&s), P1, bear, infantry);
    assert_eq!(s.stack.len(), 1, "the becomes-blocked trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(infantry), Some(1));
    assert_eq!(s.toughness(infantry), Some(1));
}

#[test]
fn goblin_elite_infantry_shrinks_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_ELITE_INFANTRY])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let infantry = bf(&s, P0, &GOBLIN_ELITE_INFANTRY);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[bear], P0);
    let s = block(&blockers(&s), P0, infantry, bear);
    assert_eq!(s.stack.len(), 1, "the blocks trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(infantry), Some(1));
    assert_eq!(s.toughness(infantry), Some(1));
}

#[test]
fn goblin_fireslinger_pings_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_FIRESLINGER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let slinger = bf(&s, P0, &GOBLIN_FIRESLINGER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, slinger, "1 damage");
    assert!(
        activate(
            &s,
            P0,
            slinger,
            i,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err(),
        "a player or planeswalker only"
    );
    let s = activate(
        &s,
        P0,
        slinger,
        i,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn goblin_gardener_destroys_a_land_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_GARDENER])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let gardener = bf(&s, P0, &GOBLIN_GARDENER);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(gardener)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P0, &GOBLIN_GARDENER));
    let s = trigger_targets(&s, vec![Target::Object(mountain)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &MOUNTAIN));
}

#[test]
fn goblin_glider_and_goblin_raider_cant_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_GLIDER, GOBLIN_RAIDER])
        .build();
    let glider = bf(&s, P0, &GOBLIN_GLIDER);
    let raider = bf(&s, P0, &GOBLIN_RAIDER);
    assert!(s.has_keyword(glider, Keyword::Flying));
    assert!(s.cant_block(glider));
    assert!(s.cant_block(raider));
    assert_eq!((s.power(raider), s.toughness(raider)), (Some(2), Some(2)));
}

#[test]
fn goblin_grenade_sacrifices_a_goblin_for_five_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_HERO, BEAR_CUB])
        .hand(P0, &[GOBLIN_GRENADE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hero = bf(&s, P0, &GOBLIN_HERO);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &GOBLIN_GRENADE,
            vec![Target::Player(P1)],
            sacrificing(bear)
        )
        .is_err(),
        "only a Goblin"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_GRENADE,
        vec![Target::Player(P1)],
        sacrificing(hero),
    ));
    assert!(in_graveyard(&s, P0, &GOBLIN_HERO));
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn goblin_hero_piker_and_roughrider_are_vanilla() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_HERO, GOBLIN_PIKER, GOBLIN_ROUGHRIDER])
        .build();
    for (card, pt) in [
        (GOBLIN_HERO, (2, 2)),
        (GOBLIN_PIKER, (2, 1)),
        (GOBLIN_ROUGHRIDER, (3, 2)),
    ] {
        let id = bf(&s, P0, &card);
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
        assert!(s.characteristics(id).unwrap().has_subtype("Goblin"));
    }
}

#[test]
fn goblin_instigator_brings_a_goblin_token() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_INSTIGATOR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_INSTIGATOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let tokens = goblin_tokens(&s, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(
        (s.power(tokens[0]), s.toughness(tokens[0])),
        (Some(1), Some(1))
    );
}

#[test]
fn goblin_king_pumps_other_goblins_and_gives_mountainwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_KING, GOBLIN_HERO, BEAR_CUB])
        .battlefield(P1, &[GOBLIN_PIKER])
        .build();
    let king = bf(&s, P0, &GOBLIN_KING);
    let hero = bf(&s, P0, &GOBLIN_HERO);
    let bear = bf(&s, P0, &BEAR_CUB);
    let piker = bf(&s, P1, &GOBLIN_PIKER);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(3)));
    assert!(s.has_keyword(hero, Keyword::Mountainwalk));
    assert_eq!(
        (s.power(piker), s.toughness(piker)),
        (Some(3), Some(2)),
        "an opponent's Goblin too"
    );
    assert!(s.has_keyword(piker, Keyword::Mountainwalk));
    assert_eq!((s.power(king), s.toughness(king)), (Some(2), Some(2)));
    assert!(!s.has_keyword(king, Keyword::Mountainwalk));
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Mountainwalk));
}

#[test]
fn goblin_lore_draws_four_then_discards_three_at_random() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_LORE])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GOBLIN_LORE, vec![], Payment::from_pool()));
    assert!(s.pending.is_none(), "at random: no choice");
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 4, "three lands and the Lore");
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn goblin_matron_may_tutor_a_goblin() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_MATRON])
        .library(P0, &[FOREST, GOBLIN_HERO, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &GOBLIN_MATRON, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // Declined: no search.
    let no = option(&s, P0, 0);
    assert!(no.pending.is_none());
    assert_eq!(no.player(P0).hand.len(), 0);
    let yes = option(&s, P0, 1);
    let hero = find_in_library(&yes, P0, &GOBLIN_HERO).unwrap();
    let forest = find_in_library(&yes, P0, &FOREST).unwrap();
    assert!(
        apply(
            &yes,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Goblin card only"
    );
    let yes = choose(&yes, P0, vec![hero]);
    assert!(yes.find_in_hand(P0, &GOBLIN_HERO).is_some());
    assert_eq!(yes.player(P0).library.len(), 2);
}

#[test]
fn goblin_motivator_gives_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_MOTIVATOR])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let motivator = bf(&s, P0, &GOBLIN_MOTIVATOR);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(bear, Keyword::Haste));
    let i = ability_index(&s, motivator, "haste");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            motivator,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    assert!(s.object(bear).unwrap().attacking.is_some());
}

#[test]
fn goblin_mountaineer_spelunkers_and_sky_raider_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GOBLIN_MOUNTAINEER, GOBLIN_SPELUNKERS, GOBLIN_SKY_RAIDER],
        )
        .build();
    let mountaineer = bf(&s, P0, &GOBLIN_MOUNTAINEER);
    let spelunkers = bf(&s, P0, &GOBLIN_SPELUNKERS);
    let raider = bf(&s, P0, &GOBLIN_SKY_RAIDER);
    assert!(s.has_keyword(mountaineer, Keyword::Mountainwalk));
    assert!(s.has_keyword(spelunkers, Keyword::Mountainwalk));
    assert!(s.has_keyword(raider, Keyword::Flying));
    assert_eq!(s.power(spelunkers), Some(2));
    assert_eq!(s.toughness(raider), Some(2));
}

#[test]
fn goblin_piledriver_gets_two_power_per_other_attacking_goblin() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GOBLIN_PILEDRIVER, GOBLIN_HERO, GOBLIN_PIKER, BEAR_CUB],
        )
        .battlefield(P1, &[CORAL_MERFOLK])
        .build();
    let driver = bf(&s, P0, &GOBLIN_PILEDRIVER);
    let hero = bf(&s, P0, &GOBLIN_HERO);
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let merfolk = bf(&s, P1, &CORAL_MERFOLK);
    let s = attack(&to_attackers(&s), P0, &[driver, hero, piker, bear], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(driver), Some(5), "1 + 2 for each of two Goblins");
    assert_eq!(s.toughness(driver), Some(2));
    // Protection from blue: the blue Merfolk can't block it.
    let s = blockers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: merfolk,
                    attacker: driver
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn goblin_rabblemaster_makes_hasty_goblins_that_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_RABBLEMASTER, GOBLIN_HERO, BEAR_CUB])
        .build();
    let rabble = bf(&s, P0, &GOBLIN_RABBLEMASTER);
    let hero = bf(&s, P0, &GOBLIN_HERO);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let token = goblin_tokens(&s, P0)[0];
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(s.must_attack(hero));
    assert!(s.must_attack(token));
    assert!(!s.must_attack(rabble), "other Goblins");
    assert!(!s.must_attack(bear), "Goblins only");
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = attack(&s, P0, &[rabble, hero, token], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(rabble), Some(4), "+1/+0 for each of two Goblins");
}

#[test]
fn goblin_ringleader_takes_all_revealed_goblins() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_RINGLEADER])
        .library(P0, &[GOBLIN_HERO, FOREST, GOBLIN_PIKER, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_RINGLEADER,
        vec![],
        Payment::from_pool(),
    ));
    let ringleader = bf(&s, P0, &GOBLIN_RINGLEADER);
    assert!(s.has_keyword(ringleader, Keyword::Haste));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &GOBLIN_HERO).is_some());
    assert!(s.find_in_hand(P0, &GOBLIN_PIKER).is_some());
    // The rest go on the bottom in the order P0 chooses.
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![island, forest])
    } else {
        s
    };
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library[0], "Mountain");
    assert_eq!(library.len(), 3);
}

#[test]
fn goblin_shortcutter_stops_a_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GOBLIN_SHORTCUTTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_SHORTCUTTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = trigger_targets(&s, vec![Target::Object(lions)]);
    assert!(!s.cant_block(lions));
    let s = resolve_top(&s);
    assert!(s.cant_block(lions));
}

#[test]
fn goblin_kaboomist_makes_a_land_mine_then_flips() {
    let (mut won, mut lost) = (0, 0);
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[GOBLIN_KABOOMIST])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
        let s = resolve_top(&s);
        let mines = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Land Mine")
            .count();
        assert_eq!(mines, 1);
        match s.find_on_battlefield(P0, &GOBLIN_KABOOMIST) {
            Some(_) => won += 1,
            None => {
                assert!(in_graveyard(&s, P0, &GOBLIN_KABOOMIST));
                lost += 1;
            }
        }
    }
    assert!(won > 0 && lost > 0, "won {won}, lost {lost}");
}

#[test]
fn goblin_recruiter_stacks_goblins_on_top() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_RECRUITER])
        .library(P0, &[FOREST, GOBLIN_HERO, ISLAND, GOBLIN_PIKER, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .seed(3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_RECRUITER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let hero = find_in_library(&s, P0, &GOBLIN_HERO).unwrap();
    let piker = find_in_library(&s, P0, &GOBLIN_PIKER).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "Goblin cards only"
    );
    let s = choose(&s, P0, vec![hero, piker]);
    let s = choose(&s, P0, vec![piker, hero]);
    let top: Vec<String> = s.player(P0).library[..2]
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(top, vec!["Goblin Piker", "Goblin Hero"]);
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn goblin_rock_sled_attacks_only_into_a_mountain_and_stays_tapped() {
    // No Mountain: it can't attack.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_ROCK_SLED])
        .build();
    let sled = bf(&s, P0, &GOBLIN_ROCK_SLED);
    assert!(s.has_keyword(sled, Keyword::Trample));
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: sled,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_ROCK_SLED])
        .battlefield(P1, &[MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let sled = bf(&s, P0, &GOBLIN_ROCK_SLED);
    let s = attack(&s, P0, &[sled], P1);
    assert_eq!(s.player(P1).life, 20);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(
        s.object(sled).unwrap().tapped,
        "it attacked during P0's last turn"
    );
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    assert!(
        !s.object(sled).unwrap().tapped,
        "it didn't attack in turn 3"
    );
}

fn sacrificing_with(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    }
}

#[test]
fn goblin_trashmaster_pumps_your_goblins_and_eats_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_TRASHMASTER, GOBLIN_HERO, BEAR_CUB])
        .battlefield(P1, &[GOBLIN_PIKER, WALL_OF_JUNK])
        .build();
    let master = bf(&s, P0, &GOBLIN_TRASHMASTER);
    let hero = bf(&s, P0, &GOBLIN_HERO);
    let bear = bf(&s, P0, &BEAR_CUB);
    let piker = bf(&s, P1, &GOBLIN_PIKER);
    let junk = bf(&s, P1, &WALL_OF_JUNK);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(3)));
    assert_eq!(s.power(master), Some(3), "other Goblins");
    assert_eq!(s.power(piker), Some(2), "Goblins you control");
    assert_eq!(s.power(bear), Some(2));
    let i = ability_index(&s, master, "Destroy target artifact");
    assert!(
        activate(
            &s,
            P0,
            master,
            i,
            vec![Target::Object(junk)],
            sacrificing_with(&[bear])
        )
        .is_err(),
        "a Goblin only"
    );
    let s = activate(
        &s,
        P0,
        master,
        i,
        vec![Target::Object(junk)],
        sacrificing_with(&[hero]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &GOBLIN_HERO));
    assert!(in_graveyard(&s, P1, &WALL_OF_JUNK));
}

#[test]
fn goblin_tunneler_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_TUNNELER, BEAR_CUB, HILL_GIANT])
        .build();
    let tunneler = bf(&s, P0, &GOBLIN_TUNNELER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, tunneler, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            tunneler,
            i,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err(),
        "power 3 is too much"
    );
    let s = activate(
        &s,
        P0,
        tunneler,
        i,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.cant_be_blocked(bear));
    assert!(!s.cant_be_blocked(giant));
}

#[test]
fn goblin_war_drums_gives_your_creatures_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_WAR_DRUMS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(s.has_keyword(bear, Keyword::Menace));
    assert!(!s.has_keyword(lions, Keyword::Menace));
}

#[test]
fn goblin_war_paint_gives_plus_two_and_haste() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, GOBLIN_WAR_PAINT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_WAR_PAINT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    assert!(s.object(bear).unwrap().attacking.is_some());
}

#[test]
fn goblin_warrens_turns_two_goblins_into_three() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_WARRENS, GOBLIN_HERO, GOBLIN_PIKER, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let warrens = bf(&s, P0, &GOBLIN_WARRENS);
    let hero = bf(&s, P0, &GOBLIN_HERO);
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, warrens, "Sacrifice two Goblins");
    assert!(
        activate(&s, P0, warrens, i, vec![], sacrificing_with(&[hero, bear])).is_err(),
        "two Goblins"
    );
    let s = activate(&s, P0, warrens, i, vec![], sacrificing_with(&[hero, piker])).unwrap();
    assert!(in_graveyard(&s, P0, &GOBLIN_HERO));
    assert!(in_graveyard(&s, P0, &GOBLIN_PIKER));
    let s = resolve_top(&s);
    assert_eq!(goblin_tokens(&s, P0).len(), 3);
}

#[test]
fn goblin_wizardry_makes_two_prowess_wizards() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_WIZARDRY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_WIZARDRY,
        vec![],
        Payment::from_pool(),
    ));
    let wizards: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Goblin Wizard Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(wizards.len(), 2);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Both prowess triggers, then the Bolt.
    let s = resolve_top(&resolve_top(&s));
    for w in wizards {
        assert_eq!((s.power(w), s.toughness(w)), (Some(2), Some(2)));
    }
}

#[test]
fn granite_gargoyle_and_hellkite_punisher_pump_themselves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRANITE_GARGOYLE, HELLKITE_PUNISHER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let gargoyle = bf(&s, P0, &GRANITE_GARGOYLE);
    let hellkite = bf(&s, P0, &HELLKITE_PUNISHER);
    assert!(s.has_keyword(gargoyle, Keyword::Flying));
    assert!(s.has_keyword(hellkite, Keyword::Flying));
    let i = ability_index(&s, gargoyle, "+0/+1");
    let s = resolve_top(&activate(&s, P0, gargoyle, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(gargoyle), s.toughness(gargoyle)),
        (Some(2), Some(3))
    );
    let i = ability_index(&s, hellkite, "+1/+0");
    let s = resolve_top(&activate(&s, P0, hellkite, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(hellkite), s.toughness(hellkite)),
        (Some(7), Some(6))
    );
}

#[test]
fn granite_grip_counts_your_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[GRANITE_GRIP])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRANITE_GRIP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
}

#[test]
fn gray_ogre_hill_giant_and_hurloon_minotaur_are_vanilla() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAY_OGRE, HILL_GIANT, HURLOON_MINOTAUR])
        .build();
    for (card, pt) in [
        (GRAY_OGRE, (2, 2)),
        (HILL_GIANT, (3, 3)),
        (HURLOON_MINOTAUR, (2, 3)),
    ] {
        let id = bf(&s, P0, &card);
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
}

#[test]
fn hamletback_goliath_may_grow_by_an_entering_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMLETBACK_GOLIATH])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let goliath = bf(&s, P0, &HAMLETBACK_GOLIATH);
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert_eq!(
        yes.object(goliath)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(yes.power(goliath), Some(9));
    let no = option(&s, P0, 0);
    assert_eq!(no.power(goliath), Some(6));
}

#[test]
fn hamletback_goliath_sees_an_opponents_creature_enter() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HAMLETBACK_GOLIATH])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let goliath = bf(&s, P0, &HAMLETBACK_GOLIATH);
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "another creature, whoever controls it");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.power(goliath), Some(8));
}

#[test]
fn hammer_of_bogardan_burns_and_returns_in_your_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[HAMMER_OF_BOGARDAN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAMMER_OF_BOGARDAN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let hammer = s.find_in_graveyard(P0, &HAMMER_OF_BOGARDAN).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Red, 5).add_to(&s);
    let i = ability_index(&s, hammer, "Return this card");
    assert!(
        activate(&s, P0, hammer, i, vec![], Payment::from_pool()).is_err(),
        "only during your upkeep"
    );
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[HAMMER_OF_BOGARDAN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let hammer = s.find_in_graveyard(P0, &HAMMER_OF_BOGARDAN).unwrap();
    let s = resolve_top(&activate(&s, P0, hammer, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &HAMMER_OF_BOGARDAN).is_some());
    // Not in an opponent's upkeep.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::Upkeep)
        .graveyard(P0, &[HAMMER_OF_BOGARDAN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let hammer = s.find_in_graveyard(P0, &HAMMER_OF_BOGARDAN).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, hammer, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn hammerhand_hastes_and_stops_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[HAMMERHAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAMMERHAND,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = trigger_targets(&s, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.cant_block(lions));
}

#[test]
fn havoc_devils_hostile_minotaur_and_hulking_cyclops() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVOC_DEVILS, HOSTILE_MINOTAUR, HULKING_CYCLOPS])
        .build();
    let devils = bf(&s, P0, &HAVOC_DEVILS);
    let minotaur = bf(&s, P0, &HOSTILE_MINOTAUR);
    let cyclops = bf(&s, P0, &HULKING_CYCLOPS);
    assert!(s.has_keyword(devils, Keyword::Trample));
    assert!(s.has_keyword(minotaur, Keyword::Haste));
    assert!(s.cant_block(cyclops));
    assert!(!s.cant_block(devils));
    assert_eq!(s.power(cyclops), Some(5));
}

#[test]
fn havoc_jester_pings_when_you_sacrifice_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVOC_JESTER, HOBBLEFIEND, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let fiend = bf(&s, P0, &HOBBLEFIEND);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, fiend, "Sacrifice another creature");
    let s = activate(&s, P0, fiend, i, vec![], sacrificing_with(&[bear])).unwrap();
    let s = trigger_targets(&s, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2, "the Jester's trigger over the ability");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn heat_ray_deals_x_to_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HEAT_RAY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &HEAT_RAY,
        vec![Target::Object(giant)],
        3,
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &HILL_GIANT));
}

#[test]
fn hobblefiend_sacrifices_another_creature_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[HOBBLEFIEND, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let fiend = bf(&s, P0, &HOBBLEFIEND);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(fiend, Keyword::Trample));
    let i = ability_index(&s, fiend, "Sacrifice another creature");
    assert!(
        activate(&s, P0, fiend, i, vec![], sacrificing_with(&[fiend])).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, fiend, i, vec![], sacrificing_with(&[bear])).unwrap());
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!((s.power(fiend), s.toughness(fiend)), (Some(3), Some(2)));
}

#[test]
fn hurr_jackal_stops_regeneration() {
    let run = |jackal_first: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[HURR_JACKAL, DRUDGE_SKELETONS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let jackal = bf(&s, P0, &HURR_JACKAL);
        let skeletons = bf(&s, P0, &DRUDGE_SKELETONS);
        let regen = ability_index(&s, skeletons, "Regenerate");
        let s =
            resolve_top(&activate(&s, P0, skeletons, regen, vec![], Payment::from_pool()).unwrap());
        let s = if jackal_first {
            let i = ability_index(&s, jackal, "can't be regenerated");
            resolve_top(
                &activate(
                    &s,
                    P0,
                    jackal,
                    i,
                    vec![Target::Object(skeletons)],
                    Payment::default(),
                )
                .unwrap(),
            )
        } else {
            s
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(skeletons)],
            Payment::from_pool(),
        ));
        in_graveyard(&s, P0, &DRUDGE_SKELETONS)
    };
    assert!(!run(false), "regenerated");
    assert!(run(true), "can't be regenerated");
}

#[test]
fn igneous_cur_pumps_two_power() {
    let s = Scenario::new()
        .battlefield(P0, &[IGNEOUS_CUR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cur = bf(&s, P0, &IGNEOUS_CUR);
    let i = ability_index(&s, cur, "+2/+0");
    let s = resolve_top(&activate(&s, P0, cur, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(cur), s.toughness(cur)), (Some(3), Some(2)));
}

// ----- Ignite Disorder – Kird Ape -----

#[test]
fn ignite_disorder_divides_three_damage_among_white_and_blue_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, WALL_OF_FROST, BEAR_CUB])
        .hand(P0, &[IGNITE_DISORDER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let wall = bf(&s, P1, &WALL_OF_FROST);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &IGNITE_DISORDER,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a green creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &IGNITE_DISORDER,
        vec![
            Target::Object(lions),
            Target::Object(wall),
            Target::Object(wall),
        ],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.object(wall).unwrap().damage, 2);
}

#[test]
fn immolation_gives_plus_2_minus_2() {
    let s = Scenario::new()
        .battlefield(P0, &[CANYON_MINOTAUR])
        .attached(P0, &IMMOLATION, P0, &CANYON_MINOTAUR)
        .build();
    let minotaur = bf(&s, P0, &CANYON_MINOTAUR);
    assert_eq!(s.power(minotaur), Some(5));
    assert_eq!(s.toughness(minotaur), Some(1));
}

#[test]
fn immortal_phoenix_returns_to_hand_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTAL_PHOENIX])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let phoenix = bf(&s, P0, &IMMORTAL_PHOENIX);
    assert!(s.has_keyword(phoenix, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(phoenix)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &IMMORTAL_PHOENIX).is_some());
}

#[test]
fn impatience_burns_a_player_who_cast_no_spell_this_turn() {
    let s = Scenario::new().battlefield(P0, &[IMPATIENCE]).build();
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 20);
    // On the opponent's turn it burns them.
    let s = Scenario::new()
        .battlefield(P0, &[IMPATIENCE])
        .active_player(P1)
        .build();
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn impatience_spares_a_player_who_cast_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPATIENCE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn imposing_visage_grants_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &IMPOSING_VISAGE, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Menace));
}

#[test]
fn incinerate_stops_the_creature_regenerating() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUDGE_SKELETONS])
        .hand(P0, &[INCINERATE, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let skeletons = bf(&s, P0, &DRUDGE_SKELETONS);
    let i = ability_index(&s, skeletons, "Regenerate");
    let shielded =
        resolve_top(&activate(&s, P0, skeletons, i, vec![], Payment::from_pool()).unwrap());
    // Shock: the shield saves it.
    let shocked = resolve_top(&cast(
        &shielded,
        P0,
        &SHOCK,
        vec![Target::Object(skeletons)],
        Payment::from_pool(),
    ));
    assert!(shocked.object(skeletons).is_some());
    // Incinerate: it can't be regenerated.
    let s = resolve_top(&cast(
        &shielded,
        P0,
        &INCINERATE,
        vec![Target::Object(skeletons)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P0, &DRUDGE_SKELETONS));
    // Any target: a player.
    let s = Scenario::new()
        .hand(P0, &[INCINERATE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INCINERATE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn incite_makes_a_creature_red_and_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[INCITE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INCITE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Red]);
    let s = to_attackers(&s);
    assert!(declare_attack(&s, &[]).is_err(), "it attacks if able");
    assert!(declare_attack(&s, &[bear]).is_ok());
}

#[test]
fn infectious_bloodlust_pumps_hastes_and_fetches_another_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &INFECTIOUS_BLOODLUST, P0, &BEAR_CUB)
        .library(P0, &[FOREST, INFECTIOUS_BLOODLUST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Haste));
    let attacking = to_attackers(&s);
    assert!(
        declare_attack(&attacking, &[]).is_err(),
        "it attacks each combat"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &INFECTIOUS_BLOODLUST).is_none());
    let s = option(&s, P0, 1);
    let copy = find_in_library(&s, P0, &INFECTIOUS_BLOODLUST).unwrap();
    let s = choose(&s, P0, vec![copy]);
    assert!(s.find_in_hand(P0, &INFECTIOUS_BLOODLUST).is_some());
}

#[test]
fn inferno_burns_every_creature_and_player_for_six() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[WALL_OF_FROST])
        .hand(P0, &[INFERNO])
        .mana(P0, ManaType::Red, 7)
        .build();
    let wall = bf(&s, P1, &WALL_OF_FROST);
    let s = resolve_top(&cast(&s, P0, &INFERNO, vec![], Payment::from_pool()));
    assert!(in_graveyard(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.object(wall).unwrap().damage, 6);
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn inferno_elemental_burns_its_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INFERNO_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let elemental = bf(&s, P0, &INFERNO_ELEMENTAL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_blockers(&attack(&s, P0, &[elemental], P1));
    let s = blocks(&s, &[(bear, elemental)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn inferno_elemental_burns_the_creature_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INFERNO_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let elemental = bf(&s, P0, &INFERNO_ELEMENTAL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, elemental, bear);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn inferno_fist_pumps_and_sacrifices_for_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &INFERNO_FIST, P0, &BEAR_CUB)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let fist = bf(&s, P0, &INFERNO_FIST);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
    let i = ability_index(&s, fist, "Sacrifice this Aura");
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
    assert_eq!(s.player(P1).life, 18);
    assert!(in_graveyard(&s, P0, &INFERNO_FIST));
    assert_eq!(s.power(bear), Some(2));
}

#[test]
fn inferno_hellion_shuffles_away_after_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INFERNO_HELLION])
        .build();
    let hellion = bf(&s, P0, &INFERNO_HELLION);
    assert!(s.has_keyword(hellion, Keyword::Trample));
    let s = attack(&s, P0, &[hellion], P1);
    let s = to_trigger_in(&s, Step::End);
    assert_eq!(s.player(P1).life, 13);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &INFERNO_HELLION).is_none());
    assert!(find_in_library(&s, P0, &INFERNO_HELLION).is_some());
}

#[test]
fn inferno_hellion_shuffles_away_after_blocking_but_not_when_idle() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INFERNO_HELLION])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let hellion = bf(&s, P0, &INFERNO_HELLION);
    let bear = bf(&s, P1, &BEAR_CUB);
    let attacked = attack(&s, P1, &[bear], P0);
    let attacked = advance_until(&attacked, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = block(&attacked, P0, hellion, bear);
    let blocked = to_trigger_in(&blocked, Step::End);
    let blocked = resolve_top(&blocked);
    assert!(find_in_library(&blocked, P0, &INFERNO_HELLION).is_some());
    // No block: it stays.
    let idle = advance_until(&attacked, |s| s.turn.step == Step::End);
    assert!(idle.stack.is_empty());
    assert!(idle.find_on_battlefield(P0, &INFERNO_HELLION).is_some());
}

#[test]
fn inferno_titan_divides_three_damage_on_entering_and_breathes_fire() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[INFERNO_TITAN])
        .mana(P0, ManaType::Red, 7)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &INFERNO_TITAN, vec![], Payment::from_pool()));
    let s = trigger_targets(
        &s,
        vec![
            Target::Object(bear),
            Target::Object(bear),
            Target::Player(P1),
        ],
    );
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P1).life, 19);
    let titan = bf(&s, P0, &INFERNO_TITAN);
    let i = ability_index(&s, titan, "+1/+0");
    let s = resolve_top(&activate(&s, P0, titan, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(titan), Some(7));
}

#[test]
fn inferno_titan_triggers_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INFERNO_TITAN])
        .build();
    let titan = bf(&s, P0, &INFERNO_TITAN);
    let s = attack(&s, P0, &[titan], P1);
    let s = trigger_targets(
        &s,
        vec![Target::Player(P1), Target::Player(P1), Target::Player(P1)],
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn infuriate_gives_plus_3_plus_2() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[INFURIATE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFURIATE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(4));
}

#[test]
fn ironclaw_curse_stops_blocking_creatures_as_strong_as_its_toughness() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CANYON_MINOTAUR, GIGANTOSAURUS])
        .battlefield(P1, &[WALL_OF_FROST])
        .attached(P0, &IRONCLAW_CURSE, P1, &WALL_OF_FROST)
        .build();
    let minotaur = bf(&s, P0, &CANYON_MINOTAUR);
    let giant = bf(&s, P0, &GIGANTOSAURUS);
    let wall = bf(&s, P1, &WALL_OF_FROST);
    assert_eq!(s.toughness(wall), Some(6));
    let s = to_blockers(&attack(&s, P0, &[minotaur, giant], P1));
    assert!(try_blocks(&s, &[(wall, giant)]).is_err(), "power 10 ≥ 6");
    assert!(try_blocks(&s, &[(wall, minotaur)]).is_ok(), "power 3 < 6");
}

#[test]
fn ironclaw_orcs_cant_block_power_two_or_more() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[IRONCLAW_ORCS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let orcs = bf(&s, P1, &IRONCLAW_ORCS);
    let s = to_blockers(&attack(&s, P0, &[bear, elves], P1));
    assert!(try_blocks(&s, &[(orcs, bear)]).is_err());
    assert!(try_blocks(&s, &[(orcs, elves)]).is_ok());
}

#[test]
fn jokulhaups_destroys_artifacts_creatures_and_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, CLOCK_OF_OMENS, IMPATIENCE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[JOKULHAUPS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &JOKULHAUPS, vec![], Payment::from_pool()));
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
    assert!(in_graveyard(&s, P0, &CLOCK_OF_OMENS));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.find_on_battlefield(P0, &IMPATIENCE).is_some());
}

#[test]
fn kamahl_pit_fighter_has_haste_and_deals_three() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMAHL_PIT_FIGHTER])
        .build();
    let kamahl = bf(&s, P0, &KAMAHL_PIT_FIGHTER);
    assert!(s.has_keyword(kamahl, Keyword::Haste));
    let i = ability_index(&s, kamahl, "3 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kamahl,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn karplusan_yeti_and_its_target_deal_damage_to_each_other() {
    let s = Scenario::new()
        .battlefield(P0, &[KARPLUSAN_YETI])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let yeti = bf(&s, P0, &KARPLUSAN_YETI);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, yeti, "damage equal to its power");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            yeti,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.object(yeti).unwrap().damage, 2);
}

#[test]
fn keldon_raider_may_rummage_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[KELDON_RAIDER, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &KELDON_RAIDER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&s, P0, vec![forest]);
    assert!(in_graveyard(&yes, P0, &FOREST));
    assert!(yes.find_in_hand(P0, &ISLAND).is_some());
    let no = choose(&s, P0, vec![]);
    assert!(no.find_in_hand(P0, &FOREST).is_some());
    assert!(no.find_in_hand(P0, &ISLAND).is_none());
}

#[test]
fn keldon_warlord_counts_non_wall_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[KELDON_WARLORD, BEAR_CUB, WALL_OF_FROST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let warlord = bf(&s, P0, &KELDON_WARLORD);
    assert_eq!(s.power(warlord), Some(2));
    assert_eq!(s.toughness(warlord), Some(2));
}

#[test]
fn keral_keep_disciples_ping_when_you_activate_a_chandra_loyalty_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[KERAL_KEEP_DISCIPLES, CHANDRA_NOVICE_PYROMANCER])
        .build();
    let s = activate_loyalty(&s, &CHANDRA_NOVICE_PYROMANCER, "+1", vec![]);
    assert_eq!(s.stack.len(), 2, "the trigger above the loyalty ability");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn kinetic_augur_counts_spells_and_rummages_up_to_two() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT, SHOCK, FOREST])
        .hand(P0, &[KINETIC_AUGUR, FOREST, ISLAND])
        .library(P0, &[MOUNTAIN, PLAINS, SWAMP])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &KINETIC_AUGUR, vec![], Payment::from_pool()));
    let augur = bf(&s, P0, &KINETIC_AUGUR);
    assert_eq!(s.power(augur), Some(2));
    assert_eq!(s.toughness(augur), Some(4));
    assert!(s.has_keyword(augur, Keyword::Trample));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest, island]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_none());
}

#[test]
fn kird_ape_grows_with_a_forest() {
    let s = Scenario::new().battlefield(P0, &[KIRD_APE]).build();
    let ape = bf(&s, P0, &KIRD_APE);
    assert_eq!(s.power(ape), Some(1));
    assert_eq!(s.toughness(ape), Some(1));
    let s = Scenario::new().battlefield(P0, &[KIRD_APE, FOREST]).build();
    let ape = bf(&s, P0, &KIRD_APE);
    assert_eq!(s.power(ape), Some(2));
    assert_eq!(s.toughness(ape), Some(3));
}

// ----- Kird Chieftain – Manabarbs -----

#[test]
fn kird_chieftain_grows_with_a_forest_and_pumps_with_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[KIRD_CHIEFTAIN, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let chieftain = bf(&s, P0, &KIRD_CHIEFTAIN);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(chieftain), Some(3));
    let i = ability_index(&s, chieftain, "+2/+2");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            chieftain,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[KIRD_CHIEFTAIN, FOREST])
        .build();
    let chieftain = bf(&s, P0, &KIRD_CHIEFTAIN);
    assert_eq!(s.power(chieftain), Some(4));
    assert_eq!(s.toughness(chieftain), Some(4));
}

#[test]
fn krenkos_command_makes_two_goblins() {
    let s = Scenario::new()
        .hand(P0, &[KRENKOS_COMMAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KRENKOS_COMMAND,
        vec![],
        Payment::from_pool(),
    ));
    let goblins: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(goblins.len(), 2);
    for g in &goblins {
        assert!(s.characteristics(*g).unwrap().has_subtype("Goblin"));
        assert_eq!(s.power(*g), Some(1));
    }
}

#[test]
fn krenkos_enforcer_has_intimidate() {
    let s = Scenario::new().battlefield(P0, &[KRENKOS_ENFORCER]).build();
    let enforcer = bf(&s, P0, &KRENKOS_ENFORCER);
    assert!(s.has_keyword(enforcer, Keyword::Intimidate));
}

#[test]
fn lava_axe_hits_a_player_or_planeswalker_for_five() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LAVA_AXE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &LAVA_AXE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAVA_AXE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn lava_hounds_hastes_in_and_burns_you() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_HOUNDS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &LAVA_HOUNDS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 16);
    let hounds = bf(&s, P0, &LAVA_HOUNDS);
    assert!(s.has_keyword(hounds, Keyword::Haste));
}

#[test]
fn lavaborn_muse_burns_an_opponent_with_two_or_fewer_cards() {
    let muse = |cards: usize| {
        Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[LAVABORN_MUSE])
            .unknown_hand(P1, cards)
            .unknown_library(P1, 2)
            .build()
    };
    let s = advance_until(&muse(2), |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    let s = advance_until(&muse(3), |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep
    });
    assert!(s.stack.is_empty());
}

#[test]
fn lavakin_brawler_gets_plus_1_0_per_elemental_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LAVAKIN_BRAWLER, COBBLEBRUTE, BEAR_CUB])
        .build();
    let brawler = bf(&s, P0, &LAVAKIN_BRAWLER);
    let s = resolve_top(&attack(&s, P0, &[brawler], P1));
    assert_eq!(s.power(brawler), Some(4));
    assert_eq!(s.toughness(brawler), Some(4));
}

#[test]
fn lesser_gargadon_sacrifices_a_land_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LESSER_GARGADON, MOUNTAIN])
        .build();
    let gargadon = bf(&s, P0, &LESSER_GARGADON);
    let s = resolve_top(&attack(&s, P0, &[gargadon], P1));
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
}

#[test]
fn lesser_gargadon_sacrifices_a_land_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LESSER_GARGADON, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let gargadon = bf(&s, P0, &LESSER_GARGADON);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = resolve_top(&block(&s, P0, gargadon, bear));
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
}

/// "Whenever you and/or at least one permanent you control becomes the
/// target of a spell or ability an opponent controls, this enchantment
/// deals 2 damage to that player." Once for a spell targeting both.
#[test]
fn leyline_of_combustion_burns_an_opponent_once_per_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LEYLINE_OF_COMBUSTION, BEAR_CUB])
        .hand(P1, &[FLAMES_OF_THE_FIREBRAND])
        .mana(P1, ManaType::Red, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &FLAMES_OF_THE_FIREBRAND,
        vec![Target::Player(P0), Target::Object(cub), Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "one trigger above the spell");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// A spell of your own targeting you doesn't trigger it.
#[test]
fn leyline_of_combustion_ignores_your_own_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_COMBUSTION])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn leyline_of_punishment_stops_life_gain_and_prevention() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_PUNISHMENT, BEAR_CUB])
        .hand(P0, &[ANGELS_MERCY, FOG])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    // Fog's prevention prevents none of the combat damage.
    let s = resolve_top(&cast(&s, P0, &FOG, vec![], Payment::from_pool()));
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn lightning_blast_deals_four() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BLAST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BLAST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn lightning_elemental_has_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_ELEMENTAL])
        .build();
    let elemental = bf(&s, P0, &LIGHTNING_ELEMENTAL);
    assert!(s.has_keyword(elemental, Keyword::Haste));
}

#[test]
fn lightning_javelin_deals_three_then_scries() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_JAVELIN])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_JAVELIN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).library.last(), Some(&forest));
}

#[test]
fn lightning_mare_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_MARE])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &LIGHTNING_MARE, vec![], Payment::from_pool());
    let mare = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(mare)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &LIGHTNING_MARE).is_some());
}

#[test]
fn lightning_mare_evades_blue_blockers_and_pumps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LIGHTNING_MARE])
        .battlefield(P1, &[WALL_OF_FROST, BEAR_CUB])
        .build();
    let mare = bf(&s, P0, &LIGHTNING_MARE);
    let wall = bf(&s, P1, &WALL_OF_FROST);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = to_blockers(&attack(&s, P0, &[mare], P1));
    assert!(try_blocks(&s, &[(wall, mare)]).is_err());
    assert!(try_blocks(&s, &[(bear, mare)]).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_MARE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mare = bf(&s, P0, &LIGHTNING_MARE);
    let i = ability_index(&s, mare, "+1/+0");
    let s = resolve_top(&activate(&s, P0, mare, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(mare), Some(4));
}

#[test]
fn lightning_talons_gives_plus_3_0_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &LIGHTNING_TALONS, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(2));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn mage_ring_bully_attacks_each_combat_and_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGE_RING_BULLY])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bully = bf(&s, P0, &MAGE_RING_BULLY);
    let attacking = to_attackers(&s);
    assert!(declare_attack(&attacking, &[]).is_err());
    assert!(declare_attack(&attacking, &[bully]).is_ok());
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(bully), Some(3));
}

#[test]
fn magma_phoenix_burns_everything_when_it_dies_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGMA_PHOENIX])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let phoenix = bf(&s, P0, &MAGMA_PHOENIX);
    assert!(s.has_keyword(phoenix, Keyword::Flying));
    let minotaur = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(phoenix)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(minotaur).is_none(), "3 damage to a 3/3");
    assert!(in_graveyard(&s, P1, &CANYON_MINOTAUR));
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P1).life, 17);
    let card = s.find_in_graveyard(P0, &MAGMA_PHOENIX).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &MAGMA_PHOENIX).is_some());
}

#[test]
fn magmaquake_hits_ground_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_NOVICE_PYROMANCER])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[MAGMAQUAKE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let walker = bf(&s, P0, &CHANDRA_NOVICE_PYROMANCER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MAGMAQUAKE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.object(angel).unwrap().damage, 0);
    assert_eq!(loyalty_of(&s, walker), 3);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn magmatic_insight_discards_a_land_to_draw_two() {
    let s = Scenario::new()
        .hand(P0, &[MAGMATIC_INSIGHT, FOREST, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let discarding = |id| Payment {
        additional: vec![AdditionalCost::Discard(id)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &MAGMATIC_INSIGHT, vec![], discarding(bolt)).is_err());
    let s = resolve_top(&cast(&s, P0, &MAGMATIC_INSIGHT, vec![], discarding(forest)));
    assert!(in_graveyard(&s, P0, &FOREST));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

#[test]
fn magnivore_counts_sorceries_in_all_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGNIVORE])
        .graveyard(P0, &[KRENKOS_COMMAND, LIGHTNING_BOLT])
        .graveyard(P1, &[LAVA_AXE])
        .build();
    let magnivore = bf(&s, P0, &MAGNIVORE);
    assert_eq!(s.power(magnivore), Some(2));
    assert_eq!(s.toughness(magnivore), Some(2));
    assert!(s.has_keyword(magnivore, Keyword::Haste));
}

#[test]
fn mana_flare_doubles_a_land_tapped_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MANA_FLARE, MOUNTAIN])
        .build();
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

#[test]
fn magnetic_mountain_keeps_blue_creatures_tapped_unless_paid_for() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(
            P0,
            &[MAGNETIC_MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield_tapped(P0, &[WALL_OF_FROST, BEAR_CUB])
        .unknown_library(P0, 2)
        .build();
    let wall = bf(&s, P0, &WALL_OF_FROST);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    assert!(s.object(wall).unwrap().tapped, "it didn't untap");
    assert!(!s.object(bear).unwrap().tapped);
    let s = resolve_top(&s);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.object(wall).unwrap().tapped);
    let s = choose(&s, P0, vec![wall]);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    assert!(!s.object(wall).unwrap().tapped);
}

#[test]
fn maniacal_rage_pumps_and_stops_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MANIACAL_RAGE, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.cant_block(bear));
}

#[test]
fn manic_vandal_destroys_an_artifact_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[MANIC_VANDAL])
        .battlefield(P1, &[CLOCK_OF_OMENS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let clock = bf(&s, P1, &CLOCK_OF_OMENS);
    let s = resolve_top(&cast(&s, P0, &MANIC_VANDAL, vec![], Payment::from_pool()));
    let s = trigger_targets(&s, vec![Target::Object(clock)]);
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &CLOCK_OF_OMENS));
}

#[test]
fn marauding_maulhorn_attacks_unless_you_control_the_advocate() {
    for (advocate, must_attack) in [(false, true), (true, false)] {
        let mut sc = Scenario::new().battlefield(P0, &[MARAUDING_MAULHORN]);
        if advocate {
            sc = sc.battlefield(P0, &[ADVOCATE_OF_THE_BEAST]);
        }
        let s = to_attackers(&sc.build());
        let none = apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(none.is_err(), must_attack, "advocate: {advocate}");
    }
}

fn test_dinosaur() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-dinosaur"),
        "Test Dinosaur",
        "{1}{G}",
        &["Dinosaur"],
        3,
        3,
    )
}

#[test]
fn marauding_raptor_discounts_creatures_and_burns_them_as_they_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[MARAUDING_RAPTOR])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let raptor = bf(&s, P0, &MARAUDING_RAPTOR);
    // Bear Cub costs {1}{G}: one green is enough.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(s.power(raptor), Some(2), "not a Dinosaur");
}

#[test]
fn marauding_raptor_grows_when_it_burns_a_dinosaur() {
    let s = Scenario::new()
        .battlefield(P0, &[MARAUDING_RAPTOR])
        .card_in_hand(P0, test_dinosaur())
        .mana(P0, ManaType::Green, 1)
        .build();
    let raptor = bf(&s, P0, &MARAUDING_RAPTOR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-dinosaur"),
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let dino = bf(&s, P0, &OracleId::new("test-dinosaur"));
    assert_eq!(s.object(dino).unwrap().damage, 2);
    assert_eq!(s.power(raptor), Some(4));
}

#[test]
fn mark_of_mutiny_steals_with_a_counter() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[MARK_OF_MUTINY])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARK_OF_MUTINY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let o = s.object(bear).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert_eq!(o.counter(&CounterKind::PlusOnePlusOne), 1);
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn mask_of_immolation_makes_an_elemental_that_can_sacrifice_itself() {
    let s = Scenario::new()
        .hand(P0, &[MASK_OF_IMMOLATION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASK_OF_IMMOLATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mask = bf(&s, P0, &MASK_OF_IMMOLATION);
    let elemental = s
        .permanents()
        .find(|o| o.card.name == "Elemental Token")
        .map(|o| o.id)
        .expect("an Elemental token");
    assert_eq!(s.object(mask).unwrap().attached_to, Some(elemental));
    let i = ability_index(&s, elemental, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            elemental,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(elemental).is_none());
}

#[test]
fn might_makes_right_steals_when_you_have_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[MIGHT_MAKES_RIGHT, HILL_GIANT])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && (s.pending.is_some() || !s.stack.is_empty())
    });
    let s = trigger_targets(&s, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let o = s.object(bear).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn might_makes_right_does_nothing_when_an_opponent_ties_for_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[MIGHT_MAKES_RIGHT, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .build();
    let s = to_attackers(&s);
    assert!(s.stack.is_empty());
    assert!(s.permanents_controlled_by(P1).len() == 2, "nothing stolen");
}

#[test]
fn mindclaw_shaman_casts_an_instant_from_the_opponents_hand() {
    let s = Scenario::new()
        .hand(P0, &[MINDCLAW_SHAMAN])
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MINDCLAW_SHAMAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = trigger_targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf {
                cards, free: true, ..
            },
            ..
        }) => cards.clone(),
        other => panic!("expected CastAnyOf, got {other:?}"),
    };
    assert_eq!(cards.len(), 1, "only the instant");
    let s = cast_from(&s, P0, cards[0], vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(
        in_graveyard(&s, P1, &LIGHTNING_BOLT),
        "its owner's graveyard"
    );
}

#[test]
fn miners_bane_pumps_and_gains_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[MINERS_BANE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bane = bf(&s, P0, &MINERS_BANE);
    let i = ability_index(&s, bane, "trample");
    let s = resolve_top(&activate(&s, P0, bane, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bane), s.toughness(bane)), (Some(7), Some(3)));
    assert!(s.has_keyword(bane, Keyword::Trample));
}

#[test]
fn mogg_fanatic_sacrifices_to_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[MOGG_FANATIC])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let fanatic = bf(&s, P0, &MOGG_FANATIC);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let i = ability_index(&s, fanatic, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            fanatic,
            i,
            vec![Target::Object(elves)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &MOGG_FANATIC));
    assert!(in_graveyard(&s, P1, &LLANOWAR_ELVES));
}

#[test]
fn mogg_sentry_grows_when_an_opponent_casts_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOGG_SENTRY])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let sentry = bf(&s, P0, &MOGG_SENTRY);
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger above the spell");
    let s = resolve_top(&s);
    assert_eq!((s.power(sentry), s.toughness(sentry)), (Some(3), Some(3)));
}

#[test]
fn mogg_sentry_ignores_your_own_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MOGG_SENTRY])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn molten_vortex_discards_a_land_for_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLTEN_VORTEX])
        .hand(P0, &[MOUNTAIN, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let vortex = bf(&s, P0, &MOLTEN_VORTEX);
    let i = ability_index(&s, vortex, "2 damage");
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let with = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, vortex, i, vec![Target::Player(P1)], with(bolt)).is_err());
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &activate(&s, P0, vortex, i, vec![Target::Player(P1)], with(mountain)).unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(in_graveyard(&s, P0, &MOUNTAIN));
}

#[test]
fn mons_raiders_onakke_ogre_goat_and_birdsticker() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MONSS_GOBLIN_RAIDERS,
                ONAKKE_OGRE,
                MOUNTAIN_GOAT,
                NIMBLE_BIRDSTICKER,
            ],
        )
        .build();
    for (card, pt) in [
        (MONSS_GOBLIN_RAIDERS, (1, 1)),
        (ONAKKE_OGRE, (4, 2)),
        (MOUNTAIN_GOAT, (1, 1)),
        (NIMBLE_BIRDSTICKER, (2, 3)),
    ] {
        let id = bf(&s, P0, &card);
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
    assert!(s.has_keyword(bf(&s, P0, &MOUNTAIN_GOAT), Keyword::Mountainwalk));
    assert!(s.has_keyword(bf(&s, P0, &NIMBLE_BIRDSTICKER), Keyword::Reach));
}

#[test]
fn obliterate_destroys_artifacts_creatures_and_lands() {
    let s = Scenario::new()
        .hand(P0, &[OBLITERATE])
        .battlefield(P1, &[CLOCK_OF_OMENS, BEAR_CUB, FOREST, MOLTEN_VORTEX])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = resolve_top(&cast(&s, P0, &OBLITERATE, vec![], Payment::from_pool()));
    assert!(in_graveyard(&s, P1, &CLOCK_OF_OMENS));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &FOREST));
    assert!(s.find_on_battlefield(P1, &MOLTEN_VORTEX).is_some());
    let card = mtg_engine::cards::card(&OBLITERATE).unwrap();
    assert!(card.abilities.iter().any(|a| *a
        == Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this()
        ))));
}

#[test]
fn ogre_battledriver_hastes_and_pumps_entering_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRE_BATTLEDRIVER])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Haste));
    let driver = bf(&s, P0, &OGRE_BATTLEDRIVER);
    assert_eq!(s.power(driver), Some(3), "only another creature");
}

#[test]
fn ogre_taskmaster_cant_block() {
    let s = Scenario::new().battlefield(P0, &[OGRE_TASKMASTER]).build();
    assert!(s.cant_block(bf(&s, P0, &OGRE_TASKMASTER)));
}

#[test]
fn orcish_artillery_hits_a_target_and_you() {
    let s = Scenario::new().battlefield(P0, &[ORCISH_ARTILLERY]).build();
    let artillery = bf(&s, P0, &ORCISH_ARTILLERY);
    let i = ability_index(&s, artillery, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            artillery,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn mijae_djinn_leaves_combat_when_it_loses_the_flip() {
    let (mut won, mut lost) = (0, 0);
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MIJAE_DJINN])
            .build();
        let djinn = bf(&s, P0, &MIJAE_DJINN);
        let s = attack(&s, P0, &[djinn], P1);
        assert_eq!(s.stack.len(), 1, "the attack trigger");
        let s = resolve_top(&s);
        let o = s.object(djinn).unwrap();
        assert!(o.tapped);
        if o.is_attacking() {
            won += 1;
        } else {
            lost += 1;
        }
    }
    assert!(won > 0 && lost > 0, "won {won}, lost {lost}");
}

#[test]
fn molten_birth_makes_two_elementals_and_may_return() {
    let (mut won, mut lost) = (0, 0);
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[MOLTEN_BIRTH])
            .mana(P0, ManaType::Red, 3)
            .build();
        let s = resolve_top(&cast(&s, P0, &MOLTEN_BIRTH, vec![], Payment::from_pool()));
        let elementals = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Elemental Token")
            .count();
        assert_eq!(elementals, 2);
        if s.find_in_hand(P0, &MOLTEN_BIRTH).is_some() {
            assert!(!in_graveyard(&s, P0, &MOLTEN_BIRTH));
            won += 1;
        } else {
            assert!(in_graveyard(&s, P0, &MOLTEN_BIRTH));
            lost += 1;
        }
    }
    assert!(won > 0 && lost > 0, "won {won}, lost {lost}");
}

#[test]
fn orcish_oriflamme_pumps_your_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORCISH_ORIFLAMME, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(s.power(bear), Some(2));
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(s.power(lions), Some(2), "not attacking");
}

#[test]
fn orcish_spy_looks_at_the_top_three() {
    let s = Scenario::new()
        .battlefield(P0, &[ORCISH_SPY])
        .library(P1, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
        .build();
    let spy = bf(&s, P0, &ORCISH_SPY);
    let i = ability_index(&s, spy, "top three");
    let s = resolve_top(
        &activate(&s, P0, spy, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("looks at 3 cards"))
    );
    assert_eq!(s.player(P1).library.len(), 4, "they stay");
}

#[test]
fn orgg_cant_attack_into_an_untapped_power_three_creature() {
    for (tapped, can_attack) in [(false, false), (true, true)] {
        let mut sc = Scenario::new().battlefield(P0, &[ORGG]);
        sc = if tapped {
            sc.battlefield_tapped(P1, &[HILL_GIANT])
        } else {
            sc.battlefield(P1, &[HILL_GIANT])
        };
        let s = to_attackers(&sc.battlefield(P1, &[BEAR_CUB]).build());
        let orgg = bf(&s, P0, &ORGG);
        let declared = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: orgg,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(declared.is_ok(), can_attack, "giant tapped: {tapped}");
    }
}

#[test]
fn orgg_cant_block_power_three_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORGG])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .build();
    let orgg = bf(&s, P0, &ORGG);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[giant, bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let onto_giant = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: orgg,
                attacker: giant,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(onto_giant.is_err());
    let s = block(&s, P0, orgg, bear);
    assert!(s.object(orgg).unwrap().is_blocking());
}

#[test]
fn pack_mastiff_pumps_every_pack_mastiff_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[PACK_MASTIFF, PACK_MASTIFF])
        .battlefield(P1, &[PACK_MASTIFF])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_all_on_battlefield(P0, &PACK_MASTIFF);
    let theirs = bf(&s, P1, &PACK_MASTIFF);
    let i = ability_index(&s, mine[0], "named Pack Mastiff");
    let s = resolve_top(&activate(&s, P0, mine[0], i, vec![], Payment::from_pool()).unwrap());
    for m in mine {
        assert_eq!((s.power(m), s.toughness(m)), (Some(3), Some(2)));
    }
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn panic_attack_stops_up_to_three_blockers() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, HILL_GIANT, LLANOWAR_ELVES])
        .hand(P0, &[PANIC_ATTACK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PANIC_ATTACK,
        vec![
            Target::Object(bear),
            Target::Object(lions),
            Target::Object(giant),
        ],
        Payment::from_pool(),
    ));
    assert!(s.cant_block(bear) && s.cant_block(lions) && s.cant_block(giant));
    assert!(!s.cant_block(elves));
}

#[test]
fn paragon_of_fierce_defiance_pumps_other_red_creatures_and_grants_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[PARAGON_OF_FIERCE_DEFIANCE, MOGG_FANATIC, BEAR_CUB])
        .battlefield(P1, &[RAGING_GOBLIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let paragon = bf(&s, P0, &PARAGON_OF_FIERCE_DEFIANCE);
    let fanatic = bf(&s, P0, &MOGG_FANATIC);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &RAGING_GOBLIN);
    assert_eq!((s.power(fanatic), s.toughness(fanatic)), (Some(2), Some(2)));
    assert_eq!(s.power(paragon), Some(2), "other red creatures");
    assert_eq!(s.power(bear), Some(2), "red creatures only");
    assert_eq!(s.power(theirs), Some(1), "you control");
    let i = ability_index(&s, paragon, "gains haste");
    assert!(
        activate(
            &s,
            P0,
            paragon,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            paragon,
            i,
            vec![Target::Object(fanatic)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(fanatic, Keyword::Haste));
}

#[test]
fn pia_and_kiran_nalaar_makes_thopters_and_flings_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[PIA_AND_KIRAN_NALAAR])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PIA_AND_KIRAN_NALAAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let thopters: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Thopter Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(thopters.len(), 2);
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
    let pia = bf(&s, P0, &PIA_AND_KIRAN_NALAAR);
    let i = ability_index(&s, pia, "Sacrifice an artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pia,
            i,
            vec![Target::Player(P1)],
            sacrificing(thopters[0]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(thopters[0]).is_none());
}

#[test]
fn pillage_destroys_an_artifact_or_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .hand(P0, &[PILLAGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &PILLAGE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILLAGE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &FOREST));
}

#[test]
fn pitchburn_devils_burns_as_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PITCHBURN_DEVILS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let devils = bf(&s, P0, &PITCHBURN_DEVILS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(devils)],
        Payment::from_pool(),
    ));
    let s = trigger_targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn power_surge_counts_lands_untapped_as_the_turn_began() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[POWER_SURGE])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .battlefield_tapped(P1, &[MOUNTAIN])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "the tapped Mountain doesn't count");
    assert_eq!(s.player(P0).life, 20);
}

/// Ruling: Power Surge knows how many lands were untapped as the turn
/// began; one destroyed in response still counts.
#[test]
fn power_surge_counts_a_land_destroyed_since_the_turn_began() {
    let breaker = CardDefinition::instant(OracleId::new("test-breaker"), "Breaker", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[POWER_SURGE])
        .battlefield(P1, &[FOREST, FOREST])
        .card_in_hand(P1, breaker)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let card = s.find_in_hand_named(P1, "Breaker").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn prickleboar_is_bigger_with_first_strike_on_your_turn() {
    let s = Scenario::new().battlefield(P0, &[PRICKLEBOAR]).build();
    let boar = bf(&s, P0, &PRICKLEBOAR);
    assert_eq!((s.power(boar), s.toughness(boar)), (Some(5), Some(3)));
    assert!(s.has_keyword(boar, Keyword::FirstStrike));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PRICKLEBOAR])
        .build();
    let boar = bf(&s, P0, &PRICKLEBOAR);
    assert_eq!((s.power(boar), s.toughness(boar)), (Some(3), Some(3)));
    assert!(!s.has_keyword(boar, Keyword::FirstStrike));
}

#[test]
fn prodigal_pyromancer_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_PYROMANCER])
        .build();
    let pyro = bf(&s, P0, &PRODIGAL_PYROMANCER);
    let i = ability_index(&s, pyro, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pyro,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn pygmy_pyrosaur_cant_block_and_firebreathes() {
    let s = Scenario::new()
        .battlefield(P0, &[PYGMY_PYROSAUR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let pyrosaur = bf(&s, P0, &PYGMY_PYROSAUR);
    assert!(s.cant_block(pyrosaur));
    let i = ability_index(&s, pyrosaur, "+1/+0");
    let s = resolve_top(&activate(&s, P0, pyrosaur, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, pyrosaur, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(pyrosaur), s.toughness(pyrosaur)),
        (Some(3), Some(1))
    );
}

#[test]
fn pyretic_ritual_adds_three_red() {
    let s = Scenario::new()
        .hand(P0, &[PYRETIC_RITUAL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &PYRETIC_RITUAL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
}

#[test]
fn pyroblast_counters_or_destroys_only_blue() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[PYROBLAST, PYROBLAST])
        .hand(P1, &[OPT, LIGHTNING_BOLT])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &PYROBLAST,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.stack.len(), 2, "the Bolt isn't blue");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &PYROBLAST,
        vec![Target::Object(opt)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.stack.is_empty());
    assert!(in_graveyard(&s, P1, &OPT));
    assert_eq!(s.player(P1).hand.len(), 0, "Opt didn't resolve");

    let s = Scenario::new()
        .hand(P0, &[PYROBLAST])
        .battlefield(P1, &[AUGURY_OWL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let owl = bf(&s, P1, &AUGURY_OWL);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &PYROBLAST,
        vec![Target::Object(owl)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(in_graveyard(&s, P1, &AUGURY_OWL));
}

#[test]
fn pyroclasm_deals_two_to_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn pyroclastic_elemental_pings_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROCLASTIC_ELEMENTAL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let elemental = bf(&s, P0, &PYROCLASTIC_ELEMENTAL);
    let i = ability_index(&s, elemental, "target player");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            elemental,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn pyrotechnics_divides_four_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[PYROTECHNICS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PYROTECHNICS,
        vec![
            Target::Object(bear),
            Target::Object(bear),
            Target::Object(lions),
            Target::Player(P1),
        ],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn radiating_lightning_hits_a_player_and_their_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES, HILL_GIANT])
        .hand(P0, &[RADIATING_LIGHTNING])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RADIATING_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(in_graveyard(&s, P1, &LLANOWAR_ELVES));
    assert_eq!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().damage, 1);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

#[test]
fn rage_weaver_hastes_a_black_or_green_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGE_WEAVER, BEAR_CUB, MOGG_FANATIC])
        .mana(P0, ManaType::Red, 2)
        .build();
    let weaver = bf(&s, P0, &RAGE_WEAVER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let fanatic = bf(&s, P0, &MOGG_FANATIC);
    let i = ability_index(&s, weaver, "gains haste");
    assert!(
        activate(
            &s,
            P0,
            weaver,
            i,
            vec![Target::Object(fanatic)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weaver,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn raging_goblin_has_haste() {
    let s = Scenario::new().battlefield(P0, &[RAGING_GOBLIN]).build();
    let goblin = bf(&s, P0, &RAGING_GOBLIN);
    assert!(s.has_keyword(goblin, Keyword::Haste));
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(1), Some(1)));
}

#[test]
fn orcish_squatters_may_take_a_land_instead_of_dealing_damage() {
    for take in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ORCISH_SQUATTERS])
            .battlefield(P1, &[FOREST])
            .build();
        let squatters = bf(&s, P0, &ORCISH_SQUATTERS);
        let forest = bf(&s, P1, &FOREST);
        let s = attack(&s, P0, &[squatters], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
        });
        let s = trigger_targets(&s, vec![Target::Object(forest)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, if take { 1 } else { 0 });
        assert_eq!(s.object(forest).unwrap().controller == P0, take);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P1).life, if take { 20 } else { 18 });
    }
}

#[test]
fn primordial_ooze_grows_and_taxes_each_upkeep() {
    for paid in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[PRIMORDIAL_OOZE, MOUNTAIN, MOUNTAIN])
            .counters(P0, &PRIMORDIAL_OOZE, CounterKind::PlusOnePlusOne, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let ooze = bf(&s, P0, &PRIMORDIAL_OOZE);
        let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        assert_eq!(
            s.object(ooze)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            2
        );
        let s = pay(
            &s,
            P0,
            if paid {
                Some(Payment::tap(&mountains))
            } else {
                None
            },
        );
        let o = s.object(ooze).unwrap();
        assert_eq!(o.tapped, !paid);
        assert_eq!(s.player(P0).life, if paid { 20 } else { 18 });
    }
}

#[test]
fn primordial_ooze_attacks_each_combat() {
    let s = Scenario::new().battlefield(P0, &[PRIMORDIAL_OOZE]).build();
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Raging River – Sandstone Warrior -----

#[test]
fn rathi_dragon_stays_only_if_two_mountains_are_sacrificed() {
    let start = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RATHI_DRAGON])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &start,
        P0,
        &RATHI_DRAGON,
        vec![],
        Payment::from_pool(),
    ));
    let dragon = bf(&s, P0, &RATHI_DRAGON);
    assert!(s.has_keyword(dragon, Keyword::Flying));
    let s = resolve_top(&s);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let paid = choose(&s, P0, mountains);
    assert!(paid.find_on_battlefield(P0, &RATHI_DRAGON).is_some());
    assert!(paid.find_on_battlefield(P0, &MOUNTAIN).is_none());
    let declined = choose(&s, P0, vec![]);
    assert!(in_graveyard(&declined, P0, &RATHI_DRAGON));
    assert_eq!(declined.find_all_on_battlefield(P0, &MOUNTAIN).len(), 2);
    // One Mountain can't pay.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[RATHI_DRAGON])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RATHI_DRAGON,
        vec![],
        Payment::from_pool(),
    )));
    assert!(in_graveyard(&s, P0, &RATHI_DRAGON));
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn ravaging_blaze_also_hits_the_controller_with_spell_mastery() {
    for (graveyard, life) in [
        (vec![LIGHTNING_BOLT], 20),
        (vec![LIGHTNING_BOLT, SHOCK], 17),
    ] {
        let s = Scenario::new()
            .battlefield(P1, &[GIGANTOSAURUS])
            .graveyard(P0, &graveyard)
            .hand(P0, &[RAVAGING_BLAZE])
            .mana(P0, ManaType::Red, 5)
            .build();
        let wurm = bf(&s, P1, &GIGANTOSAURUS);
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &RAVAGING_BLAZE,
            vec![Target::Object(wurm)],
            3,
            Payment::from_pool(),
        ));
        assert_eq!(s.object(wurm).unwrap().damage, 3);
        assert_eq!(s.player(P1).life, life);
    }
}

#[test]
fn reckless_air_strike_hits_a_flier_or_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, WALL_OF_JUNK])
        .hand(P0, &[RECKLESS_AIR_STRIKE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let wall = bf(&s, P1, &WALL_OF_JUNK);
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &RECKLESS_AIR_STRIKE).unwrap())
                .targets(vec![Target::Object(bear)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let hit = resolve_top(&cast_mode(
        &s,
        P0,
        &RECKLESS_AIR_STRIKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(hit.object(angel).unwrap().damage, 3);
    let destroyed = resolve_top(&cast_mode(
        &s,
        P0,
        &RECKLESS_AIR_STRIKE,
        vec![Target::Object(wall)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(in_graveyard(&destroyed, P1, &WALL_OF_JUNK));
}

#[test]
fn reckless_brute_has_haste_and_attacks_each_combat() {
    let s = Scenario::new().battlefield(P0, &[RECKLESS_BRUTE]).build();
    let brute = bf(&s, P0, &RECKLESS_BRUTE);
    assert!(s.has_keyword(brute, Keyword::Haste));
    let attacking = to_attackers(&s);
    assert!(declare_attack(&attacking, &[]).is_err());
    assert!(declare_attack(&attacking, &[brute]).is_ok());
}

#[test]
fn reckless_embermage_pings_a_target_and_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[RECKLESS_EMBERMAGE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mage = bf(&s, P0, &RECKLESS_EMBERMAGE);
    let i = ability_index(&s, mage, "1 damage to itself");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.object(mage).unwrap().damage, 1);
}

#[test]
fn red_elemental_blast_counters_or_destroys_only_blue() {
    let s = Scenario::new()
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .hand(P0, &[RED_ELEMENTAL_BLAST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let elemental = bf(&s, P1, &AIR_ELEMENTAL);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &RED_ELEMENTAL_BLAST).unwrap())
                .targets(vec![Target::Object(bear)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s2 = resolve_top(&cast_mode(
        &s,
        P0,
        &RED_ELEMENTAL_BLAST,
        vec![Target::Object(elemental)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(in_graveyard(&s2, P1, &AIR_ELEMENTAL));
    // Counter a blue spell cast by the opponent on their turn.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[OPT])
        .hand(P0, &[RED_ELEMENTAL_BLAST])
        .mana(P1, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 2)
        .build();
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_mode(
        &s,
        P0,
        &RED_ELEMENTAL_BLAST,
        vec![Target::Object(opt)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(in_graveyard(&s, P1, &OPT));
    assert_eq!(s.player(P1).hand.len(), 0);
}

#[test]
fn reduce_to_ashes_exiles_the_creature_it_kills() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[REDUCE_TO_ASHES])
        .mana(P0, ManaType::Red, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDUCE_TO_ASHES,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(!in_graveyard(&s, P1, &SERRA_ANGEL));
    exiled(&s, &SERRA_ANGEL);
}

#[test]
fn reflexes_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[REFLEXES])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(bear, Keyword::FirstStrike));
    let s = resolve_top(&cast(
        &s,
        P0,
        &REFLEXES,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn regathan_firecat_is_a_four_one() {
    let s = Scenario::new().battlefield(P0, &[REGATHAN_FIRECAT]).build();
    let cat = bf(&s, P0, &REGATHAN_FIRECAT);
    assert_eq!(s.power(cat), Some(4));
    assert_eq!(s.toughness(cat), Some(1));
}

#[test]
fn reverberate_copies_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, REVERBERATE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &REVERBERATE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s, Target::Player(P1));
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn ridgeline_rager_and_sandstone_warrior_firebreathe() {
    for (card, power) in [(RIDGELINE_RAGER, 1), (SANDSTONE_WARRIOR, 1)] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Red, 1)
            .build();
        let id = bf(&s, P0, &card);
        assert_eq!(s.power(id), Some(power));
        let i = ability_index(&s, id, "+1/+0");
        let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.power(id), Some(power + 1));
    }
    let s = Scenario::new()
        .battlefield(P0, &[SANDSTONE_WARRIOR])
        .build();
    let warrior = bf(&s, P0, &SANDSTONE_WARRIOR);
    assert!(s.has_keyword(warrior, Keyword::FirstStrike));
}

#[test]
fn ripscale_roc_badger_and_sabretooth_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RIPSCALE_PREDATOR,
                ROC_OF_KHER_RIDGES,
                ROCK_BADGER,
                SABRETOOTH_TIGER,
            ],
        )
        .build();
    assert!(s.has_keyword(bf(&s, P0, &RIPSCALE_PREDATOR), Keyword::Menace));
    assert!(s.has_keyword(bf(&s, P0, &ROC_OF_KHER_RIDGES), Keyword::Flying));
    assert!(s.has_keyword(bf(&s, P0, &ROCK_BADGER), Keyword::Mountainwalk));
    assert!(s.has_keyword(bf(&s, P0, &SABRETOOTH_TIGER), Keyword::FirstStrike));
}

#[test]
fn rogue_kavu_gets_plus_2_0_only_attacking_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ROGUE_KAVU, BEAR_CUB])
        .build();
    let kavu = bf(&s, P0, &ROGUE_KAVU);
    let bear = bf(&s, P0, &BEAR_CUB);
    let alone = resolve_top(&attack(&s, P0, &[kavu], P1));
    assert_eq!(alone.power(kavu), Some(3));
    let together = attack(&s, P0, &[kavu, bear], P1);
    assert!(together.stack.is_empty());
    assert_eq!(together.power(kavu), Some(1));
}

#[test]
fn rubblebelt_recluse_attacks_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[RUBBLEBELT_RECLUSE])
        .build();
    let recluse = bf(&s, P0, &RUBBLEBELT_RECLUSE);
    let attacking = to_attackers(&s);
    assert!(declare_attack(&attacking, &[]).is_err());
    assert!(declare_attack(&attacking, &[recluse]).is_ok());
}

#[test]
fn rukh_egg_hatches_a_bird_at_the_next_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[RUKH_EGG])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let egg = bf(&s, P0, &RUKH_EGG);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(egg)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P0, &RUKH_EGG));
    let s = resolve_top(&s);
    assert!(
        !s.permanents().any(|o| o.card.is_token),
        "not before the end step"
    );
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    let bird = s
        .permanents()
        .find(|o| o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(bird), Some(4));
    assert_eq!(s.toughness(bird), Some(4));
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert!(s.characteristics(bird).unwrap().has_subtype("Bird"));
}

#[test]
fn rummaging_goblin_discards_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[RUMMAGING_GOBLIN])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let goblin = bf(&s, P0, &RUMMAGING_GOBLIN);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, goblin, "Draw a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            goblin,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &FOREST));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.object(goblin).unwrap().tapped);
}

#[test]
fn sanctum_of_shattered_heights_discards_a_land_for_damage_per_shrine() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUM_OF_SHATTERED_HEIGHTS, SANCTUM_OF_ALL])
        .battlefield(P1, &[GIGANTOSAURUS])
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sanctum = bf(&s, P0, &SANCTUM_OF_SHATTERED_HEIGHTS);
    let wurm = bf(&s, P1, &GIGANTOSAURUS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, sanctum, "Discard a land card");
    let pay_with = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            sanctum,
            i,
            vec![Target::Object(wurm)],
            pay_with(bolt)
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sanctum,
            i,
            vec![Target::Object(wurm)],
            pay_with(forest),
        )
        .unwrap(),
    );
    assert_eq!(s.object(wurm).unwrap().damage, 2);
}

// ----- Sarkhan's Dragonfire – Shivan Hellkite -----

#[test]
fn sarkhans_dragonfire_burns_and_finds_a_red_card() {
    let s = Scenario::new()
        .hand(P0, &[SARKHANS_DRAGONFIRE])
        .library(
            P0,
            &[MOUNTAIN, LIGHTNING_BOLT, FOREST, ISLAND, SWAMP, PLAINS],
        )
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SARKHANS_DRAGONFIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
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
        "a red card only"
    );
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn sarkhans_unsealing_burns_for_big_creature_spells() {
    // Power 4 to 6: 4 damage to any target.
    let s = Scenario::new()
        .battlefield(P0, &[SARKHANS_UNSEALING])
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(bear.stack.len(), 1, "power 2 doesn't trigger");
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    // Power 7 or greater: each opponent and their creatures and planeswalkers.
    let s = Scenario::new()
        .battlefield(P0, &[SARKHANS_UNSEALING, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, CHANDRA_NOVICE_PYROMANCER])
        .hand(P0, &[GIGANTOSAURUS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let chandra = bf(&s, P1, &CHANDRA_NOVICE_PYROMANCER);
    let loyalty = loyalty_of(&s, chandra);
    let s = cast(&s, P0, &GIGANTOSAURUS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 20);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(loyalty_of(&s, chandra), loyalty - 4);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn sarkhans_whelp_pings_when_you_activate_a_sarkhan() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHANS_WHELP, SARKHAN_FIREBLOOD])
        .build();
    let whelp = bf(&s, P0, &SARKHANS_WHELP);
    assert!(s.has_keyword(whelp, Keyword::Flying));
    let s = activate_loyalty(&s, &SARKHAN_FIREBLOOD, "You may discard", vec![]);
    let s = trigger_targets(&s, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2, "the trigger above the loyalty ability");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn sarkhan_dragonsoul_pings_opponents_and_burns() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_DRAGONSOUL, SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .build();
    let walker = bf(&s, P0, &SARKHAN_DRAGONSOUL);
    let plus = resolve_top(&activate_loyalty(&s, &SARKHAN_DRAGONSOUL, "+2", vec![]));
    assert_eq!(plus.player(P1).life, 19);
    assert_eq!(plus.player(P0).life, 20);
    assert!(in_graveyard(&plus, P1, &SAVANNAH_LIONS));
    assert!(plus.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(loyalty_of(&plus, walker), 7);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, walker, "−3");
    assert!(
        activate(
            &s,
            P0,
            walker,
            i,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err(),
        "a player or planeswalker only"
    );
}

#[test]
fn sarkhan_dragonsoul_minus_three_hits_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_DRAGONSOUL])
        .build();
    let s = resolve_top(&activate_loyalty(
        &s,
        &SARKHAN_DRAGONSOUL,
        "−3",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn sarkhan_dragonsoul_ultimate_puts_dragons_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_DRAGONSOUL])
        .counters(P0, &SARKHAN_DRAGONSOUL, CounterKind::Loyalty, 4)
        .library(P0, &[SHIVAN_DRAGON, FOREST, SARKHANS_WHELP])
        .build();
    let s = resolve_top(&activate_loyalty(&s, &SARKHAN_DRAGONSOUL, "−9", vec![]));
    let shivan = find_in_library(&s, P0, &SHIVAN_DRAGON).unwrap();
    let whelp = find_in_library(&s, P0, &SARKHANS_WHELP).unwrap();
    let s = choose(&s, P0, vec![shivan, whelp]);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    assert!(s.find_on_battlefield(P0, &SARKHANS_WHELP).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn sarkhan_fireblood_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_FIREBLOOD])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&activate_loyalty(
        &s,
        &SARKHAN_FIREBLOOD,
        "You may discard",
        vec![],
    ));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    assert!(declined.find_in_hand(P0, &ISLAND).is_none());
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]);
    assert!(in_graveyard(&s, P0, &FOREST));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn sarkhan_fireblood_mana_casts_only_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_FIREBLOOD])
        .hand(P0, &[SARKHANS_WHELP, LIGHTNING_BOLT])
        .build();
    let sarkhan = bf(&s, P0, &SARKHAN_FIREBLOOD);
    let i = ability_index(&s, sarkhan, "Add two mana");
    // Rules 605.3b / 608.2d: the loyalty ability uses the stack, so its
    // colors are chosen as it resolves, one at a time: red, then blue.
    let s = resolve_top(&activate(&s, P0, sarkhan, i, vec![], Payment::default()).unwrap());
    let s = option(&option(&s, P0, 3), P0, 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "not a Dragon spell"
    );
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = resolve_top(&cast(&s, P0, &SARKHANS_WHELP, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SARKHANS_WHELP).is_some());
}

#[test]
fn sarkhan_fireblood_ultimate_makes_four_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_FIREBLOOD])
        .counters(P0, &SARKHAN_FIREBLOOD, CounterKind::Loyalty, 4)
        .build();
    let s = resolve_top(&activate_loyalty(&s, &SARKHAN_FIREBLOOD, "−7", vec![]));
    let dragons: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(dragons.len(), 4);
    for d in dragons {
        assert_eq!(s.power(d), Some(5));
        assert!(s.has_keyword(d, Keyword::Flying));
    }
}

#[test]
fn scampering_scorcher_makes_hasty_elementals() {
    let s = Scenario::new()
        .hand(P0, &[SCAMPERING_SCORCHER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCAMPERING_SCORCHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    for t in tokens {
        assert!(s.characteristics(t).unwrap().has_subtype("Elemental"));
        assert!(s.has_keyword(t, Keyword::Haste));
    }
    assert!(s.has_keyword(bf(&s, P0, &SCAMPERING_SCORCHER), Keyword::Haste));
}

#[test]
fn scorch_spitter_burns_the_player_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SCORCH_SPITTER])
        .build();
    let spitter = bf(&s, P0, &SCORCH_SPITTER);
    let s = resolve_top(&attack(&s, P0, &[spitter], P1));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn scourge_of_valkas_burns_as_dragons_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOURGE_OF_VALKAS])
        .hand(P0, &[SARKHANS_WHELP])
        .mana(P0, ManaType::Red, 4)
        .build();
    let scourge = bf(&s, P0, &SCOURGE_OF_VALKAS);
    assert!(s.has_keyword(scourge, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &SARKHANS_WHELP, vec![], Payment::from_pool()));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18, "two Dragons");
    let i = ability_index(&s, scourge, "+1/+0");
    let s = resolve_top(&activate(&s, P0, scourge, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(scourge), Some(5));
    // Entering itself.
    let s = Scenario::new()
        .hand(P0, &[SCOURGE_OF_VALKAS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCOURGE_OF_VALKAS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn scrapyard_mongrel_grows_with_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAPYARD_MONGREL])
        .build();
    let dog = bf(&s, P0, &SCRAPYARD_MONGREL);
    assert_eq!(s.power(dog), Some(3));
    assert!(!s.has_keyword(dog, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[SCRAPYARD_MONGREL, WALL_OF_JUNK])
        .build();
    let dog = bf(&s, P0, &SCRAPYARD_MONGREL);
    assert_eq!(s.power(dog), Some(5));
    assert_eq!(s.toughness(dog), Some(3));
    assert!(s.has_keyword(dog, Keyword::Trample));
}

#[test]
fn searing_spear_and_searing_wind_burn() {
    for (card, mana, life) in [(SEARING_SPEAR, 2, 17), (SEARING_WIND, 9, 10)] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Red, mana)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &card,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P1).life, life);
    }
}

#[test]
fn sedge_troll_grows_with_a_swamp_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[SEDGE_TROLL, SWAMP])
        .build();
    let troll = bf(&s, P0, &SEDGE_TROLL);
    assert_eq!(s.power(troll), Some(3));
    assert_eq!(s.toughness(troll), Some(3));
    let s = Scenario::new()
        .battlefield(P0, &[SEDGE_TROLL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let troll = bf(&s, P0, &SEDGE_TROLL);
    assert_eq!(s.power(troll), Some(2));
    let i = ability_index(&s, troll, "Regenerate");
    let s = resolve_top(&activate(&s, P0, troll, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    ));
    assert!(s.object(troll).unwrap().tapped, "regenerated");
}

#[test]
fn seething_song_adds_five_red() {
    let s = Scenario::new()
        .hand(P0, &[SEETHING_SONG])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SEETHING_SONG, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.total(), 5);
}

#[test]
fn seismic_assault_discards_a_land_to_burn() {
    let s = Scenario::new()
        .battlefield(P0, &[SEISMIC_ASSAULT])
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .build();
    let assault = bf(&s, P0, &SEISMIC_ASSAULT);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, assault, "Discard a land card");
    let discard = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, assault, i, vec![Target::Player(P1)], discard(bolt)).is_err());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            assault,
            i,
            vec![Target::Player(P1)],
            discard(forest),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(in_graveyard(&s, P0, &FOREST));
}

#[test]
fn seismic_stomp_and_elemental_stop_ground_blockers() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS, CHANDRAS_SPITFIRE])
    };
    let stomp = base()
        .hand(P0, &[SEISMIC_STOMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let stomp = resolve_top(&cast(
        &stomp,
        P0,
        &SEISMIC_STOMP,
        vec![],
        Payment::from_pool(),
    ));
    let elemental = base()
        .hand(P0, &[SEISMIC_ELEMENTAL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let elemental = resolve_top(&resolve_top(&cast(
        &elemental,
        P0,
        &SEISMIC_ELEMENTAL,
        vec![],
        Payment::from_pool(),
    )));
    for s in [stomp, elemental] {
        let bear = bf(&s, P0, &BEAR_CUB);
        let lions = bf(&s, P1, &SAVANNAH_LIONS);
        let spitfire = bf(&s, P1, &CHANDRAS_SPITFIRE);
        let s = to_blockers(&attack(&to_attackers(&s), P0, &[bear], P1));
        assert!(try_blocks(&s, &[(lions, bear)]).is_err());
        assert!(try_blocks(&s, &[(spitfire, bear)]).is_ok());
    }
}

#[test]
fn seismic_strike_counts_your_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GIGANTOSAURUS, MOUNTAIN])
        .hand(P0, &[SEISMIC_STRIKE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let wurm = bf(&s, P1, &GIGANTOSAURUS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEISMIC_STRIKE,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(wurm).unwrap().damage, 2);
}

#[test]
fn shard_phoenix_sacrifices_to_hit_ground_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SHARD_PHOENIX])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let phoenix = bf(&s, P0, &SHARD_PHOENIX);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(s.has_keyword(phoenix, Keyword::Flying));
    let i = ability_index(&s, phoenix, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, phoenix, i, vec![], Payment::default()).unwrap());
    assert!(in_graveyard(&s, P0, &SHARD_PHOENIX));
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.object(angel).unwrap().damage, 0);
}

#[test]
fn shard_phoenix_returns_to_hand_in_your_upkeep() {
    let main = Scenario::new()
        .graveyard(P0, &[SHARD_PHOENIX])
        .mana(P0, ManaType::Red, 3)
        .build();
    let phoenix = main.find_in_graveyard(P0, &SHARD_PHOENIX).unwrap();
    let i = ability_index(&main, phoenix, "Return this card");
    assert!(activate(&main, P0, phoenix, i, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .graveyard(P0, &[SHARD_PHOENIX])
        .mana(P0, ManaType::Red, 3)
        .build();
    let phoenix = s.find_in_graveyard(P0, &SHARD_PHOENIX).unwrap();
    let s = resolve_top(&activate(&s, P0, phoenix, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &SHARD_PHOENIX).is_some());
}

#[test]
fn shatter_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[WALL_OF_JUNK, BEAR_CUB])
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let wall = bf(&s, P1, &WALL_OF_JUNK);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &SHATTER,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &WALL_OF_JUNK));
}

#[test]
fn shatterstorm_destroys_every_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_JUNK])
        .battlefield(P1, &[WALL_OF_JUNK, BEAR_CUB])
        .hand(P0, &[SHATTERSTORM])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SHATTERSTORM, vec![], Payment::from_pool()));
    assert!(in_graveyard(&s, P0, &WALL_OF_JUNK));
    assert!(in_graveyard(&s, P1, &WALL_OF_JUNK));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn shivs_embrace_gives_plus_2_2_flying_and_firebreathing() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SHIVS_EMBRACE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIVS_EMBRACE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let aura = bf(&s, P0, &SHIVS_EMBRACE);
    let i = ability_index(&s, aura, "+1/+0");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(5));
}

#[test]
fn shivan_hellkite_pings_any_target() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIVAN_HELLKITE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let hellkite = bf(&s, P0, &SHIVAN_HELLKITE);
    assert!(s.has_keyword(hellkite, Keyword::Flying));
    let i = ability_index(&s, hellkite, "1 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hellkite,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

// ----- Shock Troops – Squee, Goblin Nabob -----

/// Answers a trigger's target choice if the engine asks for one.
fn answer_trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

fn sacrificing_each(ids: &[ObjectId], payment: Payment) -> Payment {
    Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..payment
    }
}

#[test]
fn shock_troops_sacrifices_itself_for_two_damage() {
    let s = Scenario::new().battlefield(P0, &[SHOCK_TROOPS]).build();
    let troops = bf(&s, P0, &SHOCK_TROOPS);
    let i = ability_index(&s, troops, "Sacrifice this creature");
    let s = activate(
        &s,
        P0,
        troops,
        i,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &SHOCK_TROOPS));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn shrapnel_blast_sacrifices_an_artifact_for_five_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .hand(P0, &[SHRAPNEL_BLAST])
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &SHRAPNEL_BLAST,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "the artifact must be sacrificed"
    );
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHRAPNEL_BLAST,
        vec![Target::Player(P1)],
        sacrificing_each(&[thopter], Payment::from_pool()),
    ));
    assert!(in_graveyard(&s, P0, &ORNITHOPTER));
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn shunt_changes_the_target_of_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, SHUNT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHUNT,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn siege_dragon_destroys_opposing_walls_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_WALL])
        .battlefield(P1, &[ANGELIC_WALL, BEAR_CUB])
        .hand(P0, &[SIEGE_DRAGON])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &SIEGE_DRAGON, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, &ANGELIC_WALL));
    assert!(s.find_on_battlefield(P0, &ANGELIC_WALL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn siege_dragon_burns_ground_creatures_unless_defender_has_a_wall() {
    for wall in [false, true] {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SIEGE_DRAGON, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL]);
        if wall {
            sc = sc.battlefield(P1, &[WALL_OF_FROST]);
        }
        let s = sc.build();
        let dragon = bf(&s, P0, &SIEGE_DRAGON);
        let s = attack(&s, P0, &[dragon], P1);
        assert_eq!(s.stack.is_empty(), wall, "the intervening if");
        let s = if wall { s } else { resolve_top(&s) };
        let giant = bf(&s, P1, &HILL_GIANT);
        assert_eq!(s.object(giant).unwrap().damage, if wall { 0 } else { 2 });
        assert_eq!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().damage, 0);
        assert_eq!(s.object(bf(&s, P0, &BEAR_CUB)).unwrap().damage, 0);
    }
}

#[test]
fn siege_gang_commander_makes_goblins_and_flings_them() {
    let s = Scenario::new()
        .hand(P0, &[SIEGE_GANG_COMMANDER])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIEGE_GANG_COMMANDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let goblins = goblin_tokens(&s, P0);
    assert_eq!(goblins.len(), 3);
    let commander = bf(&s, P0, &SIEGE_GANG_COMMANDER);
    let i = ability_index(&s, commander, "Sacrifice a Goblin");
    let s = activate(
        &s,
        P0,
        commander,
        i,
        vec![Target::Player(P1)],
        sacrificing_each(&[goblins[0]], Payment::from_pool()),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(goblin_tokens(&s, P0).len(), 2);
}

#[test]
fn siegebreaker_giant_stops_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGEBREAKER_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = bf(&s, P0, &SIEGEBREAKER_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(giant, Keyword::Trample));
    let i = ability_index(&s, giant, "can't block");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            giant,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = attack(&to_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: giant
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn sisters_of_the_flame_taps_for_red() {
    let s = Scenario::new()
        .battlefield(P0, &[SISTERS_OF_THE_FLAME])
        .build();
    let sisters = bf(&s, P0, &SISTERS_OF_THE_FLAME);
    let s = activate(&s, P0, sisters, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

#[test]
fn sizzle_burns_each_opponent() {
    let s = Scenario::new()
        .hand(P0, &[SIZZLE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &SIZZLE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn slaughter_cry_gives_three_power_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SLAUGHTER_CRY])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLAUGHTER_CRY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn slumbering_dragon_attacks_only_with_five_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLUMBERING_DRAGON])
        .counters(P0, &SLUMBERING_DRAGON, CounterKind::PlusOnePlusOne, 4)
        .build();
    let dragon = bf(&s, P0, &SLUMBERING_DRAGON);
    let declare = |s: &GameState| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: dragon,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&s).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLUMBERING_DRAGON])
        .counters(P0, &SLUMBERING_DRAGON, CounterKind::PlusOnePlusOne, 5)
        .build();
    let dragon2 = bf(&s, P0, &SLUMBERING_DRAGON);
    assert_eq!(dragon, dragon2);
    assert!(declare(&s).is_ok());
}

#[test]
fn slumbering_dragon_grows_when_a_creature_attacks_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLUMBERING_DRAGON])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let dragon = bf(&s, P0, &SLUMBERING_DRAGON);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&attack(&s, P1, &[bear], P0));
    assert_eq!(
        s.object(dragon)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn smash_destroys_an_artifact_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SMASH])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMASH,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &ORNITHOPTER));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn smash_to_smithereens_destroys_and_burns_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SMASH_TO_SMITHEREENS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMASH_TO_SMITHEREENS,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &ORNITHOPTER));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn smelt_destroys_an_artifact_only() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER, BEAR_CUB])
        .hand(P0, &[SMELT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &SMELT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMELT,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &ORNITHOPTER));
}

#[test]
fn soul_sear_kills_an_indestructible_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[PREDATOR_OOZE])
        .hand(P0, &[SOUL_SEAR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let ooze = bf(&s, P1, &PREDATOR_OOZE);
    assert!(s.has_keyword(ooze, Keyword::Indestructible));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_SEAR,
        vec![Target::Object(ooze)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &PREDATOR_OOZE));
}

#[test]
fn soul_of_shandalar_burns_a_player_and_their_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_SHANDALAR])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let soul = bf(&s, P0, &SOUL_OF_SHANDALAR);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(soul, Keyword::FirstStrike));
    let i = ability_index(&s, soul, "{3}{R}{R}: This creature");
    // The creature must be controlled by the targeted player.
    let own = Scenario::new()
        .battlefield(P0, &[SOUL_OF_SHANDALAR, BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let own_bear = bf(&own, P0, &BEAR_CUB);
    assert!(
        activate(
            &own,
            P0,
            bf(&own, P0, &SOUL_OF_SHANDALAR),
            i,
            vec![Target::Player(P1), Target::Object(own_bear)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            soul,
            i,
            vec![Target::Player(P1), Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
}

#[test]
fn soul_of_shandalar_works_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SOUL_OF_SHANDALAR])
        .mana(P0, ManaType::Red, 5)
        .build();
    let soul = s.find_in_graveyard(P0, &SOUL_OF_SHANDALAR).unwrap();
    let i = ability_index(&s, soul, "Exile this card from your graveyard");
    let s = activate(
        &s,
        P0,
        soul,
        i,
        vec![Target::Player(P1), Target::Unchosen],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(!in_graveyard(&s, P0, &SOUL_OF_SHANDALAR));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn spark_elemental_is_sacrificed_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SPARK_ELEMENTAL])
        .unknown_library(P1, 2)
        .build();
    let elemental = bf(&s, P0, &SPARK_ELEMENTAL);
    assert!(s.has_keyword(elemental, Keyword::Trample));
    assert!(s.has_keyword(elemental, Keyword::Haste));
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    assert!(in_graveyard(&s, P0, &SPARK_ELEMENTAL));
}

#[test]
fn sparkmage_apprentice_pings_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[SPARKMAGE_APPRENTICE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPARKMAGE_APPRENTICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_trigger_targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn sparktongue_dragon_may_pay_for_three_damage() {
    for paid in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[SPARKTONGUE_DRAGON])
            .mana(P0, ManaType::Red, 8)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SPARKTONGUE_DRAGON,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if paid {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = answer_trigger_targets(&s, vec![Target::Player(P1)]);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P1).life, if paid { 17 } else { 20 });
    }
}

#[test]
fn spellgorger_weird_grows_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SPELLGORGER_WEIRD])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let weird = bf(&s, P0, &SPELLGORGER_WEIRD);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a creature spell");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.object(weird)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn spit_flame_burns_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SPIT_FLAME])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIT_FLAME,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &HILL_GIANT));
}

#[test]
fn spit_flame_returns_when_a_dragon_enters() {
    for paid in [true, false] {
        let s = Scenario::new()
            .graveyard(P0, &[SPIT_FLAME])
            .hand(P0, &[SHIVAN_DRAGON])
            .mana(P0, ManaType::Red, 7)
            .build();
        let s = resolve_top(&cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool()));
        assert_eq!(s.stack.len(), 1, "the graveyard trigger");
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if paid {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        assert_eq!(s.find_in_hand(P0, &SPIT_FLAME).is_some(), paid);
        assert_eq!(in_graveyard(&s, P0, &SPIT_FLAME), !paid);
    }
}

#[test]
fn spitting_drake_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITTING_DRAKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let drake = bf(&s, P0, &SPITTING_DRAKE);
    assert!(s.has_keyword(drake, Keyword::Flying));
    let i = ability_index(&s, drake, "+1/+0");
    let s = resolve_top(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(drake), Some(3));
    assert!(activate(&s, P0, drake, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn spitting_earth_counts_your_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[MOUNTAIN, HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[SPITTING_EARTH])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &SPITTING_EARTH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s2, P1, &HILL_GIANT));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPITTING_EARTH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

#[test]
fn squee_may_return_from_the_graveyard_each_upkeep() {
    for yes in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .graveyard(P0, &[SQUEE_GOBLIN_NABOB])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        let s = option(&s, P0, if yes { 1 } else { 0 });
        assert_eq!(s.find_in_hand(P0, &SQUEE_GOBLIN_NABOB).is_some(), yes);
        assert_eq!(in_graveyard(&s, P0, &SQUEE_GOBLIN_NABOB), !yes);
    }
}

// ----- Stoke the Flames – Thunderkin Awakener -----

#[test]
fn stoke_the_flames_is_convoked_for_four_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[STOKE_THE_FLAMES])
        .mana(P0, ManaType::Red, 2)
        .build();
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![
            bf(&s, P0, &BEAR_CUB),
            bf(&s, P0, &SAVANNAH_LIONS),
        ])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &STOKE_THE_FLAMES,
        vec![Target::Player(P1)],
        convoked,
    ));
    assert_eq!(s.player(P1).life, 16);
    assert!(s.object(bf(&s, P0, &BEAR_CUB)).unwrap().tapped);
}

#[test]
fn stone_giant_flings_a_small_creature_then_destroys_it() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_GIANT, BEAR_CUB, HILL_GIANT])
        .unknown_library(P1, 2)
        .build();
    let giant = bf(&s, P0, &STONE_GIANT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let hill = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, giant, "gains flying");
    assert!(
        activate(
            &s,
            P0,
            giant,
            i,
            vec![Target::Object(hill)],
            Payment::default()
        )
        .is_err(),
        "toughness 3 isn't less than power 3"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            giant,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
}

#[test]
fn stone_rain_destroys_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[STONE_RAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STONE_RAIN,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &FOREST));
}

#[test]
fn stone_spirit_cant_be_blocked_by_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_SPIRIT])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let spirit = bf(&s, P0, &STONE_SPIRIT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&to_attackers(&s), P0, &[spirit], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: spirit,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(angel).is_err());
    assert!(blocks(bear).is_ok());
}

#[test]
fn storm_caller_burns_each_opponent_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[STORM_CALLER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &STORM_CALLER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn storm_shaman_pumps_for_red() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_SHAMAN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let shaman = bf(&s, P0, &STORM_SHAMAN);
    let i = ability_index(&s, shaman, "+1/+0");
    let s = resolve_top(&activate(&s, P0, shaman, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, shaman, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(shaman), s.toughness(shaman)), (Some(2), Some(4)));
}

#[test]
fn striking_sliver_gives_your_slivers_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIKING_SLIVER, BLUR_SLIVER, BEAR_CUB])
        .battlefield(P1, &[BLUR_SLIVER])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &STRIKING_SLIVER), Keyword::FirstStrike));
    assert!(s.has_keyword(bf(&s, P0, &BLUR_SLIVER), Keyword::FirstStrike));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::FirstStrike));
    assert!(!s.has_keyword(bf(&s, P1, &BLUR_SLIVER), Keyword::FirstStrike));
}

#[test]
fn stun_stops_a_blocker_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[STUN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STUN,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = attack(&to_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: giant
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn subterranean_scout_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SUBTERRANEAN_SCOUT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUBTERRANEAN_SCOUT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "power 3 is too big"
    );
    let s = resolve_top(&answer_trigger_targets(&s, vec![Target::Object(bear)]));
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn sudden_impact_counts_the_target_players_hand() {
    let s = Scenario::new()
        .hand(P0, &[SUDDEN_IMPACT, FOREST])
        .hand(P1, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUDDEN_IMPACT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn subira_makes_another_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[SUBIRA_TULZIDI_CARAVANNER, BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let subira = bf(&s, P0, &SUBIRA_TULZIDI_CARAVANNER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(subira, Keyword::Haste));
    let i = ability_index(&s, subira, "Another target creature");
    for refused in [subira, giant] {
        assert!(
            activate(
                &s,
                P0,
                subira,
                i,
                vec![Target::Object(refused)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            subira,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn subira_discards_her_hand_to_draw_on_small_creatures_combat_damage() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SUBIRA_TULZIDI_CARAVANNER,
                BEAR_CUB,
                HILL_GIANT,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[FOREST, ISLAND])
        .library(P0, &[SWAMP, PLAINS, MOUNTAIN])
        .build();
    let subira = bf(&s, P0, &SUBIRA_TULZIDI_CARAVANNER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let i = ability_index(&s, subira, "Discard your hand");
    let s = resolve_top(&activate(&s, P0, subira, i, vec![], Payment::tap(&mountains)).unwrap());
    assert!(s.player(P0).hand.is_empty());
    assert!(in_graveyard(&s, P0, &FOREST));
    let s = attack(&to_attackers(&s), P0, &[bear, giant], P1);
    let s = to_trigger_in(&s, Step::CombatDamage);
    assert_eq!(s.stack.len(), 1, "only the power 2 creature draws");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn talruum_minotaur_and_thundering_giant_have_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[TALRUUM_MINOTAUR, THUNDERING_GIANT])
        .build();
    let minotaur = bf(&s, P0, &TALRUUM_MINOTAUR);
    let giant = bf(&s, P0, &THUNDERING_GIANT);
    assert!(s.has_keyword(minotaur, Keyword::Haste));
    assert!(s.has_keyword(giant, Keyword::Haste));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(3)));
}

#[test]
fn tectonic_rift_destroys_a_land_and_grounds_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[FOREST, BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[TECTONIC_RIFT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TECTONIC_RIFT,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &FOREST));
    let s = attack(&to_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: giant,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(bear).is_err());
    assert!(blocks(angel).is_ok());
}

#[test]
fn the_brute_pumps_and_regenerates_its_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &THE_BRUTE, P0, &HILL_GIANT)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let brute = bf(&s, P0, &THE_BRUTE);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(3)));
    let i = ability_index(&s, brute, "Regenerate");
    let s = resolve_top(&activate(&s, P0, brute, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let o = s.object(giant).expect("regenerated");
    assert!(o.tapped);
    assert_eq!(o.damage, 0);
}

#[test]
fn thopter_engineer_makes_a_thopter_and_hastes_artifact_creatures() {
    let s = Scenario::new()
        .hand(P0, &[THOPTER_ENGINEER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOPTER_ENGINEER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let thopter = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "Thopter Token")
        .map(|o| o.id)
        .expect("a Thopter");
    assert!(s.has_keyword(thopter, Keyword::Haste));
    assert!(s.has_keyword(thopter, Keyword::Flying));
    let engineer = bf(&s, P0, &THOPTER_ENGINEER);
    assert!(!s.has_keyword(engineer, Keyword::Haste));
}

#[test]
fn thorncaster_sliver_gives_slivers_an_attack_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNCASTER_SLIVER, BLUR_SLIVER])
        .build();
    let blur = bf(&s, P0, &BLUR_SLIVER);
    let s = attack(&to_attackers(&s), P0, &[blur], P1);
    let s = answer_trigger_targets(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn threaten_steals_untaps_and_hastes() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[THREATEN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THREATEN,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let o = s.object(bear).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn thud_deals_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[THUD])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THUD,
        vec![Target::Player(P1)],
        sacrificing_each(&[giant], Payment::from_pool()),
    ));
    assert!(in_graveyard(&s, P0, &HILL_GIANT));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn thunder_strike_gives_two_power_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[THUNDER_STRIKE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THUNDER_STRIKE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn thunderkin_awakener_returns_a_smaller_elemental_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERKIN_AWAKENER])
        .graveyard(P0, &[LIGHTNING_ELEMENTAL, STONE_SPIRIT])
        .unknown_library(P1, 2)
        .build();
    let awakener = bf(&s, P0, &THUNDERKIN_AWAKENER);
    assert!(s.has_keyword(awakener, Keyword::Haste));
    let spirit = s.find_in_graveyard(P0, &STONE_SPIRIT).unwrap();
    let elemental = s.find_in_graveyard(P0, &LIGHTNING_ELEMENTAL).unwrap();
    let s = attack(&to_attackers(&s), P0, &[awakener], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(spirit)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "toughness 3 isn't less than 2"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(elemental)]));
    let returned = bf(&s, P0, &LIGHTNING_ELEMENTAL);
    let o = s.object(returned).unwrap();
    assert!(o.tapped);
    assert!(o.is_attacking());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P0, &LIGHTNING_ELEMENTAL));
    assert!(s.find_on_battlefield(P0, &THUNDERKIN_AWAKENER).is_some());
}

#[test]
fn thundermare_taps_every_other_creature_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[THUNDERMARE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast(&s, P0, &THUNDERMARE, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let mare = bf(&s, P0, &THUNDERMARE);
    assert!(s.has_keyword(mare, Keyword::Haste));
    assert!(!s.object(mare).unwrap().tapped);
    assert!(s.object(bf(&s, P0, &BEAR_CUB)).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &SAVANNAH_LIONS)).unwrap().tapped);
}

#[test]
fn thundermaw_hellkite_pings_and_taps_opposing_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRDS_OF_PARADISE])
        .battlefield(P1, &[BIRDS_OF_PARADISE, SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[THUNDERMAW_HELLKITE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(&s, P0, &THUNDERMAW_HELLKITE, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    // The opposing Birds die; the Angel is damaged and tapped.
    assert!(in_graveyard(&s, P1, &BIRDS_OF_PARADISE));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert!(s.object(angel).unwrap().tapped);
    // Ground creatures and P0's own fliers are untouched.
    assert!(!s.object(bf(&s, P1, &BEAR_CUB)).unwrap().tapped);
    let birds = bf(&s, P0, &BIRDS_OF_PARADISE);
    assert!(!s.object(birds).unwrap().tapped);
    assert_eq!(s.object(birds).unwrap().damage, 0);
}

#[test]
fn titans_strength_pumps_three_one_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .hand(P0, &[TITANS_STRENGTH])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TITANS_STRENGTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.toughness(bear), Some(3));
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).library.last(), Some(&forest));
}

#[test]
fn torch_fiend_sacrifices_itself_to_destroy_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TORCH_FIEND])
        .battlefield(P1, &[WALL_OF_JUNK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let fiend = bf(&s, P0, &TORCH_FIEND);
    let wall = bf(&s, P1, &WALL_OF_JUNK);
    let i = ability_index(&s, fiend, "Destroy target artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            fiend,
            i,
            vec![Target::Object(wall)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(in_graveyard(&s, P0, &TORCH_FIEND));
    assert!(in_graveyard(&s, P1, &WALL_OF_JUNK));
}

#[test]
fn tormenting_voice_discards_a_card_to_draw_two() {
    let s = Scenario::new()
        .hand(P0, &[TORMENTING_VOICE, FOREST])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORMENTING_VOICE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_graveyard(&s, P0, &FOREST));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

#[test]
fn trained_orgg_is_a_vanilla_six_six() {
    let s = Scenario::new().battlefield(P0, &[TRAINED_ORGG]).build();
    let orgg = bf(&s, P0, &TRAINED_ORGG);
    assert_eq!(s.power(orgg), Some(6));
    assert_eq!(s.toughness(orgg), Some(6));
}

#[test]
fn traitorous_greed_steals_untaps_hastes_and_adds_two_mana_of_one_color() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[TRAITOROUS_GREED])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(s.object(bear).unwrap().tapped);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAITOROUS_GREED,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    // The colour is chosen as it resolves: black.
    let s = option(&s, P0, 2);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.has_keyword(bear, Keyword::Haste));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 2);
}

#[test]
fn transmogrify_replaces_a_creature_with_the_next_creature_of_its_controllers_library() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, SAVANNAH_LIONS, ISLAND])
        .hand(P0, &[TRANSMOGRIFY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRANSMOGRIFY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(
        s.exile
            .iter()
            .any(|&id| s.object(id).unwrap().card.oracle_id == Some(BEAR_CUB))
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P1).library.len(), 2);
    assert!(find_in_library(&s, P1, &FOREST).is_some());
    assert!(find_in_library(&s, P1, &ISLAND).is_some());
}

#[test]
fn tremor_hits_each_creature_without_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRDS_OF_PARADISE])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P0, &[TREMOR])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TREMOR, vec![], Payment::from_pool()));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(s.object(bf(&s, P1, &BEAR_CUB)).unwrap().damage, 1);
    assert_eq!(s.object(bf(&s, P0, &BIRDS_OF_PARADISE)).unwrap().damage, 0);
}

#[test]
fn trumpet_blast_pumps_attacking_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BEAR_CUB, SAVANNAH_LIONS, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[TRUMPET_BLAST])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(MOUNTAIN))
        .map(|o| o.id)
        .collect();
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRUMPET_BLAST,
        vec![],
        Payment::tap(&mountains),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.power(lions), Some(2));
}

#[test]
fn tunnel_destroys_only_a_wall() {
    let s = Scenario::new()
        .battlefield(P1, &[WALL_OF_JUNK, BEAR_CUB])
        .hand(P0, &[TUNNEL])
        .mana(P0, ManaType::Red, 1)
        .build();
    let wall = bf(&s, P1, &WALL_OF_JUNK);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &TUNNEL,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TUNNEL,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &WALL_OF_JUNK));
}

#[test]
fn turret_ogre_deals_two_to_each_opponent_only_with_another_big_creature() {
    let with_orgg = Scenario::new()
        .battlefield(P0, &[TRAINED_ORGG])
        .hand(P0, &[TURRET_OGRE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&with_orgg, P0, &TURRET_OGRE, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.has_keyword(bf(&s, P0, &TURRET_OGRE), Keyword::Reach));
    assert_eq!(s.player(P1).life, 18);

    let alone = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TURRET_OGRE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &alone,
        P0,
        &TURRET_OGRE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn two_headed_dragon_can_block_two_attackers() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P0, &[TWO_HEADED_DRAGON])
        .active_player(P1)
        .build();
    let dragon = bf(&s, P0, &TWO_HEADED_DRAGON);
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Menace));
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = attack(&to_attackers(&s), P1, &bears, P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![
                BlockDeclaration {
                    blocker: dragon,
                    attacker: bears[0],
                },
                BlockDeclaration {
                    blocker: dragon,
                    attacker: bears[1],
                },
            ],
        )
        .build(),
    );
    assert_eq!(s.object(dragon).unwrap().blocking.len(), 2);
}

#[test]
fn two_headed_dragon_pumps_two_for_one_red() {
    let s = Scenario::new()
        .battlefield(P0, &[TWO_HEADED_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .build();
    let dragon = bf(&s, P0, &TWO_HEADED_DRAGON);
    let i = ability_index(&s, dragon, "+2/+0");
    let s = resolve_top(&activate(&s, P0, dragon, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(dragon), Some(6));
}

#[test]
fn two_headed_giant_of_foriys_blocks_two_attackers() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P0, &[TWO_HEADED_GIANT_OF_FORIYS])
        .active_player(P1)
        .build();
    let giant = bf(&s, P0, &TWO_HEADED_GIANT_OF_FORIYS);
    assert!(s.has_keyword(giant, Keyword::Trample));
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = attack(&to_attackers(&s), P1, &bears, P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![
                BlockDeclaration {
                    blocker: giant,
                    attacker: bears[0],
                },
                BlockDeclaration {
                    blocker: giant,
                    attacker: bears[1],
                },
            ],
        )
        .build(),
    );
    assert_eq!(s.object(giant).unwrap().blocking.len(), 2);
}

#[test]
fn turn_to_slag_deals_five_and_destroys_the_creatures_equipment() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, COLOSSUS_HAMMER])
        .attached(P1, &COLOSSUS_HAMMER, P1, &BEAR_CUB)
        .hand(P0, &[TURN_TO_SLAG])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURN_TO_SLAG,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    // The Hammer's +10/+10 is gone once it's destroyed: 5 damage on a 2/2.
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(
        s.find_all_on_battlefield(P1, &COLOSSUS_HAMMER).len(),
        1,
        "the unattached Hammer stays"
    );
    assert!(in_graveyard(&s, P1, &COLOSSUS_HAMMER));
}

#[test]
fn uncaged_fury_gives_plus_one_and_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[UNCAGED_FURY])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNCAGED_FURY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn unchained_berserker_gets_plus_two_while_attacking_and_has_protection_from_white() {
    let s = Scenario::new()
        .battlefield(P0, &[UNCHAINED_BERSERKER])
        .hand(P1, &[PACIFISM])
        .mana(P1, ManaType::White, 2)
        .active_player(P1)
        .build();
    let berserker = bf(&s, P0, &UNCHAINED_BERSERKER);
    assert!(
        try_cast(
            &s,
            P1,
            &PACIFISM,
            vec![Target::Object(berserker)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = Scenario::new()
        .battlefield(P0, &[UNCHAINED_BERSERKER])
        .build();
    let berserker = bf(&s, P0, &UNCHAINED_BERSERKER);
    assert_eq!(s.power(berserker), Some(1));
    let s = attack(&to_attackers(&s), P0, &[berserker], P1);
    assert_eq!(s.power(berserker), Some(3));
    assert_eq!(s.toughness(berserker), Some(1));
}

#[test]
fn uncontrollable_anger_pumps_and_forces_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[UNCONTROLLABLE_ANGER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNCONTROLLABLE_ANGER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn uncontrollable_anger_has_flash() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNCONTROLLABLE_ANGER])
        .mana(P0, ManaType::Red, 4)
        .active_player(P1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    // P1 passes; P0 casts it at instant speed on P1's turn.
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNCONTROLLABLE_ANGER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
}

#[test]
fn uthden_troll_regenerates_for_one_red() {
    let s = Scenario::new()
        .battlefield(P0, &[UTHDEN_TROLL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let troll = bf(&s, P0, &UTHDEN_TROLL);
    let i = ability_index(&s, troll, "Regenerate");
    let s = resolve_top(&activate(&s, P0, troll, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    ));
    assert!(s.object(troll).is_some());
    assert!(s.object(troll).unwrap().tapped);
    assert_eq!(s.object(troll).unwrap().damage, 0);
}

#[test]
fn vertigo_deals_two_to_a_flier_which_loses_flying() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[VERTIGO])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &VERTIGO,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VERTIGO,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert!(!s.has_keyword(angel, Keyword::Flying));
}

#[test]
fn viashino_sandscout_returns_to_hand_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_SANDSCOUT])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &VIASHINO_SANDSCOUT), Keyword::Haste));
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    assert!(s.find_in_hand(P0, &VIASHINO_SANDSCOUT).is_some());
}

#[test]
fn viashino_sandstalker_returns_to_hand_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[VIASHINO_SANDSTALKER])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &VIASHINO_SANDSTALKER), Keyword::Haste));
    let s = resolve_top(&to_trigger_in(&s, Step::End));
    assert!(s.find_in_hand(P0, &VIASHINO_SANDSTALKER).is_some());
}

#[test]
fn viashino_vanillas_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VIASHINO_RUNNER, VIASHINO_SPEARHUNTER, VIASHINO_WARRIOR],
        )
        .build();
    assert!(s.has_keyword(bf(&s, P0, &VIASHINO_RUNNER), Keyword::Menace));
    assert!(s.has_keyword(bf(&s, P0, &VIASHINO_SPEARHUNTER), Keyword::FirstStrike));
    let warrior = bf(&s, P0, &VIASHINO_WARRIOR);
    assert_eq!((s.power(warrior), s.toughness(warrior)), (Some(4), Some(2)));
}

#[test]
fn volcanic_dragon_flies_with_haste() {
    let s = Scenario::new().battlefield(P0, &[VOLCANIC_DRAGON]).build();
    let dragon = bf(&s, P0, &VOLCANIC_DRAGON);
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Haste));
}

#[test]
fn volcanic_geyser_deals_x_damage_to_any_target() {
    let s = Scenario::new()
        .hand(P0, &[VOLCANIC_GEYSER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &VOLCANIC_GEYSER,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn volcanic_hammer_deals_three_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VOLCANIC_HAMMER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLCANIC_HAMMER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
}

#[test]
fn volcanic_rambler_pings_a_player_for_three_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLCANIC_RAMBLER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let rambler = bf(&s, P0, &VOLCANIC_RAMBLER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, rambler, "1 damage to target player");
    assert!(
        activate(
            &s,
            P0,
            rambler,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rambler,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn volcanic_salvo_costs_less_by_total_power_and_hits_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAINED_ORGG, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[VOLCANIC_SALVO])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    // {10}{R}{R} less 8 (6 + 2 power) is {2}{R}{R}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLCANIC_SALVO,
        vec![Target::Object(angel), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert!(in_graveyard(&s, P1, &SAVANNAH_LIONS));
}

#[test]
fn volcanic_salvo_costs_full_price_without_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VOLCANIC_SALVO])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &VOLCANIC_SALVO,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn volcanic_strength_gives_plus_two_and_mountainwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[VOLCANIC_STRENGTH])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLCANIC_STRENGTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Mountainwalk));
}

#[test]
fn vulshok_berserker_has_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[VULSHOK_BERSERKER])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &VULSHOK_BERSERKER), Keyword::Haste));
}

#[test]
fn wall_of_fire_pumps_for_red() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_FIRE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let wall = bf(&s, P0, &WALL_OF_FIRE);
    assert!(s.has_keyword(wall, Keyword::Defender));
    let i = ability_index(&s, wall, "+1/+0");
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(wall), Some(2));
}

#[test]
fn wall_of_stone_and_wall_of_torches_are_defenders() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_STONE, WALL_OF_TORCHES])
        .build();
    let stone = bf(&s, P0, &WALL_OF_STONE);
    let torches = bf(&s, P0, &WALL_OF_TORCHES);
    assert!(s.has_keyword(stone, Keyword::Defender));
    assert!(s.has_keyword(torches, Keyword::Defender));
    assert_eq!(s.toughness(stone), Some(8));
    assert_eq!(s.power(torches), Some(4));
}

#[test]
fn warstorm_surge_has_the_entering_creature_deal_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[WARSTORM_SURGE])
        .hand(P0, &[TRAINED_ORGG])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &TRAINED_ORGG, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn wheel_of_fortune_each_player_discards_their_hand_and_draws_seven() {
    let s = Scenario::new()
        .hand(P0, &[WHEEL_OF_FORTUNE, FOREST, ISLAND])
        .hand(P1, &[MOUNTAIN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHEEL_OF_FORTUNE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P0, &FOREST));
    assert!(in_graveyard(&s, P0, &ISLAND));
    assert!(in_graveyard(&s, P1, &MOUNTAIN));
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 7);
}

#[test]
fn whip_sergeant_gives_a_creature_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIP_SERGEANT])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = bf(&s, P0, &BEAR_CUB);
    let sergeant = bf(&s, P0, &WHIP_SERGEANT);
    let i = ability_index(&s, sergeant, "gains haste");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sergeant,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    assert!(s.object(bear).unwrap().is_attacking());
}

/// Passes from P1's end step into P0's upkeep, where Wild Evocation
/// triggers, and resolves it.
fn wild_evocation_in_upkeep(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[WILD_EVOCATION])
        .hand(P0, hand)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = to_trigger_in(&s, Step::Upkeep);
    assert_eq!(s.turn.active_player, P0);
    resolve_top(&s)
}

#[test]
fn wild_evocation_puts_a_random_land_onto_the_battlefield() {
    let s = wild_evocation_in_upkeep(&[FOREST]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn wild_evocation_casts_a_random_spell_for_free() {
    let s = wild_evocation_in_upkeep(&[BEAR_CUB]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = cast_from(
        &s,
        P0,
        bear,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn wild_guess_discards_a_card_to_draw_two() {
    let s = Scenario::new()
        .hand(P0, &[WILD_GUESS, FOREST])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILD_GUESS,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_graveyard(&s, P0, &FOREST));
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn wild_ricochet_redirects_a_spell_and_copies_it() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[WILD_RICOCHET])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILD_RICOCHET,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    // New targets for the Bolt, then for the copy.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn wildfire_each_player_sacrifices_four_lands_then_four_damage_to_each_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                TRAINED_ORGG,
            ],
        )
        .battlefield(P1, &[FOREST, FOREST, SERRA_ANGEL])
        .hand(P0, &[WILDFIRE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &WILDFIRE, vec![], Payment::from_pool()));
    // P0 chooses four of five; P1's two lands go at once.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P0, .. })
    ));
    let mountains: Vec<ObjectId> = s.find_all_on_battlefield(P0, &MOUNTAIN)[..4].to_vec();
    let s = choose(&s, P0, mountains);
    assert_eq!(s.find_all_on_battlefield(P0, &MOUNTAIN).len(), 1);
    assert!(s.find_all_on_battlefield(P1, &FOREST).is_empty());
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.object(bf(&s, P0, &TRAINED_ORGG)).unwrap().damage, 4);
}

#[test]
fn wildfire_elemental_pumps_the_team_when_an_opponent_takes_noncombat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[WILDFIRE_ELEMENTAL, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    // Damage to a creature doesn't count.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(bf(&s, P0, &WILDFIRE_ELEMENTAL)), Some(4));
}

#[test]
fn winds_of_change_each_player_shuffles_their_hand_in_and_draws_that_many() {
    let s = Scenario::new()
        .hand(P0, &[WINDS_OF_CHANGE, FOREST, ISLAND])
        .hand(P1, &[MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINDS_OF_CHANGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P1).library.len(), 5);
}

#[test]
fn word_of_blasting_destroys_a_wall_and_hits_its_controller_for_its_mana_value() {
    let s = Scenario::new()
        .battlefield(P1, &[WALL_OF_JUNK, BEAR_CUB])
        .hand(P0, &[WORD_OF_BLASTING])
        .mana(P0, ManaType::Red, 2)
        .build();
    let wall = bf(&s, P1, &WALL_OF_JUNK);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &WORD_OF_BLASTING,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WORD_OF_BLASTING,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &WALL_OF_JUNK));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn worldfire_exiles_everything_and_sets_life_to_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WORLDFIRE, FOREST])
        .hand(P1, &[ISLAND])
        .graveyard(P0, &[SWAMP])
        .graveyard(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 9)
        .build();
    let s = resolve_top(&cast(&s, P0, &WORLDFIRE, vec![], Payment::from_pool()));
    assert_eq!(s.permanents().count(), 0);
    assert!(s.player(P0).hand.is_empty());
    assert!(s.player(P1).hand.is_empty());
    // Worldfire itself goes to the graveyard after it resolves.
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(in_graveyard(&s, P0, &WORLDFIRE));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 6);
    assert_eq!(s.player(P0).life, 1);
    assert_eq!(s.player(P1).life, 1);
}

#[test]
fn yawning_fissure_makes_each_opponent_sacrifice_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[YAWNING_FISSURE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YAWNING_FISSURE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P1, &FOREST));
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn young_pyromancer_makes_an_elemental_for_each_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[YOUNG_PYROMANCER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let tokens: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Elemental Token" && o.controller == P0)
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(s.power(tokens[0].id), Some(1));
}

// ----- Rulings ----------------------------------------------------------------

/// Passes priority until the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn scoria_wurm_returns_to_hand_only_when_the_flip_is_lost() {
    let (mut stayed, mut returned) = (false, false);
    for seed in 0..16 {
        let s = Scenario::new()
            .seed(seed)
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[SCORIA_WURM])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = settle(&s);
        if s.find_on_battlefield(P0, &SCORIA_WURM).is_some() {
            stayed = true;
            assert!(s.find_in_hand(P0, &SCORIA_WURM).is_none());
        } else {
            returned = true;
            assert!(s.find_in_hand(P0, &SCORIA_WURM).is_some());
        }
    }
    assert!(stayed && returned, "both outcomes over 16 seeds");
}

#[test]
fn lavaborn_muse_checks_the_hand_again_when_the_trigger_resolves() {
    // Ruling: two cards at upkeep, three once the trigger resolves: no damage.
    let s = Scenario::new()
        .turn(2)
        .step(Step::End)
        .battlefield(P0, &[LAVABORN_MUSE])
        .battlefield(P1, &[ISLAND, ISLAND])
        .battlefield(P1, &[ALADDINS_RING, ALADDINS_RING])
        .hand(P1, &[HURKYLS_RECALL, FOREST])
        .unknown_library(P1, 2)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = cast(
        &s,
        P1,
        &HURKYLS_RECALL,
        vec![Target::Player(P1)],
        Payment::tap(&islands),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn incinerate_stops_a_later_regeneration_the_same_turn() {
    // Ruling: it can't be regenerated for any reason this turn, even when a
    // different effect later destroys it.
    let wall = CardDefinition::creature(
        OracleId::new("test-regenerating-wall"),
        "Test Regenerating Wall",
        "{0}",
        &["Wall"],
        0,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{R}").unwrap())],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{R}: Regenerate this creature."),
    );
    let s = Scenario::new()
        .permanent(P1, wall)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, SWAMP, SWAMP])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[INCINERATE, TERROR])
        .build();
    let wall = s
        .find_on_battlefield_named(P1, "Test Regenerating Wall")
        .unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let theirs = bf(&s, P1, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INCINERATE,
        vec![Target::Object(wall)],
        Payment::tap(&mountains),
    ));
    assert!(s.object(wall).is_some(), "3 damage doesn't kill a 0/4");
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&activate(&s, P1, wall, 0, vec![], Payment::tap(&[theirs])).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![Target::Object(wall)],
        Payment::tap(&swamps),
    ));
    assert!(
        s.find_on_battlefield_named(P1, "Test Regenerating Wall")
            .is_none()
    );
}

#[test]
fn firebreathing_bonus_stays_after_the_aura_leaves() {
    // Ruling: the pump affects the creature as it resolves and lasts.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FIREBREATHING, P0, &BEAR_CUB)
        .hand(P1, &[DISENCHANT])
        .active_player(P0)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let aura = bf(&s, P0, &FIREBREATHING);
    let i = ability_index(&s, aura, "+1/+0");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(3));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert!(in_graveyard(&s, P0, &FIREBREATHING));
    assert_eq!(s.power(bear), Some(3));
}

#[test]
fn furnace_of_rath_two_furnaces_quadruple_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[FURNACE_OF_RATH, FURNACE_OF_RATH])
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
    assert_eq!(s.player(P1).life, 8);
}

/// P0 attacks with a Bear Cub and Savannah Lions, P1 casts Hail of Arrows
/// with `targets` (X = their number) and passes; P0 holds Shunt.
fn shunt_against_hail(targets: Vec<usize>) -> (GameState, ObjectId, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[BEAR_CUB, SAVANNAH_LIONS, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS])
        .hand(P0, &[SHUNT])
        .hand(P1, &[HAIL_OF_ARROWS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[bear, lions], P1);
    let s = act(&s, GameAction::pass(P0));
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    let hail = s.find_in_hand(P1, &HAIL_OF_ARROWS).unwrap();
    let ids = [bear, lions];
    let s = apply(
        &s,
        GameAction::cast(P1, hail)
            .targets(targets.iter().map(|i| Target::Object(ids[*i])).collect())
            .x(targets.len() as u32)
            .payment(Payment::tap(&plains))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let hail = s.stack.last().unwrap().source_object();
    let s = act(&s, GameAction::pass(P1));
    (s, hail, bear, lions)
}

#[test]
fn shunt_cannot_target_a_spell_with_two_targets() {
    let shunt = |targets| {
        let (s, hail, _, lions) = shunt_against_hail(targets);
        let mountains = Payment::tap(&s.find_all_on_battlefield(P0, &MOUNTAIN));
        (
            try_cast(&s, P0, &SHUNT, vec![Target::Object(hail)], mountains),
            lions,
        )
    };
    assert!(shunt(vec![0, 1]).0.is_err());
    // Rule 115.9a: both damage to one creature is a single target, and all
    // of it moves to the new one.
    let (s, lions) = shunt(vec![0, 0]);
    let s = resolve_top(&s.unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions); 2]));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn shunt_redirects_a_spell_with_a_single_target() {
    let (s, hail, bear, lions) = shunt_against_hail(vec![0]);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &SHUNT,
        vec![Target::Object(hail)],
        Payment::tap(&mountains),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = settle(&s);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert!(s.object(lions).is_none() || s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

#[test]
fn shunt_leaves_the_target_when_no_other_one_is_legal() {
    // The only creature on the battlefield is the spell's only legal target.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, SHUNT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool().with_pool(vec![0]),
    );
    let growth = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &SHUNT,
        vec![Target::Object(growth)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.power(bear), Some(5));
}

fn noncombat_damage_batches(s: &GameState) -> Vec<i32> {
    s.history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::SourceDealtDamage {
                amount,
                combat: false,
                ..
            } => Some(*amount),
            _ => None,
        })
        .collect()
}

/// Disorder: the creatures and the players who control a white creature are
/// dealt damage by one instruction, all at once (rule 120.4d), whoever
/// controls the white creatures.
#[test]
fn disorder_deals_its_damage_in_one_event() {
    for (mine, theirs, p0_life, p1_life) in [
        (true, true, 18, 18),
        (true, false, 18, 20),
        (false, true, 20, 18),
    ] {
        let mut sc = Scenario::new()
            .hand(P0, &[DISORDER])
            .mana(P0, ManaType::Red, 2);
        if mine {
            sc = sc.battlefield(P0, &[SAVANNAH_LIONS]);
        }
        if theirs {
            sc = sc.battlefield(P1, &[SAVANNAH_LIONS]);
        }
        let s = resolve_top(&cast(
            &sc.build(),
            P0,
            &DISORDER,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(
            (s.player(P0).life, s.player(P1).life),
            (p0_life, p1_life),
            "{mine} {theirs}"
        );
        let n = mine as i32 + theirs as i32;
        assert_eq!(
            noncombat_damage_batches(&s),
            vec![4 * n],
            "one event: 2 to each Lions and 2 to its controller"
        );
    }
}

// ----- Etali, Primal Storm ----------------------------------------------------

/// "Whenever Etali attacks, exile the top card of each player's library,
/// then you may cast any number of spells from among those cards without
/// paying their mana costs." Ruling: the spells are cast as part of the
/// trigger's resolution, ignoring timing; cards not cast stay in exile.
#[test]
fn etali_primal_storm_casts_the_exiled_spells_while_the_trigger_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[ETALI_PRIMAL_STORM])
        .library(P0, &[BEAR_CUB, MOUNTAIN])
        .library(P1, &[MOUNTAIN, LIGHTNING_BOLT])
        .step(Step::DeclareAttackers)
        .build();
    let etali = bf(&s, P0, &ETALI_PRIMAL_STORM);
    let s = attack(&s, P0, &[etali], P1);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2, "the top card of each library");
    let bear = exiled(&s, &BEAR_CUB);
    let mountain = exiled(&s, &MOUNTAIN);
    assert!(
        cast_from(&s, P0, mountain, vec![], free()).is_err(),
        "a land isn't a spell"
    );
    // The creature card is cast now, during the declare attackers step.
    let s = cast_from(&s, P0, bear, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Not casting a card leaves it in exile for good: it can't be cast later in
/// the turn.
#[test]
fn etali_primal_storm_cant_cast_later_in_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ETALI_PRIMAL_STORM])
        .library(P0, &[BEAR_CUB])
        .library(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .step(Step::DeclareAttackers)
        .build();
    let etali = bf(&s, P0, &ETALI_PRIMAL_STORM);
    let s = attack(&s, P0, &[etali], P1);
    let s = resolve_top(&s);
    // Decline to cast it.
    let s = option(&s, P0, 0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let bear = exiled(&s, &BEAR_CUB);
    assert!(cast_from(&s, P0, bear, vec![], free()).is_err());
    assert!(cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err());
}

/// Scrambleverse: every nonland permanent goes to a player chosen at
/// random (its own controller included) and untaps; lands stay.
#[test]
fn scrambleverse_deals_out_nonland_permanents_at_random() {
    let mut moved = [false; 2];
    for seed in 0..8 {
        let s = Scenario::new()
            .seed(seed)
            .hand(P0, &[SCRAMBLEVERSE])
            .battlefield_tapped(P0, &[GRIZZLY_BEARS, FOREST])
            .battlefield_tapped(P1, &[ORNITHOPTER, MOUNTAIN]);
        let s = pool_for(s, P0, "{6}{R}{R}").build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
        let s = resolve_top(&cast(&s, P0, &SCRAMBLEVERSE, vec![], Payment::from_pool()));
        for id in [bears, thopter] {
            assert!(!s.object(id).unwrap().tapped);
        }
        moved[0] |= s.object(bears).unwrap().controller == P1;
        moved[1] |= s.object(thopter).unwrap().controller == P1;
        for (p, land) in [(P0, &FOREST), (P1, &MOUNTAIN)] {
            let land = s.find_on_battlefield(p, land).unwrap();
            assert!(s.object(land).unwrap().tapped);
        }
    }
    assert!(moved[0] && moved[1]);
}

/// Winds of Change: every player's cards are shuffled in before anyone draws
/// (rule 608.2e).
#[test]
fn winds_of_change_shuffles_both_hands_before_the_draws() {
    let s = Scenario::new()
        .hand(P0, &[WINDS_OF_CHANGE, FOREST])
        .hand(P1, &[MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[DARKBLAST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINDS_OF_CHANGE,
        vec![],
        Payment::from_pool(),
    ));
    // The first player's draw, which dredge may replace.
    assert!(s.pending.is_some());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 0));
    let s = option(&s, P0, 0);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 2));
}

/// Rules 120.3 / 614.9: a player whose damage a creature is dealt instead
/// (Pariah's Shield) gets no emblem.
#[test]
fn chandra_roaring_flame_gives_an_emblem_only_to_a_player_dealt_damage() {
    for (shielded, emblems) in [(false, 1), (true, 0)] {
        let mut s = plenty(Scenario::new(), P1)
            .battlefield_transformed(P0, &[CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME])
            .battlefield(P1, &[PARIAHS_SHIELD, HILL_GIANT])
            .build();
        let chandra = bf(&s, P0, &CHANDRA_FIRE_OF_KALADESH_CHANDRA_ROARING_FLAME);
        let (shield, giant) = (bf(&s, P1, &PARIAHS_SHIELD), bf(&s, P1, &HILL_GIANT));
        let loyalty = &mut s.object_mut(chandra).unwrap().counters;
        loyalty.insert(CounterKind::Loyalty, 7);
        s.object_mut(shield).unwrap().attached_to = shielded.then_some(giant);
        let s = activate(&s, P0, chandra, 2, vec![], Payment::default()).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.command.len(), emblems);
        assert_eq!(s.player(P1).life, if shielded { 20 } else { 14 });
    }
}

/// Alpine Moon entering after Urborg: Urborg loses the Swamp type with its
/// others (layer 4, by timestamp), but its ability has begun to apply before
/// it's lost (613.6), so the other lands are Swamps still.
#[test]
fn alpine_moon_takes_urborgs_own_swamp_type() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ALPINE_MOON])
        .battlefield(P1, &[URBORG_TOMB_OF_YAWGMOTH, ISLAND])
        .build();
    let s = name(
        &play(&s, P0, &ALPINE_MOON, vec![]),
        P0,
        "Urborg, Tomb of Yawgmoth",
    );
    let swamp = |card: &OracleId| {
        let c = s.characteristics(bf(&s, P1, card)).unwrap();
        c.has_subtype("Swamp")
    };
    assert!(!swamp(&URBORG_TOMB_OF_YAWGMOTH));
    assert!(swamp(&ISLAND));
}
