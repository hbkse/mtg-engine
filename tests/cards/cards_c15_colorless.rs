//! Behaviour tests for the colorless Commander 2015 (C15) cards, each
//! checked against its Oracle text and its rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const RED: usize = 3;
const BLUE: usize = 1;

/// P0 with a Seal of the Guildpact for these two colors (indices into
/// WUBRG), `hand` and this pool.
fn sealed(first: usize, second: usize, hand: &OracleId, pool: &str) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SEAL_OF_THE_GUILDPACT, hand.clone()])
        .battlefield(P0, &[SOL_RING, THRAN_DYNAMO])
        .battlefield(P1, &[HILL_GIANT]);
    let s = pool_for(s, P0, pool).build();
    let rocks = [bf(&s, P0, &SOL_RING), bf(&s, P0, &THRAN_DYNAMO)];
    let s = play_paying(&s, &SEAL_OF_THE_GUILDPACT, Payment::tap(&rocks));
    option(&option(&s, P0, first), P0, second)
}

fn play_paying(s: &GameState, card: &OracleId, payment: Payment) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], payment))
}

fn cast_for_x(s: &GameState, card: &OracleId, x: u32) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Ruling: "you've chosen red and green, you could choose 5 as the value of
/// X and pay {3}{R}{G} to cast the spell."
#[test]
fn seal_of_the_guildpact_takes_off_one_for_each_chosen_color() {
    let s = sealed(RED, GREEN, &SAVAGE_TWISTER, "{3}{R}{G}");
    assert!(cast_for_x(&s, &SAVAGE_TWISTER, 6).is_err());
    cast_for_x(&s, &SAVAGE_TWISTER, 5).unwrap();
    // Only one of its colors chosen: {1} less.
    let s = sealed(RED, BLUE, &SAVAGE_TWISTER, "{3}{R}{G}");
    assert!(cast_for_x(&s, &SAVAGE_TWISTER, 5).is_err());
    cast_for_x(&s, &SAVAGE_TWISTER, 4).unwrap();
}

/// "The cost reduction can't reduce the amount of colored mana", and a spell
/// of neither color costs the same.
#[test]
fn seal_of_the_guildpact_reduces_only_generic_mana() {
    let s = sealed(RED, GREEN, &LIGHTNING_BOLT, "{1}");
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = sealed(RED, GREEN, &SERRA_ANGEL, "{2}{W}{W}");
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()).is_err());
    let s = sealed(0, GREEN, &SERRA_ANGEL, "{2}{W}{W}");
    cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
}

/// Rulings: "You must choose two different colors"; "The cost reduction can
/// apply to alternative costs such as evoke costs."
#[test]
fn seal_of_the_guildpact_wants_two_colors_and_reduces_evoke() {
    let s = Scenario::new()
        .hand(P0, &[SEAL_OF_THE_GUILDPACT])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = option(
        &play_paying(&s, &SEAL_OF_THE_GUILDPACT, Payment::from_pool()),
        P0,
        RED,
    );
    let again = GameAction::ChooseOption {
        player: P0,
        option: RED,
    };
    assert!(apply(&s, again, &ApplyFlags::NONE).is_err());

    // Mulldrifter: evoke {2}{U}.
    let evoke = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    };
    let s = sealed(BLUE, RED, &MULLDRIFTER, "{1}{U}");
    cast(&s, P0, &MULLDRIFTER, vec![], evoke);
}

#[test]
fn thought_vessel_taps_for_colorless_and_lifts_the_hand_limit() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHT_VESSEL])
        .hand(P0, &[ISLAND; 9])
        .hand(P1, &[ISLAND; 9])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let vessel = bf(&s, P0, &THOUGHT_VESSEL);
    let tapped = activate(&s, P0, vessel, 1, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), 1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.player(P0).hand.len(), 9);
}

/// P0, with `mine` other cards in hand, casts Sandstone Oracle facing
/// `theirs` cards; the hand after its trigger.
fn after_the_oracle(mine: usize, theirs: usize, extra: &[OracleId]) -> usize {
    let s = Scenario::new()
        .battlefield(P0, extra)
        .hand(P0, &[SANDSTONE_ORACLE])
        .unknown_hand(P0, mine)
        .unknown_hand(P1, theirs)
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = play(&s, P0, &SANDSTONE_ORACLE, vec![]);
    resolve_stack(&s).player(P0).hand.len()
}

#[test]
fn sandstone_oracle_draws_the_difference() {
    assert_eq!(after_the_oracle(2, 5, &[]), 5);
    assert_eq!(after_the_oracle(3, 3, &[]), 3);
    assert_eq!(after_the_oracle(4, 1, &[]), 4);
    // Ruling: with Thought Reflection, two in hand against five draws six.
    assert_eq!(after_the_oracle(2, 5, &[THOUGHT_REFLECTION]), 8);
}

/// Ruling: the Germ deals 1 to a player with 10 life, then they lose 5,
/// "leaving the player at 4".
#[test]
fn scytheclaw_halves_the_life_left_after_the_damage() {
    let s = Scenario::new()
        .hand(P0, &[SCYTHECLAW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .life(P1, 10)
        .mana(P0, ManaType::Colorless, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &SCYTHECLAW, vec![]));
    let germ = s
        .find_on_battlefield_named(P0, "Phyrexian Germ Token")
        .expect("the Germ");
    assert_eq!(pt(&s, germ), (1, 1));
    // The Germ is summoning sick: it attacks on P0's next turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = hit_unblocked(&s, germ);
    assert_eq!(s.player(P1).life, 9);
    assert_eq!(resolve_stack(&s).player(P1).life, 4);
}

/// Equip {3}: once the Germ isn't equipped, it dies.
#[test]
fn scytheclaw_moves_to_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[SCYTHECLAW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .life(P1, 7)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let s = resolve_stack(&play(&s, P0, &SCYTHECLAW, vec![]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(&s, P0, &SCYTHECLAW, "Equip", vec![Target::Object(bears)]).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(s.permanents_controlled_by(P0).len(), 2, "no Germ");
    let s = resolve_stack(&hit_unblocked(&s, bears));
    // 7 - 3 = 4, half of which is 2.
    assert_eq!(s.player(P1).life, 2);
}

/// Ruling: "If your commander isn't in the command zone (or you're not
/// playing Commander) ... nothing happens."
#[test]
fn command_beacon_taps_for_colorless_or_is_sacrificed_for_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[COMMAND_BEACON])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ISLAND])
        .build();
    let beacon = bf(&s, P0, &COMMAND_BEACON);
    let tapped = activate(&s, P0, beacon, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), 1);
    let s = use_ability(&s, P0, &COMMAND_BEACON, "Sacrifice this land", vec![]).unwrap();
    assert!(s.find_in_graveyard(P0, &COMMAND_BEACON).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// The equipped creature has myriad, which (a ruling) makes no tokens when
/// "the defending player is your only opponent".
#[test]
fn blade_of_selves_gives_myriad_to_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADE_OF_SELVES, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let to_bears = vec![Target::Object(bears)];
    let s = use_ability(&s, P0, &BLADE_OF_SELVES, "Equip", to_bears).unwrap();
    let s = to_declare_attackers(&resolve_top(&s));
    let without = attack(&s, P0, &[giant], P1);
    assert!(without.stack.is_empty());
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.battlefield.len(), 3);
}

/// Command Beacon: were every card a commander, one of yours in the command
/// zone, of your choice (the ruling).
#[test]
fn command_beacon_takes_a_commander_from_the_command_zone() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&COMMAND_BEACON))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .command_zone(P0, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let s = use_ability(&s, P0, &COMMAND_BEACON, "Sacrifice this land", vec![]).unwrap();
    let s = resolve_top(&s);
    let angel = s
        .command
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!((s.player(P0).hand.len(), s.command.len()), (1, 1));
}
