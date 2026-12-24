//! Behaviour tests for the red Doctor Who (WHO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Adds this mana to the player's pool.
fn give(s: &GameState, player: PlayerId, mana: ManaType, n: u32) -> GameState {
    Scenario::new().mana(player, mana, n).add_to(s)
}

fn time(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::time())
}

fn has_suspend(s: &GameState, id: ObjectId) -> bool {
    let suspend = |a: &Ability| matches!(a, Ability::Suspend(_));
    s.abilities_of(id).iter().any(suspend)
}

/// The permanents with this subtype.
fn of_subtype(s: &GameState, subtype: &str) -> Vec<ObjectId> {
    let has = |id: &&ObjectId| s.characteristics(**id).unwrap().has_subtype(subtype);
    s.battlefield.iter().filter(has).copied().collect()
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn life(s: &GameState) -> (i32, i32) {
    (s.player(P0).life, s.player(P1).life)
}

/// P0 casts Firebolt ("2 damage to any target", flashback {4}{R}) from their
/// graveyard at `target`: a spell cast from anywhere other than a hand.
fn flash_back_firebolt(s: &GameState, target: Target) -> GameState {
    let s = give(s, P0, ManaType::Red, 5);
    let bolt = s.find_in_graveyard(P0, &FIREBOLT).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    cast_from(&s, P0, bolt, vec![target], payment).unwrap()
}

/// Crews `vehicle` by tapping `members`, and resolves the crew ability.
fn crew(
    s: &GameState,
    vehicle: ObjectId,
    members: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, vehicle, "Crew");
    activate(s, P0, vehicle, i, vec![], tapping(members)).map(|s| resolve_top(&s))
}

/// Turn 2 with libraries, so that turns can pass.
fn long_game() -> Scenario {
    long_game_with(&[])
}

/// `long_game`, with these cards on top of P0's library.
fn long_game_with(library: &[OracleId]) -> Scenario {
    Scenario::new()
        .turn(2)
        .library(P0, library)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
}

/// The main phase of `player`'s next turn.
fn next_main(s: &GameState, player: PlayerId) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.active_player == player
            && s.turn.step == Step::PrecombatMain
            && s.priority == Some(player)
    })
}

// ----- Yasmin Khan -----------------------------------------------------------

#[test]
fn yasmin_khan_exiles_a_card_playable_until_your_next_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[YASMIN_KHAN])
        .library(P0, &[SHOCK, FOREST])
        .build();
    let yasmin = bf(&s, P0, &YASMIN_KHAN);
    let i = ability_index(&s, yasmin, "{T}: Exile");
    let s = resolve_top(&activate(&s, P0, yasmin, i, vec![], Payment::default()).unwrap());
    let shock = exiled(&s, &SHOCK);
    // It costs its mana.
    assert!(cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).is_err());
    let paid = give(&s, P0, ManaType::Red, 1);
    let bolted = cast_from(
        &paid,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(resolve_top(&bolted.unwrap()).player(P1).life, 18);
    // Not once the end step has begun.
    let late = give(
        &advance_until(&s, |s| s.turn.step == Step::End),
        P0,
        ManaType::Red,
        1,
    );
    let late = cast_from(
        &late,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(late.is_err());
}

/// Used on the opponent's turn, the card stays playable into your own.
#[test]
fn yasmin_khan_used_on_the_opponents_turn_lasts_into_yours() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[YASMIN_KHAN])
        .library(P0, &[MOUNTAIN, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let yasmin = bf(&s, P0, &YASMIN_KHAN);
    let i = ability_index(&s, yasmin, "{T}: Exile");
    let s = resolve_top(&activate(&s, P0, yasmin, i, vec![], Payment::default()).unwrap());
    let mountain = exiled(&s, &MOUNTAIN);
    let land = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, mountain).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(land(&s).is_err(), "not on the opponent's turn");
    let s = next_main(&s, P0);
    assert!(
        land(&s)
            .unwrap()
            .find_on_battlefield(P0, &MOUNTAIN)
            .is_some()
    );
}

// ----- Bill Potts ------------------------------------------------------------

fn bill_with(hand: &[OracleId], others: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[BILL_POTTS])
        .battlefield(P0, others)
        .hand(P0, hand)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bill = bf(&s, P0, &BILL_POTTS);
    (s, bill)
}

#[test]
fn bill_potts_copies_a_spell_that_targets_only_her_once_a_turn() {
    let (s, bill) = bill_with(&[GIANT_GROWTH, GIANT_GROWTH], &[GRIZZLY_BEARS]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pool = Payment::from_pool;
    let s = cast(&s, P0, &GIANT_GROWTH, vec![Target::Object(bill)], pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { copy: true, .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((pt(&s, bill), pt(&s, bears)), ((5, 7), (5, 5)));
    // Only once each turn.
    let s = cast(&s, P0, &GIANT_GROWTH, vec![Target::Object(bill)], pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn bill_potts_ignores_a_spell_that_targets_something_else_too() {
    // Another creature alone, and Bill with another.
    let (s, bill) = bill_with(&[GIANT_GROWTH, SEEDS_OF_STRENGTH], &[GRIZZLY_BEARS]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pool = Payment::from_pool;
    let other = cast(&s, P0, &GIANT_GROWTH, vec![Target::Object(bears)], pool());
    assert_eq!(other.stack.len(), 1);
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let seeds = |targets: [ObjectId; 3]| {
        let targets = targets.map(Target::Object).to_vec();
        cast(&s, P0, &SEEDS_OF_STRENGTH, targets, pool())
            .stack
            .len()
    };
    assert_eq!(seeds([bill, bears, bill]), 1);
    assert_eq!(seeds([bill, bill, bill]), 2, "her only, three times over");
}

#[test]
fn bill_potts_copies_an_ability_that_targets_only_her() {
    let (s, bill) = bill_with(&[], &[PRODIGAL_SORCERER, GRIZZLY_BEARS]);
    let tim = bf(&s, P0, &PRODIGAL_SORCERER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, tim, "{T}");
    let ping = |at: Target| activate(&s, P0, tim, i, vec![at], Payment::default()).unwrap();
    assert_eq!(ping(Target::Player(P1)).stack.len(), 1);
    assert_eq!(ping(Target::Object(bears)).stack.len(), 1);
    let s = ping(Target::Object(bill));
    assert_eq!(s.stack.len(), 2);
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Player(P1)]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.object(bill).unwrap().damage, 1);
}

/// An opponent's spell doesn't count.
#[test]
fn bill_potts_ignores_an_opponents_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BILL_POTTS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bill = Target::Object(bf(&s, P0, &BILL_POTTS));
    let s = cast(&s, P1, &SHOCK, vec![bill], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Coward // Killer ------------------------------------------------------

#[test]
fn coward_makes_a_creature_a_coward_and_time_travels() {
    let s = Scenario::new()
        .hand(P0, &[COWARD_KILLER, ANCESTRAL_VISION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[RAGING_GOBLIN])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P1, 3)
        .build();
    let vision = s.find_in_hand(P0, &ANCESTRAL_VISION).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, vision)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = give(&s, P0, ManaType::Red, 2);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let vision = exiled(&s, &ANCESTRAL_VISION);
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &COWARD_KILLER,
        vec![Target::Object(bears)],
    ));
    let s = choose(&choose(&s, P0, vec![]), P0, vec![vision]);
    assert_eq!(time(&s, vision), 3);
    let types = |s: &GameState| s.characteristics(bears).unwrap().subtypes;
    assert_eq!(types(&s), ["Bear", "Coward"]);
    // It can't block.
    let goblin = bf(&s, P0, &RAGING_GOBLIN);
    let s = attack(&to_declare_attackers(&s), P0, &[goblin], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, goblin)]).is_err());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(types(&s), ["Bear"]);
}

#[test]
fn killer_hits_the_target_and_the_creatures_that_share_a_type_with_it() {
    let killed = |target: &OracleId| {
        let s = Scenario::new()
            .hand(P0, &[COWARD_KILLER])
            // Goblin; Goblin Warrior; Human Wizard; Elf Druid.
            .battlefield(P0, &[RAGING_GOBLIN, PRODIGAL_SORCERER])
            .battlefield(P1, &[GOBLIN_PIKER, ELVISH_MYSTIC, ORNITHOPTER])
            .mana(P0, ManaType::Red, 4)
            .build();
        let target = s
            .find_on_battlefield(P1, target)
            .map(Target::Object)
            .unwrap();
        let id = s.find_in_hand(P0, &COWARD_KILLER).unwrap();
        let s = try_cast_half(&s, P0, id, SplitHalf::Right, vec![target], 0).unwrap();
        let s = resolve_top(&s);
        assert_eq!(life(&s), (20, 20));
        [P0, P1].map(|p| s.player(p).graveyard.len())
    };
    // The spell is in P0's graveyard too.
    assert_eq!(killed(&GOBLIN_PIKER), [2, 1]);
    // An Ornithopter (0/2) is a Thopter: nothing else shares it.
    assert_eq!(killed(&ORNITHOPTER), [1, 1]);
}

// ----- Dan Lewis -------------------------------------------------------------

#[test]
fn dan_lewis_makes_artifacts_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[DAN_LEWIS, SOL_RING, BONESPLITTER, ORNITHOPTER])
        .battlefield(P1, &[MIND_STONE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let dan = bf(&s, P0, &DAN_LEWIS);
    let ring = bf(&s, P0, &SOL_RING);
    let equips = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .filter(|a| matches!(a, Ability::Equip(_) | Ability::EquipWith(_)))
            .count()
    };
    let is_equipment = |s: &GameState, id| s.characteristics(id).unwrap().has_subtype("Equipment");
    assert!(is_equipment(&s, ring));
    assert_eq!(equips(&s, ring), 1);
    // Not one that's Equipment already, a creature, or an opponent's.
    assert_eq!(equips(&s, bf(&s, P0, &BONESPLITTER)), 1);
    for other in [bf(&s, P0, &ORNITHOPTER), bf(&s, P1, &MIND_STONE)] {
        assert!(!is_equipment(&s, other));
        assert_eq!(equips(&s, other), 0);
    }
    // Equip {1}: +1/+0. It keeps its own ability.
    let i = ability_index(&s, ring, "Equip");
    let s = activate(
        &s,
        P0,
        ring,
        i,
        vec![Target::Object(dan)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    let s = resolve_top(&s);
    assert_eq!(s.object(ring).unwrap().attached_to, Some(dan));
    assert_eq!(pt(&s, dan), (3, 2));
    let tapped = activate(&s, P0, ring, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), 6);
}

/// Dan's Sol Ring attached to a Grizzly Bears, `answer` in P0's hand.
fn ring_on_bears(answer: OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[DAN_LEWIS, SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[answer])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let (ring, bears) = (bf(&s, P0, &SOL_RING), bf(&s, P0, &GRIZZLY_BEARS));
    let i = ability_index(&s, ring, "Equip");
    let bears_target = vec![Target::Object(bears)];
    let s = activate(&s, P0, ring, i, bears_target, Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (3, 2));
    (s, ring, bears)
}

/// Ruling: once Dan leaves, the artifact stops being an Equipment and falls
/// off what it equipped.
#[test]
fn dan_lewis_leaving_unattaches_the_artifact() {
    let (s, ring, bears) = ring_on_bears(MURDER);
    let s = give(&s, P0, ManaType::Black, 3);
    let dan = vec![Target::Object(bf(&s, P0, &DAN_LEWIS))];
    let s = resolve_top(&cast(&s, P0, &MURDER, dan, Payment::from_pool()));
    assert_eq!(s.object(ring).unwrap().attached_to, None);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Ruling: an artifact that becomes a creature is no longer an Equipment.
#[test]
fn dan_lewis_ignores_an_artifact_that_becomes_a_creature() {
    let (s, ring, bears) = ring_on_bears(ENSOUL_ARTIFACT);
    let s = give(&s, P0, ManaType::Blue, 2);
    let target = vec![Target::Object(ring)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENSOUL_ARTIFACT,
        target,
        Payment::from_pool(),
    ));
    let now = s.characteristics(ring).unwrap();
    assert!(!now.has_subtype("Equipment"));
    assert_eq!(pt(&s, ring), (5, 5));
    assert_eq!(s.object(ring).unwrap().attached_to, None);
    assert_eq!(pt(&s, bears), (2, 2));
}

// ----- Decaying Time Loop ----------------------------------------------------

#[test]
fn decaying_time_loop_redraws_the_hand_and_has_retrace() {
    let s = Scenario::new()
        .hand(P0, &[DECAYING_TIME_LOOP, FOREST, SHOCK])
        .library(P0, &[MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DECAYING_TIME_LOOP,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    let from_graveyard = s.find_in_graveyard(P0, &DECAYING_TIME_LOOP).unwrap();
    let land = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    assert!(cast_from(&s, P0, from_graveyard, vec![], Payment::from_pool()).is_err());
    let retrace = Payment {
        additional: vec![AdditionalCost::Discard(land)],
        ..Payment::from_pool()
    };
    // The land pays the cost, so one card is left to discard.
    let s = resolve_top(&cast_from(&s, P0, from_graveyard, vec![], retrace).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &DECAYING_TIME_LOOP).is_some());
}

// ----- Delete ----------------------------------------------------------------

#[test]
fn delete_hits_nonartifact_creatures_and_players() {
    let s = Scenario::new()
        .hand(P0, &[DELETE])
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast_x(&s, P0, &DELETE, vec![], 2, Payment::from_pool()));
    assert_eq!(life(&s), (18, 18));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().damage, 2);
    assert_eq!(s.object(bf(&s, P0, &ORNITHOPTER)).unwrap().damage, 0);
}

// ----- Donna Noble -----------------------------------------------------------

/// Donna paired with a Grizzly Bears (soulbond), with an unpaired Hill Giant.
fn donna_paired() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[DONNA_NOBLE])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK, DELETE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = option(&resolve_top(&s), P0, 1);
    let (donna, bears) = (bf(&s, P0, &DONNA_NOBLE), bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.object(donna).unwrap().paired.map(|p| p.with), Some(bears));
    (give(&s, P0, ManaType::Red, 5), donna, bears)
}

#[test]
fn donna_noble_passes_on_damage_to_her_or_her_pair() {
    let (s, donna, bears) = donna_paired();
    for hurt in [donna, bears] {
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(hurt)],
            Payment::from_pool(),
        ));
        assert!(
            matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty(),
            "{:?}",
            s.pending
        );
        let s = settle_at_opponent(&s);
        assert_eq!(life(&s), (20, 18));
    }
}

/// Resolves everything, each trigger's "target opponent" being P1.
fn settle_at_opponent(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..20 {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Player(P1)])
            }
            Some(other) => panic!("unexpected {other:?}"),
            None if s.stack.is_empty() => return s,
            None => resolve_top(&s),
        };
    }
    panic!("never settled")
}

/// Rulings: both dealt damage at once is two triggers, lethal or not.
#[test]
fn donna_noble_triggers_for_each_of_the_two() {
    let (s, ..) = donna_paired();
    let s = give(&s, P0, ManaType::Red, 1);
    for x in [3, 4] {
        // Delete: X damage to each creature and player; 4 kills Donna too.
        let s = cast_x(&s, P0, &DELETE, vec![], x, Payment::from_pool());
        let s = settle_at_opponent(&resolve_top(&s));
        let x = x as i32;
        assert_eq!(life(&s), (20 - x, 20 - 3 * x));
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
        assert_eq!(s.find_on_battlefield(P0, &DONNA_NOBLE).is_none(), x == 4);
    }
}

#[test]
fn donna_noble_unpaired_ignores_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DONNA_NOBLE, HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![giant], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Ecstatic Beauty -------------------------------------------------------

#[test]
fn ecstatic_beauty_exiles_three_and_suspends_those_with_suspend() {
    let s = long_game_with(&[RIFT_BOLT, SHOCK, MOUNTAIN, FOREST])
        .hand(P0, &[ECSTATIC_BEAUTY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ECSTATIC_BEAUTY,
        vec![],
        Payment::from_pool(),
    ));
    let rift = exiled(&s, &RIFT_BOLT);
    let shock = exiled(&s, &SHOCK);
    let mountain = exiled(&s, &MOUNTAIN);
    assert_eq!([rift, shock, mountain].map(|id| time(&s, id)), [4, 0, 0]);
    // They may be played this turn, the one with counters too.
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    let bolt = |s: &GameState| {
        let s = give(s, P0, ManaType::Red, 3);
        cast_from(&s, P0, rift, vec![Target::Player(P1)], Payment::from_pool())
    };
    assert_eq!(resolve_top(&bolt(&s).unwrap()).player(P1).life, 17);
    // Left alone, it's suspended: a counter comes off each of your upkeeps.
    let s = next_main(&s, P0);
    assert_eq!(time(&s, rift), 3);
    assert!(bolt(&s).is_err(), "only that turn");
}

#[test]
fn ecstatic_beauty_can_be_suspended() {
    let s = Scenario::new()
        .hand(P0, &[ECSTATIC_BEAUTY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &ECSTATIC_BEAUTY).unwrap();
    let suspend = GameAction::suspend(P0, card).payment(Payment::from_pool());
    let s = act(&s, suspend.build());
    assert_eq!(time(&s, exiled(&s, &ECSTATIC_BEAUTY)), 4);
}

// ----- Ensnared by the Mara --------------------------------------------------

fn ensnare(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ENSNARED_BY_THE_MARA])
        .library(P1, library)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENSNARED_BY_THE_MARA,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P1));
    s
}

#[test]
fn ensnared_by_the_mara_first_option_gives_you_a_spell() {
    let s = ensnare(&[FOREST, GRIZZLY_BEARS, SHOCK, SHOCK, SHOCK]);
    let s = option(&s, P1, 0);
    // P0, not P1, may cast it, now.
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P0));
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(s.exile.len(), 2);
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert_eq!(declined.exile.len(), 2);
    assert!(cast_from(&declined, P0, bears, vec![], free()).is_err());
    let s = resolve_stack(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(life(&s), (20, 20));
}

#[test]
fn ensnared_by_the_mara_second_option_deals_the_total_mana_value() {
    // 4 + 2 + 0 + 1.
    let s = ensnare(&[HILL_GIANT, GRIZZLY_BEARS, FOREST, SHOCK, SHOCK]);
    let s = option(&s, P1, 1);
    assert!(s.pending.is_none());
    assert_eq!(s.exile.len(), 4);
    assert_eq!(life(&s), (20, 13));
}

/// An impossible option may be chosen (701.55b): no nonland card, nothing to
/// cast.
#[test]
fn ensnared_by_the_mara_library_without_a_nonland_card() {
    let s = option(&ensnare(&[FOREST, FOREST]), P1, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.exile.len(), 2);
}

// ----- Flaming Tyrannosaurus -------------------------------------------------

#[test]
fn flaming_tyrannosaurus_paradox_and_death() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMING_TYRANNOSAURUS])
        .graveyard(P0, &[FIREBOLT])
        .hand(P0, &[SHOCK, MURDER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rex = bf(&s, P0, &FLAMING_TYRANNOSAURUS);
    // A spell from the hand doesn't count.
    let from_hand = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(from_hand.stack.len(), 1);
    let s = flash_back_firebolt(&s, Target::Player(P1));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(life(&s), (20, 17));
    assert_eq!(pt(&s, rex), (6, 6));
    let s = give(&resolve_top(&s), P0, ManaType::Black, 3);
    assert_eq!(life(&s), (20, 15));
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(rex)],
        Payment::from_pool(),
    );
    // Its power as it last existed, the counter included.
    assert_eq!(life(&resolve_stack(&s)), (20, 9));
}

// ----- The Flux --------------------------------------------------------------

#[test]
fn the_flux_chapter_one_damages_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[THE_FLUX])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .mana(P0, ManaType::Red, 4)
        .build();
    let (giant, wurm) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &CRAW_WURM));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &THE_FLUX, vec![], Payment::from_pool()));
    let at = |target: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(target)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(at(bears).is_err());
    let s = resolve_stack(&at(wurm).unwrap());
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some(), "a 6/4");
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

#[test]
fn the_flux_plays_the_top_card_then_adds_six_red() {
    let start = |lore: u32| {
        // The step before the main phase in which it gets its next counter.
        Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[THE_FLUX])
            .counters(P0, &THE_FLUX, CounterKind::lore(), lore - 1)
            .library(P0, &[FOREST, SHOCK, FOREST, FOREST])
            .unknown_library(P1, 5)
            .build()
    };
    let main = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
        })
    };
    // Chapter V.
    let s = resolve_top(&main(&start(4)));
    let shock = exiled(&s, &SHOCK);
    let s2 = give(&s, P0, ManaType::Red, 1);
    assert!(
        cast_from(
            &s2,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    assert!(s.find_on_battlefield(P0, &THE_FLUX).is_some());
    // Chapter VI, then it's sacrificed.
    let s = main(&start(5));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 6);
    assert!(s.find_on_battlefield(P0, &THE_FLUX).is_none());
}

// ----- Impending Flux --------------------------------------------------------

#[test]
fn impending_flux_counts_spells_cast_from_elsewhere() {
    let start = || {
        long_game()
            .hand(P0, &[IMPENDING_FLUX, SHOCK])
            .graveyard(P0, &[FIREBOLT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 4)
            .build()
    };
    let pool = Payment::from_pool;
    // From the hand, after another from the hand: 1.
    let s = start();
    let p1 = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, p1, pool()));
    let one = resolve_top(&cast(&s, P0, &IMPENDING_FLUX, vec![], pool()));
    assert_eq!(life(&one), (20, 17));
    assert_eq!(one.object(bf(&one, P1, &HILL_GIANT)).unwrap().damage, 1);
    assert_eq!(one.object(bf(&one, P0, &GRIZZLY_BEARS)).unwrap().damage, 0);
    // After a flashback spell: 2.
    let s = resolve_top(&flash_back_firebolt(&s, Target::Player(P1)));
    let s = give(&s, P0, ManaType::Red, 3);
    let two = resolve_top(&cast(&s, P0, &IMPENDING_FLUX, vec![], pool()));
    assert_eq!(life(&two), (20, 14));
}

/// Ruling: cast from exile, foretold, it counts itself.
#[test]
fn impending_flux_foretold_counts_itself() {
    let s = long_game()
        .hand(P0, &[IMPENDING_FLUX])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &IMPENDING_FLUX).unwrap();
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::from_pool(),
        },
    );
    let foretold = exiled(&s, &IMPENDING_FLUX);
    let payment = || Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::from_pool()
    };
    let now = give(&s, P0, ManaType::Red, 3);
    assert!(cast_from(&now, P0, foretold, vec![], payment()).is_err());
    let s = give(&next_main(&s, P0), P0, ManaType::Red, 3);
    let s = resolve_top(&cast_from(&s, P0, foretold, vec![], payment()).unwrap());
    assert_eq!(life(&s), (20, 18));
}

// ----- Into the Time Vortex --------------------------------------------------

#[test]
fn into_the_time_vortex_cascades_twice_with_rebound() {
    let s = long_game_with(&[FOREST, SHOCK, CRAW_WURM])
        .hand(P0, &[INTO_THE_TIME_VORTEX])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(&s, P0, &INTO_THE_TIME_VORTEX, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "cascade");
    let s = resolve_top(&s);
    let shock = exiled(&s, &SHOCK);
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(life(&s), (20, 18));
    // Rebound: exiled, and cast again on the next upkeep, cascading again.
    let vortex = exiled(&s, &INTO_THE_TIME_VORTEX);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, vortex, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 2, "cascade again");
}

// ----- Iraxxa, Empress of Mars -----------------------------------------------

#[test]
fn iraxxa_makes_alien_warriors_and_has_battle_cry() {
    let s = Scenario::new()
        .battlefield(P0, &[IRAXXA_EMPRESS_OF_MARS, GRIZZLY_BEARS])
        .graveyard(P0, &[FIREBOLT])
        .build();
    let s = flash_back_firebolt(&s, Target::Player(P1));
    let s = resolve_stack(&s);
    let token = of_subtype(&s, "Warrior")
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!(pt(&s, token), (2, 2));
    let token = s.characteristics(token).unwrap();
    assert!(token.has_subtype("Alien") && token.has_subtype("Warrior"));
    let (iraxxa, bears) = (
        bf(&s, P0, &IRAXXA_EMPRESS_OF_MARS),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    assert!(s.has_keyword(iraxxa, Keyword::Trample));
    let s = attack(&to_declare_attackers(&s), P0, &[iraxxa, bears], P1);
    let s = resolve_stack(&s);
    assert_eq!((pt(&s, iraxxa), pt(&s, bears)), ((5, 4), (3, 2)));
}

// ----- Memory Worm -----------------------------------------------------------

#[test]
fn memory_worm_damages_and_loots_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMORY_WORM])
        .graveyard(P0, &[FIREBOLT])
        .hand(P1, &[FOREST, SHOCK])
        .library(P1, &[GRIZZLY_BEARS, FOREST])
        .build();
    let worm = bf(&s, P0, &MEMORY_WORM);
    let s = flash_back_firebolt(&s, Target::Player(P0));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(life(&s), (20, 18));
    // P1 chooses what to discard, before drawing.
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P1));
    assert_eq!(s.player(P1).library.len(), 2);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SHOCK).is_some());
    assert_eq!(plus_ones(&s, worm), 1);
}

// ----- The Parting of the Ways -----------------------------------------------

#[test]
fn the_parting_of_the_ways_suspends_the_top_five_and_time_travels() {
    let s = long_game_with(&[FOREST, SHOCK, RIFT_BOLT, HILL_GIANT, ORNITHOPTER])
        .hand(P0, &[THE_PARTING_OF_THE_WAYS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_PARTING_OF_THE_WAYS,
        vec![],
        Payment::from_pool(),
    ));
    let suspended = |s: &GameState, card: &OracleId| {
        let id = exiled(s, card);
        has_suspend(s, id)
    };
    let counters = |s: &GameState, card: &OracleId| time(s, exiled(s, card));
    assert_eq!(counters(&s, &FOREST), 0);
    assert!(!suspended(&s, &FOREST));
    for (card, n) in [
        (SHOCK, 1),
        (RIFT_BOLT, 3),
        (HILL_GIANT, 4),
        (ORNITHOPTER, 0),
    ] {
        assert_eq!(counters(&s, &card), n, "{card}");
        assert!(suspended(&s, &card), "{card}");
    }
    // The next turn: Shock's last counter comes off in the upkeep; then
    // chapter II, time travel twice.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.step == Step::Upkeep
            && s.stack.is_empty()
            && !s.pending.is_some()
            || matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::CastIfAble { .. },
                    ..
                })
            )
    });
    let s = option(&s, P0, 0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let giant = exiled(&s, &HILL_GIANT);
    assert_eq!(time(&s, giant), 3);
    let s = resolve_top(&s);
    let s = choose(&choose(&s, P0, vec![]), P0, vec![giant]);
    assert_eq!(time(&s, giant), 2, "the first is done before the second");
    let s = choose(&choose(&s, P0, vec![]), P0, vec![giant]);
    assert_eq!(time(&s, giant), 1);
    assert!(s.pending.is_none());
}

#[test]
fn the_parting_of_the_ways_destroys_up_to_one_artifact() {
    let start = || {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[THE_PARTING_OF_THE_WAYS, SOL_RING])
            .counters(P0, &THE_PARTING_OF_THE_WAYS, CounterKind::lore(), 1)
            .battlefield(P1, &[MIND_STONE, BONESPLITTER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        advance_until(&s, |s| {
            s.turn.active_player == P0 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        })
    };
    let s = start();
    let at = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(Target::Object).collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    let (stone, axe) = (bf(&s, P1, &MIND_STONE), bf(&s, P1, &BONESPLITTER));
    assert!(at(vec![stone, axe]).is_err());
    assert!(at(vec![bf(&s, P0, &SOL_RING)]).is_err());
    let hit = resolve_top(&at(vec![stone]).unwrap());
    assert!(hit.find_on_battlefield(P1, &MIND_STONE).is_none());
    assert!(
        hit.find_on_battlefield(P0, &THE_PARTING_OF_THE_WAYS)
            .is_none()
    );
    let none = resolve_top(&at(vec![]).unwrap());
    assert!(none.find_on_battlefield(P1, &MIND_STONE).is_some());
}

// ----- Return the Past -------------------------------------------------------

#[test]
fn return_the_past_gives_flashback_on_your_turn() {
    let s = long_game()
        .battlefield(P0, &[RETURN_THE_PAST])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS, ANCESTRAL_VISION])
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let payment = || Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let p1 = || vec![Target::Player(P1)];
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let vision = s.find_in_graveyard(P0, &ANCESTRAL_VISION).unwrap();
    // Ruling: no mana cost, no flashback cost.
    assert!(cast_from(&s, P0, vision, p1(), payment()).is_err());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], payment()).is_err());
    let done = resolve_top(&cast_from(&s, P0, shock, p1(), payment()).unwrap());
    assert_eq!(life(&done), (20, 18));
    exiled(&done, &SHOCK);
    // Not on the opponent's turn, for either player.
    let s = next_main(&s, P1);
    let s = give(&s, P1, ManaType::Red, 1);
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    assert!(cast_from(&s, P1, theirs, p1(), payment()).is_err());
    let s = give(&act(&s, GameAction::pass(P1)), P0, ManaType::Red, 1);
    assert!(cast_from(&s, P0, shock, p1(), payment()).is_err());
}

// ----- RMS Titanic -----------------------------------------------------------

#[test]
fn rms_titanic_sinks_into_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[RMS_TITANIC, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let ship = bf(&s, P0, &RMS_TITANIC);
    assert!(crew(&s, ship, &[bf(&s, P0, &GRIZZLY_BEARS)]).is_err());
    let s = crew(&s, ship, &[bf(&s, P0, &HILL_GIANT)]).unwrap();
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::Trample));
    let s = resolve_stack(&hit_unblocked(&s, ship));
    assert_eq!(life(&s), (20, 13));
    assert!(s.find_in_graveyard(P0, &RMS_TITANIC).is_some());
    assert_eq!(of_subtype(&s, "Treasure").len(), 7);
}

// ----- Ryan Sinclair ---------------------------------------------------------

fn ryan_attacks(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[RYAN_SINCLAIR])
        .library(P0, library)
        .step(Step::DeclareAttackers)
        .build();
    let ryan = bf(&s, P0, &RYAN_SINCLAIR);
    resolve_top(&attack(&s, P0, &[ryan], P1))
}

#[test]
fn ryan_sinclair_casts_a_cheap_enough_spell() {
    let library = [FOREST, GRIZZLY_BEARS, HILL_GIANT, SHOCK];
    let s = ryan_attacks(&library);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let cast = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(cast.exile.is_empty());
    assert_eq!(cast.player(P0).library.len(), 3);
    assert_eq!(
        face_name(&cast, *cast.player(P0).library.last().unwrap()),
        "Forest"
    );
    // Declined, both go to the bottom.
    let s = option(&s, P0, 0);
    assert!(s.exile.is_empty());
    let names: Vec<_> = s
        .player(P0)
        .library
        .iter()
        .take(2)
        .map(|id| face_name(&s, *id))
        .collect();
    assert_eq!(names, ["Hill Giant", "Shock"]);
}

/// Hill Giant's mana value, 4, is more than Ryan's power, 2.
#[test]
fn ryan_sinclair_cant_cast_an_expensive_spell() {
    let s = ryan_attacks(&[HILL_GIANT, SHOCK]);
    let s = if s.pending.is_some() {
        let giant = exiled(&s, &HILL_GIANT);
        assert!(cast_from(&s, P0, giant, vec![], free()).is_err());
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.exile.is_empty());
    assert_eq!(
        face_name(&s, *s.player(P0).library.last().unwrap()),
        "Hill Giant"
    );
}

// ----- Sibylline Soothsayer --------------------------------------------------

#[test]
fn sibylline_soothsayer_suspends_the_first_expensive_card() {
    let s = Scenario::new()
        .hand(P0, &[SIBYLLINE_SOOTHSAYER])
        .library(P0, &[FOREST, SHOCK, HILL_GIANT, CRAW_WURM])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SIBYLLINE_SOOTHSAYER,
        vec![],
        Payment::from_pool(),
    ));
    let giant = exiled(&s, &HILL_GIANT);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(time(&s, giant), 3);
    assert!(has_suspend(&s, giant));
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(face_name(&s, library[0]), "Craw Wurm");
}

/// With no such card the whole library is revealed and put back.
#[test]
fn sibylline_soothsayer_may_find_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SIBYLLINE_SOOTHSAYER])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SIBYLLINE_SOOTHSAYER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Sontaran General ------------------------------------------------------

#[test]
fn sontaran_general_goads_a_creature_that_cant_block() {
    let s = long_game()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SONTARAN_GENERAL, GRIZZLY_BEARS, RAGING_GOBLIN])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .build();
    let general = bf(&s, P0, &SONTARAN_GENERAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let goblin = bf(&s, P0, &RAGING_GOBLIN);
    let giant = bf(&s, P1, &HILL_GIANT);
    // Two attackers aren't a battalion.
    assert!(attack(&s, P0, &[general, bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[general, bears, goblin], P1);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.goaders(giant).is_empty());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.goaders(giant), [P0]);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    let wurm = bf(&s, P1, &CRAW_WURM);
    assert!(try_declare_blocks(&s, P1, &[(wurm, bears)]).is_ok());
    // On their turn the Giant must attack; the Wurm needn't.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_ok());
}

// ----- The Sound of Drums ----------------------------------------------------

#[test]
fn the_sound_of_drums_goads_and_doubles_combat_damage() {
    let s = long_game()
        .hand(P0, &[THE_SOUND_OF_DRUMS])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .build();
    let tim = bf(&s, P1, &PRODIGAL_SORCERER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_SOUND_OF_DRUMS,
        vec![Target::Object(tim)],
        Payment::from_pool(),
    ));
    assert_eq!(s.goaders(tim), [P0]);
    // Not its other damage.
    let i = ability_index(&s, tim, "{T}");
    let pinged = act(&next_main(&s, P1), GameAction::pass(P1));
    let pinged = if pinged.priority == Some(P1) {
        pinged
    } else {
        next_main(&s, P1)
    };
    let pinged = activate(
        &pinged,
        P1,
        tim,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(life(&resolve_top(&pinged)), (19, 20));
    // It must attack; its 1 combat damage is 2.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = attack(&s, P1, &[tim], P0);
    let hit = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&hit), (18, 20));
    // Blocked, the blocker is dealt 2.
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = block(&to_declare_blockers(&s), P0, giant, tim);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    // The Aura went to the graveyard with it, and comes back for {2}{R}.
    let s = give(&next_main(&s, P0), P0, ManaType::Red, 3);
    let s = activate_from_graveyard(
        &s,
        P0,
        &THE_SOUND_OF_DRUMS,
        "Return this card",
        Payment::from_pool(),
    );
    assert!(s.find_in_hand(P0, &THE_SOUND_OF_DRUMS).is_some());
}

/// Her combat damage takes that many time counters off a suspended card you
/// own, which is cast when the last goes.
#[test]
fn amy_pond_hurries_a_suspended_card() {
    let after_hit = |card: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[AMY_POND])
            .hand(P0, std::slice::from_ref(card))
            .mana(P0, ManaType::Red, 1)
            .build();
        let id = s.find_in_hand(P0, card).unwrap();
        let suspend = GameAction::suspend(P0, id).payment(Payment::from_pool());
        let s = act(&s, suspend.build());
        resolve_stack(&hit_unblocked(&s, bf(&s, P0, &AMY_POND)))
    };
    // Keldon Halberdier, suspend 4.
    let s = after_hit(&KELDON_HALBERDIER);
    assert_eq!(time(&s, exiled(&s, &KELDON_HALBERDIER)), 2);
    assert!(s.pending.is_none());
    // Rift Bolt, suspend 1: the last counter, so it's cast for free.
    let s = after_hit(&RIFT_BOLT);
    let bolt = exiled(&s, &RIFT_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(resolve_stack(&s).player(P1).life, 15);
    // No suspended card: nothing to choose.
    let s = Scenario::new().battlefield(P0, &[AMY_POND]).build();
    let s = resolve_stack(&hit_unblocked(&s, bf(&s, P0, &AMY_POND)));
    assert!(s.pending.is_none());
}

// ----- Day of the Moon -------------------------------------------------------

/// Each chapter goads the creatures with any name chosen for it so far, and
/// only creatures' names may be chosen.
#[test]
fn day_of_the_moon_goads_every_name_chosen() {
    let s = long_game()
        .hand(P0, &[DAY_OF_THE_MOON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let [bears, giant, cub] = [&GRIZZLY_BEARS, &HILL_GIANT, &BEAR_CUB].map(|c| bf(&s, P1, c));
    let cast = cast(&s, P0, &DAY_OF_THE_MOON, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&cast));
    let shock = GameAction::ChooseName {
        player: P0,
        name: "Shock".into(),
    };
    assert!(apply(&s, shock, &ApplyFlags::NONE).is_err());
    let s = name(&s, P0, "Grizzly Bears");
    let goaded = |s: &GameState| [mine, bears, giant, cub].map(|id| !s.goaders(id).is_empty());
    assert_eq!(goaded(&s), [true, true, false, false]);
    // P0's next turn: no longer goaded, until the chapter names another.
    // Until then, they must attack.
    let s = attack(&to_declare_attackers(&s), P0, &[mine], P1);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number > turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    assert_eq!(goaded(&s), [false; 4]);
    let s = name(&resolve_top(&s), P0, "Hill Giant");
    assert_eq!(goaded(&s), [true, true, true, false]);
}
