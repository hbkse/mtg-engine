//! Behaviour tests for the colorless Final Fantasy Commander (FIC) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn rich_scenario() -> Scenario {
    plenty(Scenario::new(), P0)
}

/// The position with more than enough mana of every kind for P0.
fn rich(scenario: Scenario) -> GameState {
    plenty(scenario, P0).build()
}

fn at(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Conformer Shuriken: "Equipped creature has "Whenever this creature
/// attacks, tap target creature defending player controls. If that creature
/// has greater power than this creature, put a number of +1/+1 counters on
/// this creature equal to the difference." Equip {2}."
#[test]
fn conformer_shuriken_matches_a_bigger_defender() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .attached(P0, &CONFORMER_SHURIKEN, P0, &BEAR_CUB)
        .battlefield(P1, &[COLOSSAL_DREADMAW, SAVANNAH_LIONS, ORNITHOPTER])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: at(bf(&s, P0, &HILL_GIANT)),
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    for (card, counters) in [
        (COLOSSAL_DREADMAW, 4),
        (SAVANNAH_LIONS, 0),
        (ORNITHOPTER, 0),
    ] {
        let target = bf(&s, P1, &card);
        let s = resolve_top(&choose_targets(&s, P0, at(target)));
        assert!(s.object(target).unwrap().tapped);
        assert_eq!(plus_ones(&s, bear), counters);
        assert_eq!(plus_ones(&s, target), 0);
    }
}

/// Conformer Shuriken: the powers are compared as the ability resolves, and a
/// tapped creature is a legal target.
#[test]
fn conformer_shuriken_compares_as_it_resolves() {
    let s = rich(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &CONFORMER_SHURIKEN, P0, &BEAR_CUB)
            .battlefield_tapped(P1, &[COLOSSAL_DREADMAW])
            .hand(P0, &[GIANT_GROWTH]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = choose_targets(&s, P0, at(bf(&s, P1, &COLOSSAL_DREADMAW)));
    let s = play(&s, P0, &GIANT_GROWTH, at(bear));
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, bear), 1, "6 against 5");
}

/// The equipped Bear Cub deals combat damage to P1, whose library is
/// `library`, and Fishing Gear's trigger resolves up to its choice.
fn fish(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FISHING_GEAR, P0, &BEAR_CUB)
        .library(P1, library)
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &BEAR_CUB));
    assert_eq!(s.stack.len(), 1);
    resolve_top(&s)
}

fn fish_tokens(s: &GameState) -> usize {
    s.permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Fish Token")
        .count()
}

/// Fishing Gear: "Whenever equipped creature deals combat damage to a player,
/// exile the top card of that player's library. If it's a permanent card, you
/// may put it onto the battlefield under your control. If you don't, create a
/// 1/1 blue Fish creature token."
#[test]
fn fishing_gear_catches_a_permanent_or_a_fish() {
    for card in [HILL_GIANT, FOREST, SOL_RING] {
        let s = fish(&[card.clone(), SHOCK]);
        assert_eq!(s.player(P1).library.len(), 1);
        let taken = option(&s, P0, 1);
        let object = taken.object(bf(&taken, P0, &card)).unwrap();
        assert_eq!((object.controller, object.owner), (P0, P1));
        assert_eq!(fish_tokens(&taken), 0);
        let left = option(&s, P0, 0);
        assert_eq!(fish_tokens(&left), 1);
        assert_eq!(exiled_owned_by(&left, P1).len(), 1, "it stays in exile");
    }
}

/// Fishing Gear: a card that isn't a permanent card stays in exile, and you
/// get a Fish; so with an empty library, and with an Aura that has nothing to
/// enchant.
#[test]
fn fishing_gear_without_a_permanent_makes_a_fish() {
    let s = fish(&[SHOCK]);
    assert!(s.pending.is_none());
    assert_eq!(fish_tokens(&s), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let s = fish(&[]);
    assert_eq!(fish_tokens(&s), 1);
    // Wild Growth enchants a land, and there is none.
    let s = fish(&[WILD_GROWTH]);
    let s = option(&s, P0, 1);
    assert_eq!(fish_tokens(&s), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Fishing Gear: "Equip {2}", and damage that isn't combat damage or isn't to
/// a player does nothing: a blocked attack.
#[test]
fn fishing_gear_needs_combat_damage_to_a_player() {
    let s = rich(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[COLOSSAL_DREADMAW, BEAR_CUB])
            .attached(P0, &FISHING_GEAR, P0, &BEAR_CUB)
            .battlefield(P1, &[HILL_GIANT])
            .library(P1, &[SHOCK]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = to_declare_blockers(&attack(&s, P0, &[bear], P1));
    let s = block(&s, P1, bf(&s, P1, &HILL_GIANT), bear);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(fish_tokens(&s), 0);
    assert_eq!(s.player(P1).library.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FISHING_GEAR])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&use_ability(&s, P0, &FISHING_GEAR, "Equip", at(bear)).unwrap());
    let gear = s.object(bf(&s, P0, &FISHING_GEAR)).unwrap();
    assert_eq!(gear.attached_to, Some(bear));
}

/// The Warring Triad: "As long as there are fewer than eight cards in your
/// graveyard, The Warring Triad isn't a creature." It keeps its other types
/// and abilities, and loses the God type with the creature type.
#[test]
fn the_warring_triad_is_a_creature_with_eight_cards_in_your_graveyard() {
    let with = |cards: usize, theirs: usize| {
        Scenario::new()
            .battlefield(P0, &[THE_WARRING_TRIAD])
            .graveyard(P0, &vec![SHOCK; cards])
            .graveyard(P1, &vec![SHOCK; theirs])
            .build()
    };
    let s = with(7, 8);
    let triad = bf(&s, P0, &THE_WARRING_TRIAD);
    assert!(!s.is_creature(triad));
    let card = s.characteristics(triad).unwrap();
    assert!(card.has_type(CardType::Artifact));
    assert!(!card.has_subtype("God"));
    let s = with(8, 0);
    let triad = bf(&s, P0, &THE_WARRING_TRIAD);
    assert!(s.is_creature(triad));
    assert_eq!(pt(&s, triad), (5, 5));
    for keyword in [Keyword::Flying, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(triad, keyword));
    }
    assert!(s.characteristics(triad).unwrap().has_subtype("God"));
}

/// The Warring Triad: a creature card in hand and a creature spell on the
/// stack, whatever the graveyard; it enters as a creature or not by the
/// graveyard (the rulings).
#[test]
fn the_warring_triad_enters_by_the_graveyard() {
    for (cards, enters_as_creature) in [(7, false), (8, true)] {
        let s = rich(
            Scenario::new()
                .battlefield(P0, &[SOUL_WARDEN])
                .graveyard(P0, &vec![SHOCK; cards])
                .hand(P0, &[THE_WARRING_TRIAD]),
        );
        let s = cast(&s, P0, &THE_WARRING_TRIAD, vec![], Payment::from_pool());
        let spell = s.characteristics(spell_at(&s, 0)).unwrap();
        assert!(spell.has_type(CardType::Creature));
        let s = resolve_stack(&s);
        assert_eq!(s.player(P0).life, 20 + enters_as_creature as i32);
    }
}

/// The Warring Triad stops being a creature while attacking: it's removed from
/// combat (rule 506.4), and doesn't rejoin when it's a creature again.
#[test]
fn the_warring_triad_leaves_combat_when_it_stops_being_a_creature() {
    let s = plenty(
        rich_scenario()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[THE_WARRING_TRIAD])
            .graveyard(P0, &[SHOCK; 8])
            .hand(P0, &[SHOCK])
            .hand(P1, &[CREMATE])
            .unknown_library(P1, 3),
        P1,
    )
    .build();
    let triad = bf(&s, P0, &THE_WARRING_TRIAD);
    let s = act(&attack(&s, P0, &[triad], P1), GameAction::pass(P0));
    let shock = s.player(P0).graveyard[0];
    let s = play(&s, P1, &CREMATE, at(shock));
    assert!(!s.is_creature(triad));
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    assert!(s.is_creature(triad), "eight cards again");
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
}

/// The Warring Triad's own cost puts the eighth card there: it's a creature,
/// with its counters still on it.
#[test]
fn the_warring_triad_wakes_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WARRING_TRIAD])
        .counters(P0, &THE_WARRING_TRIAD, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &[SHOCK; 7])
        .library(P0, &[FOREST])
        .build();
    let triad = bf(&s, P0, &THE_WARRING_TRIAD);
    assert!(!s.is_creature(triad));
    let you = vec![Target::Player(P0)];
    let s = use_ability(&s, P0, &THE_WARRING_TRIAD, "Mill a card", you).unwrap();
    assert!(s.is_creature(triad));
    assert_eq!(pt(&s, triad), (6, 6));
}

/// The Warring Triad: "{T}, Mill a card: Target player adds one mana of any
/// color." Not a mana ability: it uses the stack. That player chooses the
/// color.
#[test]
fn the_warring_triad_adds_mana_for_a_target_player() {
    for player in [P0, P1] {
        let s = Scenario::new()
            .battlefield(P0, &[THE_WARRING_TRIAD])
            .library(P0, &[FOREST, FOREST])
            .build();
        let triad = bf(&s, P0, &THE_WARRING_TRIAD);
        let s = use_ability(
            &s,
            P0,
            &THE_WARRING_TRIAD,
            "Mill a card",
            vec![Target::Player(player)],
        )
        .unwrap();
        assert_eq!(s.stack.len(), 1);
        assert!(s.object(triad).unwrap().tapped);
        assert!(s.find_in_graveyard(P0, &FOREST).is_some());
        let s = resolve_top(&s);
        assert_eq!(s.pending.as_ref().unwrap().player(), player);
        let s = option(&s, player, 1);
        assert_eq!(s.player(player).mana_pool.total(), 1);
        let other = if player == P0 { P1 } else { P0 };
        assert_eq!(s.player(other).mana_pool.total(), 0);
    }
    // With no card to mill, the cost can't be paid.
    let s = Scenario::new()
        .battlefield(P0, &[THE_WARRING_TRIAD])
        .build();
    let you = vec![Target::Player(P0)];
    assert!(use_ability(&s, P0, &THE_WARRING_TRIAD, "Mill a card", you).is_err());
}

/// Wrecking Ball Arm: "Equipped creature has base power and toughness 7/7 and
/// can't be blocked by creatures with power 2 or less." Counters and other
/// changes still apply (the ruling).
#[test]
fn wrecking_ball_arm_makes_a_seven_seven() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORNITHOPTER])
        .counters(P0, &ORNITHOPTER, CounterKind::PlusOnePlusOne, 1)
        .attached(P0, &WRECKING_BALL_ARM, P0, &ORNITHOPTER)
        .battlefield(P1, &[STORM_CROW, SERRA_ANGEL])
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER);
    assert_eq!(pt(&s, thopter), (8, 8));
    let s = to_declare_blockers(&attack(&s, P0, &[thopter], P1));
    let crow = bf(&s, P1, &STORM_CROW);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(try_declare_blocks(&s, P1, &[(crow, thopter)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, thopter)]).is_ok());
}

/// Wrecking Ball Arm: "Equip legendary creature {3}. Equip {7}."
#[test]
fn wrecking_ball_arm_is_cheaper_for_a_legendary_creature() {
    let equips = |to: &OracleId, mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[WRECKING_BALL_ARM, BEAR_CUB, ISAMARU_HOUND_OF_KONDA])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let arm = bf(&s, P0, &WRECKING_BALL_ARM);
        let target = bf(&s, P0, to);
        (0..s.abilities_of(arm).len()).any(|i| {
            activate(&s, P0, arm, i, at(target), Payment::from_pool())
                .is_ok_and(|s| pt(&resolve_top(&s), target) == (7, 7))
        })
    };
    assert!(equips(&ISAMARU_HOUND_OF_KONDA, 3));
    assert!(!equips(&ISAMARU_HOUND_OF_KONDA, 2));
    assert!(!equips(&BEAR_CUB, 6));
    assert!(equips(&BEAR_CUB, 7));
}

/// The Warring Triad without its abilities still isn't a creature with fewer
/// than eight cards in your graveyard (rule 613.6, the ruling).
#[test]
fn the_warring_triad_without_abilities_still_sleeps() {
    let s = plenty(
        rich_scenario()
            .battlefield(P0, &[THE_WARRING_TRIAD])
            .graveyard(P0, &[SHOCK; 8])
            .hand(P1, &[TURN_TO_FROG, CREMATE])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
        P1,
    )
    .build();
    let triad = bf(&s, P0, &THE_WARRING_TRIAD);
    let s = play(&act(&s, GameAction::pass(P0)), P1, &TURN_TO_FROG, at(triad));
    assert_eq!(pt(&s, triad), (1, 1));
    assert!(!s.has_keyword(triad, Keyword::Flying));
    let s = act(&s, GameAction::pass(P0));
    let shock = s.player(P0).graveyard[0];
    let s = play(&s, P1, &CREMATE, at(shock));
    assert_eq!(s.player(P0).graveyard.len(), 7);
    assert!(!s.is_creature(triad));
}

/// Conformer Shuriken: a power below zero is used as it is in the comparison
/// and the difference (rule 107.1b).
#[test]
fn conformer_shuriken_counts_a_negative_power() {
    let weaken = CardDefinition::instant(OracleId::new("test-weaken"), "Test Weaken", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::pump(Objects::Target(0), -3, 0),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CONFORMER_SHURIKEN, P0, &BEAR_CUB)
        .card_in_hand(P0, weaken)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = choose_targets(&s, P0, at(bf(&s, P1, &SAVANNAH_LIONS)));
    let weaken = s.find_in_hand_named(P0, "Test Weaken").unwrap();
    let s = cast_from(&s, P0, weaken, at(bear), Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!((plus_ones(&s, bear), pt(&s, bear)), (3, (2, 5)));
}
