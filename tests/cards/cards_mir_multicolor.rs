//! Mirage (MIR): multicolored cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().phased_out.is_some()
}

/// Turn `turn`'s upkeep, with its triggers on the stack.
fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
}

/// Paying 1 life keeps a permanent in through its controller's untap step.
#[test]
fn spatial_binding_stops_phasing_until_your_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[SPATIAL_BINDING, SANDBAR_CROCODILE])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let id = s.find_on_battlefield(P0, &SANDBAR_CROCODILE).unwrap();
    let binding = s.find_on_battlefield(P0, &SPATIAL_BINDING).unwrap();
    let life = s.player(P0).life;
    let s = resolve_stack(
        &activate(
            &s,
            P0,
            binding,
            0,
            vec![Target::Object(id)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, life - 1);
    let s = upkeep_of(&s, 3);
    assert!(!phased_out(&s, id));
    let s = upkeep_of(&s, 5);
    assert!(phased_out(&s, id), "it ended at the upkeep");
}

/// Unpaid it phases out, then phases in with a counter, again and again.
#[test]
fn warping_wurm_grows_as_it_phases_in() {
    let s = Scenario::new()
        .battlefield(P0, &[WARPING_WURM])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let id = s.find_on_battlefield(P0, &WARPING_WURM).unwrap();
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, id));
    let s = upkeep_of(&s, 5);
    assert_eq!(s.stack.len(), 2, "phasing in and the upkeep");
    // Paid, it stays and gets its counter.
    let mut paid = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .add_to(&s);
    while !paid.stack.is_empty() || paid.pending.is_some() {
        paid = if paid.pending.is_some() {
            pay(&paid, P0, Some(Payment::from_pool()))
        } else {
            resolve_top(&paid)
        };
    }
    assert!(!phased_out(&paid, id));
    assert_eq!(paid.power(id), Some(2));
    let mut s = s;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            pay(&s, P0, None)
        } else {
            resolve_top(&s)
        };
    }
    assert!(phased_out(&s, id));
}

/// Phyrexian Purge: 3 life for each target, paid as it's cast; with too
/// little life for them it can't be.
#[test]
fn phyrexian_purge_costs_three_life_a_target() {
    let s = pool_for(Scenario::new(), P0, "{2}{B}{R}")
        .life(P0, 7)
        .hand(P0, &[PHYREXIAN_PURGE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, AIR_ELEMENTAL])
        .build();
    let all: Vec<Target> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .map(Target::Object)
        .collect();
    let go = |n: usize| {
        try_cast(
            &s,
            P0,
            &PHYREXIAN_PURGE,
            all[..n].to_vec(),
            Payment::from_pool(),
        )
    };
    assert_eq!(go(0).unwrap().player(P0).life, 7);
    assert!(go(3).is_err());
    let s = go(2).unwrap();
    assert_eq!(s.player(P0).life, 1);
    assert_eq!(resolve_top(&s).permanents_controlled_by(P1).len(), 1);
}

/// Reflect Damage: the chosen source's damage goes to its controller.
#[test]
fn reflect_damage_sends_a_bolt_back() {
    let s = pool_for(Scenario::new(), P0, "{3}{R}{W}")
        .hand(P0, &[REFLECT_DAMAGE])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &REFLECT_DAMAGE, vec![], Payment::from_pool()));
    let s = resolve_stack(&choose(&s, P0, vec![shock]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// Purgatory: your nontoken creatures are exiled as they die, and {4} and 2
/// life at your upkeep returns one.
#[test]
fn purgatory_sells_creatures_back() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .battlefield(
            P0,
            &[PURGATORY, GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P1, &[PYROCLASM])
        .mana(P1, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let plains = s.permanents_controlled_by(P0)[2..].to_vec();
    let s = resolve_stack(&cast(&s, P1, &PYROCLASM, vec![], Payment::from_pool()));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(exiled_owned_by(&s, P1).is_empty());
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    let back = pay(&s, P0, Some(Payment::tap(&plains)));
    assert_eq!(back.player(P0).life, 18);
    assert!(back.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let not = pay(&s, P0, None);
    assert_eq!(
        (not.player(P0).life, exiled_owned_by(&not, P0).len()),
        (20, 1)
    );
}

/// Malignant Growth: a card and a damage for each growth counter in the
/// opponent's draw step.
#[test]
fn malignant_growth_feeds_and_hurts() {
    let s = Scenario::new()
        .battlefield(P0, &[MALIGNANT_GROWTH])
        .counters(
            P0,
            &MALIGNANT_GROWTH,
            CounterKind::Named("growth".into()),
            2,
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    let s = resolve_stack(&s);
    assert_eq!((s.player(P1).hand.len(), s.player(P1).life), (3, 18));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Emberwilde Djinn: at each upkeep that player may pay {R}{R} or 2 life to
/// take it.
#[test]
fn emberwilde_djinn_goes_to_whoever_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBERWILDE_DJINN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let djinn = s.find_on_battlefield(P0, &EMBERWILDE_DJINN).unwrap();
    let s = resolve_top(&upkeep_of(&s, 2));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = option(&s, P1, 1);
    let s = if s.pending.is_some() {
        pay(&s, P1, Some(Payment::default()))
    } else {
        s
    };
    assert_eq!(s.object(djinn).unwrap().controller, P1);
    assert_eq!(s.player(P1).life, 18);
}

/// Circle of Despair: a sacrificed creature stops one source's next damage
/// to a target.
#[test]
fn circle_of_despair_prevents_one_sources_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CIRCLE_OF_DESPAIR, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let circle = s.find_on_battlefield(P0, &CIRCLE_OF_DESPAIR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = |s: &GameState| {
        cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
    };
    let s = bolt(&bolt(&s));
    let first = spell_at(&s, 1);
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = act(&s, GameAction::pass(P1));
    let s = activate(&s, P0, circle, 0, vec![Target::Player(P0)], payment).unwrap();
    let s = resolve_stack(&choose(&resolve_top(&s), P0, vec![first]));
    assert_eq!(s.player(P0).life, 17);
}

/// Discordant Spirit: at the end of the opponent's turn a counter for each
/// damage you were dealt, all gone at the end of yours.
#[test]
fn discordant_spirit_remembers_damage_for_a_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .battlefield(P0, &[DISCORDANT_SPIRIT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let spirit = s.find_on_battlefield(P0, &DISCORDANT_SPIRIT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = upkeep_of(&s, 3);
    assert_eq!(s.power(spirit), Some(5));
    let s = upkeep_of(&s, 4);
    assert_eq!(s.power(spirit), Some(2));
}

/// Asmira: a counter at each end step for each creature put into your
/// graveyard that turn, tokens you own included.
#[test]
fn asmira_avenges_your_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[ASMIRA_HOLY_AVENGER, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let asmira = s.find_on_battlefield(P0, &ASMIRA_HOLY_AVENGER).unwrap();
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(resolve_top(&s).power(asmira), Some(4));
}

/// Sealed Fate: one of the opponent's top X cards is exiled, the others go
/// back in the order you choose.
#[test]
fn sealed_fate_exiles_one_and_orders_the_rest() {
    let s = pool_for(Scenario::new(), P0, "{3}{U}{B}")
        .hand(P0, &[SEALED_FATE])
        .library(P1, &[FOREST, SHOCK, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let top = s.player(P1).library.clone();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SEALED_FATE,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![top[1]]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let s = choose(&s, P0, vec![top[2], top[0]]);
    let left: Vec<_> = s.player(P1).library.clone();
    assert_eq!(left, [top[2], top[0], top[3]]);
}
