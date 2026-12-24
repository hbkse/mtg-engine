//! Behaviour tests for the white Modern Horizons 2 (MH2) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn pool() -> Payment {
    Payment::from_pool()
}

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Both players have plenty of mana now and cards to draw.
fn ready(scenario: Scenario) -> Scenario {
    plenty(plenty(scenario, P0), P1)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
}

/// More mana for both players at this point of the game.
fn refill(s: &GameState) -> GameState {
    plenty(plenty(Scenario::new(), P0), P1).add_to(s)
}

fn cast_targeting(s: &GameState, p: PlayerId, card: &OracleId, target: ObjectId) -> GameState {
    cast(s, p, card, obj(target), pool())
}

fn play_targeting(s: &GameState, p: PlayerId, card: &OracleId, target: ObjectId) -> GameState {
    resolve_top(&cast_targeting(s, p, card, target))
}

fn main_phase_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    })
}

fn is_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.phased_out.is_some())
}

/// "{0}: You gain `n` life."
fn life_giver(n: i32) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-life-giver"), "Life Giver", "{0}").with_ability(
        Ability::activated(vec![], vec![], Effect::gain_life(n)).with_text("You gain life."),
    )
}

fn gain(s: &GameState) -> GameState {
    let giver = s.find_on_battlefield_named(P0, "Life Giver").unwrap();
    resolve_top(&activate(s, P0, giver, 0, vec![], Payment::default()).unwrap())
}

fn targets_refused(s: &GameState, p: PlayerId, target: ObjectId) -> bool {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    let answer = GameAction::ChooseTargets {
        player: p,
        targets: obj(target),
    };
    apply(s, answer, &ApplyFlags::NONE).is_err()
}

#[test]
fn abiding_grace_gains_life_or_returns_a_one_drop() {
    let s = ready(Scenario::new())
        .battlefield(P0, &[ABIDING_GRACE])
        .graveyard(P0, &[SOUL_WARDEN, BEAR_CUB, HANGARBACK_WALKER])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    assert_eq!((s.turn.number, s.turn.step), (1, Step::End));
    let life = resolve_top(&option(&s, P0, 0));
    assert_eq!(life.player(P0).life, 21);
    let s = option(&s, P0, 1);
    // Only mana value 1 (X is 0 in a graveyard), and only yours.
    for (p, card) in [
        (P0, BEAR_CUB),
        (P0, HANGARBACK_WALKER),
        (P1, LLANOWAR_ELVES),
    ] {
        let id = s.find_in_graveyard(p, &card).unwrap();
        assert!(targets_refused(&s, P0, id), "{card}");
    }
    let warden = s.find_in_graveyard(P0, &SOUL_WARDEN).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, obj(warden)));
    assert!(s.find_on_battlefield(P0, &SOUL_WARDEN).is_some());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn arcbound_creatures_enter_with_counters_and_pass_them_on() {
    for (card, n, size) in [
        (ARCBOUND_JAVELINEER, 1, (1, 2)),
        (ARCBOUND_MOUSER, 1, (1, 1)),
        (ARCBOUND_PROTOTYPE, 2, (2, 2)),
    ] {
        let s = ready(Scenario::new())
            .hand(P0, &[card.clone(), LIGHTNING_BOLT])
            .battlefield(P0, &[ORNITHOPTER, BEAR_CUB])
            .build();
        let s = play(&s, P0, &card, vec![]);
        let it = bf(&s, P0, &card);
        assert_eq!((counters(&s, it), pt(&s, it)), (n, size), "{card}");
        assert_eq!(
            s.has_keyword(it, Keyword::Lifelink),
            card == ARCBOUND_MOUSER
        );
        let s = play_targeting(&s, P0, &LIGHTNING_BOLT, it);
        let thopter = bf(&s, P0, &ORNITHOPTER);
        let s = if s.pending.is_some() {
            assert!(targets_refused(&s, P0, bf(&s, P0, &BEAR_CUB)));
            choose_targets(&s, P0, obj(thopter))
        } else {
            s
        };
        let s = resolve_top(&s);
        assert_eq!(counters(&option(&s, P0, 1), thopter), n, "{card}");
        assert_eq!(counters(&option(&s, P0, 0), thopter), 0, "you may");
    }
}

#[test]
fn arcbound_javelineer_throws_its_counters_at_an_attacker() {
    let s = ready(Scenario::new())
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARCBOUND_JAVELINEER])
        .counters(P0, &ARCBOUND_JAVELINEER, CounterKind::PlusOnePlusOne, 3)
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .build();
    let (javelineer, giant) = (bf(&s, P0, &ARCBOUND_JAVELINEER), bf(&s, P1, &HILL_GIANT));
    let s = act(&attack(&s, P1, &[giant], P0), GameAction::pass(P1));
    let i = ability_index(&s, javelineer, "Remove X");
    let throw = |target, x| activate_x(&s, P0, javelineer, i, obj(target), pool(), x);
    assert!(throw(bf(&s, P1, &BEAR_CUB), 1).is_err(), "not in combat");
    assert!(throw(giant, 4).is_err(), "only three counters");
    let thrown = throw(giant, 2).unwrap();
    assert_eq!(counters(&thrown, javelineer), 1, "a cost");
    assert!(thrown.object(javelineer).unwrap().tapped);
    let hit = resolve_top(&thrown);
    assert_eq!(hit.object(giant).unwrap().damage, 2);
    assert!(
        resolve_top(&throw(giant, 3).unwrap())
            .find_in_graveyard(P1, &HILL_GIANT)
            .is_some()
    );
}

#[test]
fn barbed_spike_arrives_on_a_thopter_and_can_move() {
    let s = ready(Scenario::new())
        .hand(P0, &[BARBED_SPIKE])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = resolve_stack(&play(&s, P0, &BARBED_SPIKE, vec![]));
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    let spike = bf(&s, P0, &BARBED_SPIKE);
    assert_eq!(s.object(spike).unwrap().attached_to, Some(thopter));
    assert_eq!(pt(&s, thopter), (2, 1));
    assert!(s.has_keyword(thopter, Keyword::Flying));
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&use_ability(&s, P0, &BARBED_SPIKE, "Equip", obj(bear)).unwrap());
    assert_eq!((pt(&s, thopter), pt(&s, bear)), ((1, 1), (3, 2)));
}

/// The token is still created if the Equipment is destroyed in response.
#[test]
fn barbed_spike_destroyed_in_response_still_makes_the_thopter() {
    let s = ready(Scenario::new())
        .hand(P0, &[BARBED_SPIKE, DISENCHANT])
        .build();
    let s = play(&s, P0, &BARBED_SPIKE, vec![]);
    let s = play_targeting(&s, P0, &DISENCHANT, bf(&s, P0, &BARBED_SPIKE));
    let s = resolve_stack(&s);
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    assert_eq!(pt(&s, thopter), (1, 1));
    assert!(s.find_in_graveyard(P0, &BARBED_SPIKE).is_some());
}

#[test]
fn blacksmiths_skill_protects_any_permanent_and_grows_artifact_creatures() {
    let s = ready(Scenario::new())
        .hand(P0, &[BLACKSMITHS_SKILL])
        .hand(P1, &[MURDER])
        .battlefield(P0, &[ORNITHOPTER, BEAR_CUB, SOL_RING, PLAINS])
        .build();
    for (card, size) in [
        (ORNITHOPTER, Some((2, 4))),
        (BEAR_CUB, Some((2, 2))),
        (SOL_RING, None),
        (PLAINS, None),
    ] {
        let it = bf(&s, P0, &card);
        let c = play_targeting(&s, P0, &BLACKSMITHS_SKILL, it);
        assert!(c.has_keyword(it, Keyword::Hexproof), "{card}");
        assert!(c.has_keyword(it, Keyword::Indestructible), "{card}");
        assert_eq!(c.power(it).zip(c.toughness(it)), size, "{card}");
    }
    let bear = bf(&s, P0, &BEAR_CUB);
    let c = play_targeting(&s, P0, &BLACKSMITHS_SKILL, bear);
    let c = act(&c, GameAction::pass(P0));
    assert!(try_cast(&c, P1, &MURDER, obj(bear), pool()).is_err());
    let c = main_phase_of(&c, 2);
    assert!(!c.has_keyword(bear, Keyword::Hexproof));
}

#[test]
fn blossoming_calm_protects_you_until_your_next_turn_and_rebounds() {
    let s = ready(Scenario::new())
        .hand(P0, &[BLOSSOMING_CALM])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let bolt = |s: &GameState, at| {
        let s = refill(s);
        try_cast(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(at)], pool())
    };
    let s = play(&s, P0, &BLOSSOMING_CALM, vec![]);
    assert_eq!(s.player(P0).life, 22);
    exiled(&s, &BLOSSOMING_CALM);
    let s = main_phase_of(&s, 2);
    assert!(bolt(&s, P0).is_err());
    assert!(bolt(&s, P1).is_ok());

    // Your next turn: the hexproof is over before the rebound resolves.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert!(bolt(&act(&s, GameAction::pass(P0)), P0).is_ok());
    let s = advance_until(&s, |s| s.pending.is_some());
    let card = exiled(&s, &BLOSSOMING_CALM);
    let again = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(again.player(P0).life, 24);
    assert!(again.find_in_graveyard(P0, &BLOSSOMING_CALM).is_some());
    assert!(bolt(&act(&again, GameAction::pass(P0)), P0).is_err());
    assert!(bolt(&main_phase_of(&again, 4), P0).is_err());

    // Declined, it stays in exile, and you've no hexproof.
    let no = option(&s, P0, 0);
    exiled(&no, &BLOSSOMING_CALM);
    assert_eq!(no.player(P0).life, 22);
    assert!(bolt(&act(&no, GameAction::pass(P0)), P0).is_ok());
}

#[test]
fn break_ties_has_three_modes_and_reinforces() {
    let s = ready(Scenario::new())
        .hand(P0, &[BREAK_TIES])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let (ring, anthem) = (bf(&s, P1, &SOL_RING), bf(&s, P1, &GLORIOUS_ANTHEM));
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let mode = |m, t| resolve_top(&cast_mode(&s, P0, &BREAK_TIES, obj(t), pool(), Some(m)));
    assert!(mode(0, ring).find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(
        mode(1, anthem)
            .find_in_graveyard(P1, &GLORIOUS_ANTHEM)
            .is_some()
    );
    exiled(&mode(2, giant), &HILL_GIANT);
    let card = s.find_in_hand(P0, &BREAK_TIES).unwrap();
    let wrong = GameAction::cast(P0, card)
        .targets(obj(anthem))
        .payment(pool())
        .mode(0)
        .build();
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());

    let i = ability_index(&s, card, "Reinforce");
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = activate(&s, P0, card, i, obj(bear), pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &BREAK_TIES).is_some(), "a cost");
    assert_eq!(counters(&resolve_top(&s), bear), 1);
}

#[test]
fn caprichrome_devours_artifacts_only() {
    let s = ready(Scenario::new())
        .active_player(P1)
        .hand(P0, &[CAPRICHROME])
        .battlefield(P0, &[ORNITHOPTER, SOL_RING, BEAR_CUB])
        .battlefield(P1, &[DARKSTEEL_MYR])
        .build();
    // Flash: on the opponent's turn.
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &CAPRICHROME, vec![]);
    let Some(Decision::EnterSacrificing {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    let (ring, thopter) = (bf(&s, P0, &SOL_RING), bf(&s, P0, &ORNITHOPTER));
    assert_eq!(candidates.len(), 2);
    assert!(candidates.contains(&ring) && candidates.contains(&thopter));
    let both = choose(&s, P0, vec![ring, thopter]);
    assert_eq!((counters(&both, object), pt(&both, object)), (2, (4, 4)));
    assert_eq!(both.player(P0).graveyard.len(), 2);
    let one = choose(&s, P0, vec![ring]);
    assert_eq!(pt(&one, object), (3, 3));
    let none = choose(&s, P0, vec![]);
    assert_eq!(pt(&none, object), (2, 2));
    assert!(none.player(P0).graveyard.is_empty());
    assert!(none.has_keyword(object, Keyword::Vigilance));
}

/// Renown's counters exile a permanent, later ones another, and both come
/// back when the Constable leaves.
#[test]
fn constable_of_the_realm_exiles_with_each_batch_of_counters() {
    let s = ready(Scenario::new())
        .hand(P0, &[BREAK_TIES, UNSUMMON])
        .battlefield(P0, &[CONSTABLE_OF_THE_REALM])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, FOREST])
        .build();
    let constable = bf(&s, P0, &CONSTABLE_OF_THE_REALM);
    let s = refill(&hit_unblocked(&s, constable));
    let s = resolve_top(&s);
    assert!(is_renowned(&s, constable));
    assert_eq!(counters(&s, constable), 2);
    assert!(targets_refused(&s, P0, bf(&s, P1, &FOREST)), "a land");
    assert!(targets_refused(&s, P0, constable), "other");
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(none.exile.is_empty(), "up to one");
    let s = choose_targets(&s, P0, obj(bf(&s, P1, &HILL_GIANT)));

    // Gone before the trigger resolves: nothing is exiled.
    let gone = resolve_stack(&play_targeting(&s, P0, &UNSUMMON, constable));
    assert!(gone.find_on_battlefield(P1, &HILL_GIANT).is_some());

    let s = resolve_top(&s);
    exiled(&s, &HILL_GIANT);
    // One counter by any means triggers it again.
    let card = s.find_in_hand(P0, &BREAK_TIES).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let s = resolve_top(&activate(&s, P0, card, i, obj(constable), pool()).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, obj(bf(&s, P1, &SOL_RING))));
    exiled(&s, &SOL_RING);
    let s = play_targeting(&s, P0, &UNSUMMON, constable);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

#[test]
fn disciple_of_the_sun_returns_a_cheap_permanent_card() {
    let s = ready(Scenario::new())
        .hand(P0, &[DISCIPLE_OF_THE_SUN])
        .graveyard(P0, &[SOL_RING, PLAINS, LIGHTNING_BOLT, HILL_GIANT])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let s = play(&s, P0, &DISCIPLE_OF_THE_SUN, vec![]);
    let at = |p, c: &OracleId| s.find_in_graveyard(p, c).unwrap();
    assert!(targets_refused(&s, P0, at(P0, &LIGHTNING_BOLT)));
    assert!(targets_refused(&s, P0, at(P0, &HILL_GIANT)), "4");
    assert!(targets_refused(&s, P0, at(P1, &BEAR_CUB)));
    for card in [SOL_RING, PLAINS] {
        let c = resolve_top(&choose_targets(&s, P0, obj(at(P0, &card))));
        assert!(c.find_in_hand(P0, &card).is_some());
    }
}

/// P1's turn, P0's Esper Sentinel, and Shock on the stack with the trigger.
fn sentinel(more: Scenario) -> GameState {
    let s = ready(more)
        .active_player(P1)
        .battlefield(P0, &[ESPER_SENTINEL])
        .hand(P1, &[SHOCK, SHOCK, LIGHTNING_BOLT, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    // A creature spell isn't one.
    let s = cast(&s, P1, &BEAR_CUB, vec![], pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P1, &SHOCK, vec![Target::Player(P0)], pool());
    assert_eq!(s.stack.len(), 2);
    s
}

fn asked_to_pay(s: &GameState, generic: u32) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::PayCost { mana, .. },
            ..
        }) => {
            assert_eq!(*player, P1);
            assert_eq!(mana.mana_value(), generic);
        }
        other => panic!("expected a payment, got {other:?}"),
    }
}

#[test]
fn esper_sentinel_taxes_the_first_noncreature_spell() {
    let start = sentinel(Scenario::new());
    let hand = start.player(P0).hand.len();
    let s = resolve_top(&start);
    asked_to_pay(&s, 1);
    let paid = pay(&s, P1, Some(pool()));
    assert_eq!(paid.player(P0).hand.len(), hand);
    let unpaid = pay(&s, P1, None);
    assert_eq!(unpaid.player(P0).hand.len(), hand + 1);
    // Only the first each turn.
    let again = cast(
        &resolve_top(&unpaid),
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        pool(),
    );
    assert_eq!(again.stack.len(), 1);

    // Its power as the ability resolves.
    let grown = act(&start, GameAction::pass(P1));
    let grown = cast_targeting(&grown, P0, &GIANT_GROWTH, bf(&start, P0, &ESPER_SENTINEL));
    asked_to_pay(&resolve_top(&resolve_top(&grown)), 4);

    // Dead before that: the power it last had.
    let dead = cast_targeting(&start, P1, &LIGHTNING_BOLT, bf(&start, P0, &ESPER_SENTINEL));
    let dead = resolve_top(&dead);
    assert!(dead.find_in_graveyard(P0, &ESPER_SENTINEL).is_some());
    let dead = resolve_top(&dead);
    asked_to_pay(&dead, 1);
    assert_eq!(pay(&dead, P1, None).player(P0).hand.len(), hand + 1);
}

/// Negative power: X is 0, and the opponent may still decline to pay it.
#[test]
fn esper_sentinel_with_negative_power_asks_for_nothing() {
    let shrink = CardDefinition::enchantment(OracleId::new("test-shrink"), "Shrink", "{0}")
        .with_ability(Ability::anthem(ObjectFilter::creature(), -3, 0));
    let s = sentinel(Scenario::new().permanent(P1, shrink));
    assert_eq!(pt(&s, bf(&s, P0, &ESPER_SENTINEL)), (-2, 1));
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    asked_to_pay(&s, 0);
    let paid = pay(&s, P1, Some(Payment::default()));
    assert_eq!(paid.player(P0).hand.len(), hand);
    assert_eq!(pay(&s, P1, None).player(P0).hand.len(), hand + 1);
}

/// It isn't the first if one was cast before the Sentinel entered.
#[test]
fn esper_sentinel_counts_spells_cast_before_it() {
    let s = ready(Scenario::new())
        .hand(P0, &[ESPER_SENTINEL])
        .hand(P1, &[SHOCK, SHOCK])
        .build();
    let shock = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        cast(&s, P1, &SHOCK, vec![Target::Player(P0)], pool())
    };
    let s = cast(&s, P0, &ESPER_SENTINEL, vec![], pool());
    let s = resolve_stack(&shock(&s));
    bf(&s, P0, &ESPER_SENTINEL);
    let other = ready(Scenario::new()).hand(P0, &[OPT]).add_to(&s);
    let s = shock(&cast(&other, P0, &OPT, vec![], pool()));
    assert_eq!(s.stack.len(), 2, "no trigger");
}

#[test]
fn fairgrounds_patrol_makes_a_thopter_from_the_graveyard() {
    let build = |active| {
        ready(Scenario::new())
            .active_player(active)
            .graveyard(P0, &[FAIRGROUNDS_PATROL])
            .build()
    };
    let s = build(P0);
    let patrol = s.find_in_graveyard(P0, &FAIRGROUNDS_PATROL).unwrap();
    let i = ability_index(&s, patrol, "Thopter");
    let s = activate(&s, P0, patrol, i, vec![], pool()).unwrap();
    exiled(&s, &FAIRGROUNDS_PATROL);
    let s = resolve_top(&s);
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    assert_eq!(pt(&s, thopter), (1, 1));
    assert!(s.has_keyword(thopter, Keyword::Flying));

    let theirs = act(&build(P1), GameAction::pass(P1));
    let patrol = theirs.find_in_graveyard(P0, &FAIRGROUNDS_PATROL).unwrap();
    assert!(activate(&theirs, P0, patrol, i, vec![], pool()).is_err());
}

#[test]
fn glorious_enforcer_strikes_twice_while_you_are_ahead() {
    let build = |active, life| {
        let s = ready(Scenario::new())
            .active_player(active)
            .life(P0, life)
            .battlefield(P0, &[GLORIOUS_ENFORCER])
            .hand(P1, &[SHOCK])
            .build();
        advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat)
    };
    for active in [P0, P1] {
        assert!(build(active, 20).stack.is_empty(), "tied");
        let s = build(active, 21);
        let enforcer = bf(&s, P0, &GLORIOUS_ENFORCER);
        assert!(s.has_keyword(enforcer, Keyword::Lifelink));
        let on = resolve_top(&s);
        assert!(on.has_keyword(enforcer, Keyword::DoubleStrike));
        // Checked again as it resolves.
        let s = refill(&s);
        let s = if active == P0 {
            act(&s, GameAction::pass(P0))
        } else {
            s
        };
        let s = cast(&s, P1, &SHOCK, vec![Target::Player(P0)], pool());
        let s = resolve_stack(&s);
        assert!(!s.has_keyword(enforcer, Keyword::DoubleStrike));
    }
}

#[test]
fn guardian_kirin_grows_when_your_others_die() {
    let s = ready(Scenario::new())
        .hand(P0, &[SHOCK, SHOCK])
        .battlefield(P0, &[GUARDIAN_KIRIN, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let kirin = bf(&s, P0, &GUARDIAN_KIRIN);
    assert!(s.has_keyword(kirin, Keyword::Flying));
    let s = resolve_stack(&cast_targeting(&s, P0, &SHOCK, bf(&s, P1, &LLANOWAR_ELVES)));
    assert_eq!(counters(&s, kirin), 0);
    let s = resolve_stack(&cast_targeting(&s, P0, &SHOCK, bf(&s, P0, &BEAR_CUB)));
    assert_eq!(pt(&s, kirin), (3, 4));
}

#[test]
fn healers_flock_and_marble_gargoyle() {
    let s = ready(Scenario::new())
        .battlefield(P0, &[HEALERS_FLOCK, MARBLE_GARGOYLE])
        .build();
    let (flock, gargoyle) = (bf(&s, P0, &HEALERS_FLOCK), bf(&s, P0, &MARBLE_GARGOYLE));
    assert_eq!(pt(&s, flock), (3, 3));
    assert!(s.has_keyword(flock, Keyword::Flying) && s.has_keyword(flock, Keyword::Lifelink));
    assert!(s.has_keyword(gargoyle, Keyword::Flying));
    let s = resolve_top(&use_ability(&s, P0, &MARBLE_GARGOYLE, "{W}", vec![]).unwrap());
    let s = resolve_top(&use_ability(&s, P0, &MARBLE_GARGOYLE, "{W}", vec![]).unwrap());
    assert_eq!(pt(&s, gargoyle), (2, 4));
    assert_eq!(pt(&main_phase_of(&s, 2), gargoyle), (2, 2));
}

#[test]
fn knighted_myr_adapts_once_and_strikes_twice() {
    let s = ready(Scenario::new())
        .battlefield(P0, &[KNIGHTED_MYR])
        .build();
    let myr = bf(&s, P0, &KNIGHTED_MYR);
    let adapt =
        |s: &GameState| resolve_top(&use_ability(s, P0, &KNIGHTED_MYR, "Adapt", vec![]).unwrap());
    let s = adapt(&s);
    assert_eq!(counters(&s, myr), 1);
    assert!(!s.has_keyword(myr, Keyword::DoubleStrike));
    let s = resolve_top(&s);
    assert!(s.has_keyword(myr, Keyword::DoubleStrike));
    // It has a counter: nothing is put, so nothing triggers.
    let s = adapt(&s);
    assert_eq!(counters(&s, myr), 1);
    assert!(s.stack.is_empty());
    assert!(!main_phase_of(&s, 2).has_keyword(myr, Keyword::DoubleStrike));
}

#[test]
fn landscaper_colos_buries_a_card_or_finds_a_land() {
    let s = ready(Scenario::new())
        .hand(P0, &[LANDSCAPER_COLOS])
        .library(P0, &[PLAINS, BEAR_CUB])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let c = play(&s, P0, &LANDSCAPER_COLOS, vec![]);
    let mine = c.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let c = if c.pending.is_some() {
        assert!(targets_refused(&c, P0, mine));
        choose_targets(
            &c,
            P0,
            obj(c.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap()),
        )
    } else {
        c
    };
    let c = resolve_top(&c);
    assert_eq!(
        c.player(P1).library.last().copied(),
        find_in_library(&c, P1, &LIGHTNING_BOLT)
    );
    assert!(find_in_library(&c, P1, &LIGHTNING_BOLT).is_some());

    let c = resolve_top(&cycle(&s, P0, &LANDSCAPER_COLOS));
    assert!(c.find_in_graveyard(P0, &LANDSCAPER_COLOS).is_some());
    let bear = find_in_library(&c, P0, &BEAR_CUB).unwrap();
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    assert!(apply(&c, pick(bear), &ApplyFlags::NONE).is_err());
    let c = act(&c, pick(find_in_library(&c, P0, &PLAINS).unwrap()));
    assert!(c.find_in_hand(P0, &PLAINS).is_some());
}

#[test]
fn late_to_dinner_brings_a_creature_and_a_food() {
    let s = ready(Scenario::new())
        .hand(P0, &[LATE_TO_DINNER])
        .hand(P1, &[BREAK_TIES])
        .graveyard(P0, &[AIR_ELEMENTAL])
        .build();
    let dead = s.find_in_graveyard(P0, &AIR_ELEMENTAL).unwrap();
    let cast = cast_targeting(&s, P0, &LATE_TO_DINNER, dead);
    let s = resolve_top(&cast);
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_some());
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let i = ability_index(&s, food, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, food, i, vec![], pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);

    // An illegal target: no Food either.
    let s = act(&cast, GameAction::pass(P0));
    let s = cast_mode(&s, P1, &BREAK_TIES, obj(dead), pool(), Some(2));
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_none());
}

#[test]
fn lens_flare_costs_less_for_your_artifacts() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[LENS_FLARE])
        .battlefield(P0, &[ORNITHOPTER, SOL_RING, DARKSTEEL_MYR, PLAINS, PLAINS])
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB, SOL_RING])
        .build();
    let (elemental, bear) = (bf(&s, P1, &AIR_ELEMENTAL), bf(&s, P1, &BEAR_CUB));
    let s = act(&attack(&s, P1, &[elemental], P0), GameAction::pass(P1));
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let flare = |t, lands: &[ObjectId]| try_cast(&s, P0, &LENS_FLARE, obj(t), Payment::tap(lands));
    assert!(flare(bear, &plains).is_err(), "not in combat");
    assert!(flare(elemental, &plains[..1]).is_err());
    let s = resolve_top(&flare(elemental, &plains).unwrap());
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
}

#[test]
fn nykthos_paragon_puts_counters_once_each_turn() {
    let s = ready(Scenario::new())
        .battlefield(P0, &[NYKTHOS_PARAGON, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P0, life_giver(2))
        .build();
    let (paragon, bear) = (bf(&s, P0, &NYKTHOS_PARAGON), bf(&s, P0, &BEAR_CUB));
    // Declined: it can still trigger.
    let s = option(&resolve_top(&gain(&s)), P0, 0);
    assert_eq!(counters(&s, bear), 0);
    // Two of its triggers on the stack.
    let s = gain(&gain(&s));
    assert_eq!(s.stack.len(), 2);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!((counters(&s, paragon), counters(&s, bear)), (2, 2));
    assert_eq!(counters(&s, bf(&s, P1, &HILL_GIANT)), 0);
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "the other does nothing");
    assert_eq!(counters(&s, bear), 2);
    assert!(gain(&s).stack.is_empty(), "nor does it trigger again");
    // The next turn it does.
    let s = gain(&main_phase_of(&s, 3));
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(counters(&s, bear), 4);
}

#[test]
fn nykthos_paragons_each_do_it_once() {
    let s = ready(Scenario::new())
        .battlefield(P0, &[NYKTHOS_PARAGON, NYKTHOS_PARAGON, BEAR_CUB])
        .permanent(P0, life_giver(1))
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = gain(&s);
    assert_eq!(s.stack.len(), 2);
    let s = option(&resolve_top(&s), P0, 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(counters(&s, bear), 2);
}

fn time(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::time())
}

#[test]
fn out_of_time_holds_creatures_until_the_last_counter() {
    let s = ready(Scenario::new())
        .hand(P0, &[OUT_OF_TIME])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .attached(P0, &PACIFISM, P1, &HILL_GIANT)
        .build();
    let (bear, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let pacifism = bf(&s, P0, &PACIFISM);
    let s = resolve_stack(&play(&s, P0, &OUT_OF_TIME, vec![]));
    let time_out = bf(&s, P0, &OUT_OF_TIME);
    assert!(is_out(&s, bear) && is_out(&s, giant) && is_out(&s, pacifism));
    assert!(!s.object(bear).unwrap().tapped, "untapped first");
    assert_eq!(time(&s, time_out), 2, "one for each creature");
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());

    // Neither comes back in its controller's untap step.
    let s = main_phase_of(&s, 2);
    assert!(is_out(&s, giant));
    let s = main_phase_of(&s, 3);
    assert!(is_out(&s, bear));
    assert_eq!(time(&s, time_out), 1);
    let s = main_phase_of(&s, 5);
    assert!(s.find_in_graveyard(P0, &OUT_OF_TIME).is_some());
    assert!(!is_out(&s, bear) && !is_out(&s, giant) && !is_out(&s, pacifism));
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(giant));
}

/// No creatures: no counters, and it stays for good.
#[test]
fn out_of_time_with_no_creatures_stays() {
    let s = ready(Scenario::new()).hand(P0, &[OUT_OF_TIME]).build();
    let s = resolve_stack(&play(&s, P0, &OUT_OF_TIME, vec![]));
    let id = bf(&s, P0, &OUT_OF_TIME);
    assert_eq!(time(&s, id), 0);
    let s = main_phase_of(&s, 5);
    assert_eq!(bf(&s, P0, &OUT_OF_TIME), id);
}

/// Destroyed before its trigger resolves: creatures untap and stay.
#[test]
fn out_of_time_gone_in_response_only_untaps() {
    let s = ready(Scenario::new())
        .hand(P0, &[OUT_OF_TIME, DISENCHANT])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &OUT_OF_TIME, vec![]);
    let s = play_targeting(&s, P0, &DISENCHANT, bf(&s, P0, &OUT_OF_TIME));
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_stack(&s);
    assert!(!s.object(giant).unwrap().tapped);
    assert!(!is_out(&s, giant));
}

/// A creature that can't phase out untaps, and gives no counter.
#[test]
fn out_of_time_counts_only_what_phased_out() {
    let anchor = CardDefinition::creature(
        OracleId::new("test-anchor"),
        "Anchor",
        "{0}",
        &["Golem"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantPhaseOut,
    }));
    let s = ready(Scenario::new())
        .hand(P0, &[OUT_OF_TIME])
        .battlefield(P0, &[BEAR_CUB])
        .permanent_tapped(P1, anchor)
        .build();
    let anchor = s.find_on_battlefield_named(P1, "Anchor").unwrap();
    let s = resolve_stack(&play(&s, P0, &OUT_OF_TIME, vec![]));
    assert!(!is_out(&s, anchor));
    assert!(!s.object(anchor).unwrap().tapped);
    assert_eq!(time(&s, bf(&s, P0, &OUT_OF_TIME)), 1);
}

/// As a creature it phases out with the rest, for good.
#[test]
fn out_of_time_as_a_creature_phases_out_forever() {
    let s = ready(Scenario::new())
        .hand(P0, &[OUT_OF_TIME])
        .battlefield(P0, &[OPALESCENCE, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &OUT_OF_TIME, vec![]);
    let id = bf(&s, P0, &OUT_OF_TIME);
    let s = resolve_stack(&s);
    assert!(is_out(&s, id) && is_out(&s, bear));
    let s = main_phase_of(&s, 7);
    assert!(is_out(&s, id) && is_out(&s, bear));
}

#[test]
fn piercing_rays_exiles_a_tapped_creature_and_forecasts_a_tap() {
    let s = ready(Scenario::new().step(Step::Upkeep))
        .hand(P0, &[PIERCING_RAYS])
        .battlefield(P1, &[HILL_GIANT, LLANOWAR_ELVES])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let (giant, bear) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &BEAR_CUB));
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let card = s.find_in_hand(P0, &PIERCING_RAYS).unwrap();
    let i = ability_index(&s, card, "Forecast");
    let forecast = |s: &GameState, t| activate(s, P0, card, i, obj(t), pool());
    assert!(forecast(&s, bear).is_err(), "already tapped");
    assert!(forecast(&s, elves).is_ok());
    let s = resolve_top(&forecast(&s, giant).unwrap());
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.find_in_hand(P0, &PIERCING_RAYS).is_some());
    assert!(forecast(&s, elves).is_err(), "once each turn");
    let s = refill(&main_phase_of(&s, 1));
    let s = play_targeting(&s, P0, &PIERCING_RAYS, giant);
    exiled(&s, &HILL_GIANT);

    let s = ready(Scenario::new())
        .hand(P0, &[PIERCING_RAYS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_cast(&s, P0, &PIERCING_RAYS, obj(giant), pool()).is_err());
    let card = s.find_in_hand(P0, &PIERCING_RAYS).unwrap();
    assert!(
        activate(&s, P0, card, i, obj(giant), pool()).is_err(),
        "only during your upkeep"
    );
}

#[test]
fn prismatic_ending_counts_the_colors_spent() {
    use ManaType::*;
    let after = |mana: &[ManaType], x: u32, card: &OracleId| {
        let s = mana
            .iter()
            .fold(Scenario::new(), |s, m| s.mana(P0, *m, 1))
            .hand(P0, &[PRISMATIC_ENDING])
            .battlefield(P1, std::slice::from_ref(card))
            .build();
        let s = cast_x(&s, P0, &PRISMATIC_ENDING, obj(bf(&s, P1, card)), x, pool());
        let s = resolve_top(&s);
        s.find_on_battlefield(P1, card).is_none()
    };
    assert!(after(&[White], 0, &ORNITHOPTER));
    assert!(after(&[White], 0, &SOL_RING));
    assert!(!after(&[White], 0, &BEAR_CUB));
    assert!(after(&[White, Blue], 1, &BEAR_CUB));
    assert!(!after(&[White, White], 1, &BEAR_CUB), "colors, not mana");
    assert!(!after(&[White, Colorless], 1, &BEAR_CUB));
    assert!(after(&[White, Blue, Black, Red, Green], 4, &AIR_ELEMENTAL));
    assert!(!after(&[White, Blue, Black, Red], 3, &AIR_ELEMENTAL));

    let s = ready(Scenario::new())
        .hand(P0, &[PRISMATIC_ENDING])
        .battlefield(P1, &[FOREST])
        .build();
    let forest = bf(&s, P1, &FOREST);
    assert!(try_cast(&s, P0, &PRISMATIC_ENDING, obj(forest), pool()).is_err());
}

/// Free of mana (a copy, or cast for nothing), no colors were spent.
#[test]
fn prismatic_ending_cast_for_free_takes_only_mana_value_0() {
    for (card, taken) in [(ORNITHOPTER, true), (SOL_RING, false)] {
        let free_spells =
            CardDefinition::enchantment(OracleId::new("test-omniscience"), "Free Spells", "{0}")
                .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
                    spells: ObjectFilter::spell(),
                    ability: Box::new(Ability::alternative_cost(ManaCost::default())),
                }));
        let s = Scenario::new()
            .hand(P0, &[PRISMATIC_ENDING])
            .permanent(P0, free_spells)
            .battlefield(P1, std::slice::from_ref(&card))
            .build();
        let nothing = Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::default()
        };
        let target = bf(&s, P1, &card);
        let s = resolve_top(&cast(&s, P0, &PRISMATIC_ENDING, obj(target), nothing));
        assert_eq!(s.find_on_battlefield(P1, &card).is_none(), taken);
    }
}

#[test]
fn resurgent_belief_returns_every_enchantment_after_two_upkeeps() {
    let build = |creature: bool| {
        let s = ready(Scenario::new())
            .hand(P0, &[RESURGENT_BELIEF])
            .graveyard(P0, &[GLORIOUS_ANTHEM, HOLY_STRENGTH, BEAR_CUB])
            .graveyard(P1, &[LEVITATION]);
        if creature {
            s.battlefield(P1, &[HILL_GIANT]).build()
        } else {
            s.build()
        }
    };
    let resolved = |s: &GameState| {
        let card = s.find_in_hand(P0, &RESURGENT_BELIEF).unwrap();
        assert!(cast_from(s, P0, card, vec![], pool()).is_err());
        let s = act(s, GameAction::suspend(P0, card).payment(pool()).build());
        assert_eq!(time(&s, exiled(&s, &RESURGENT_BELIEF)), 2);
        let s = main_phase_of(&s, 3);
        assert_eq!(time(&s, exiled(&s, &RESURGENT_BELIEF)), 1);
        let s = advance_until(&s, |s| s.turn.number == 5 && s.pending.is_some());
        let card = exiled(&s, &RESURGENT_BELIEF);
        let declined = option(&s, P0, 0);
        exiled(&declined, &RESURGENT_BELIEF);
        resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap())
    };
    let s = resolved(&build(true));
    let giant = bf(&s, P1, &HILL_GIANT);
    // The Giant is the only creature, so the Aura goes on it. The two came
    // back together: their timestamps' order is asked.
    let anthem = bf(&s, P0, &GLORIOUS_ANTHEM);
    let s = choose(&s, P0, vec![bf(&s, P0, &HOLY_STRENGTH), anthem]);
    bf(&s, P0, &GLORIOUS_ANTHEM);
    let aura = bf(&s, P0, &HOLY_STRENGTH);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &LEVITATION).is_some());

    let s = resolved(&build(false));
    bf(&s, P0, &GLORIOUS_ANTHEM);
    assert!(s.find_in_graveyard(P0, &HOLY_STRENGTH).is_some());
}

#[test]
fn sanctifier_en_vec_exiles_black_and_red_cards_as_it_enters() {
    let s = ready(Scenario::new())
        .hand(P0, &[SANCTIFIER_EN_VEC, SHOCK, MURDER, DISENCHANT])
        .graveyard(P0, &[HILL_GIANT, BEAR_CUB, PLAINS])
        .graveyard(P1, &[HYPNOTIC_SPECTER, LIGHTNING_HELIX, SOL_RING])
        .battlefield(P1, &[HYPNOTIC_SPECTER, GRIZZLY_BEARS, LEVITATION])
        .build();
    let s = resolve_stack(&play(&s, P0, &SANCTIFIER_EN_VEC, vec![]));
    for card in [HILL_GIANT, HYPNOTIC_SPECTER, LIGHTNING_HELIX] {
        exiled(&s, &card);
    }
    assert_eq!(s.exile.len(), 3);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());

    let sanctifier = bf(&s, P0, &SANCTIFIER_EN_VEC);
    assert!(try_cast(&s, P0, &SHOCK, obj(sanctifier), pool()).is_err());
    assert!(try_cast(&s, P0, &MURDER, obj(sanctifier), pool()).is_err());
    // A red spell, and the green creature it kills.
    let c = play_targeting(&s, P0, &SHOCK, bf(&s, P1, &GRIZZLY_BEARS));
    exiled(&c, &SHOCK);
    assert!(c.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // A black permanent, and a white spell.
    let c = play_targeting(&c, P0, &MURDER, bf(&c, P1, &HYPNOTIC_SPECTER));
    exiled(&c, &MURDER);
    assert!(c.find_on_battlefield(P1, &HYPNOTIC_SPECTER).is_none());
    assert!(c.find_in_graveyard(P1, &HYPNOTIC_SPECTER).is_none());
    let c = play_targeting(&c, P0, &DISENCHANT, bf(&c, P1, &LEVITATION));
    assert!(c.find_in_graveyard(P0, &DISENCHANT).is_some());
    assert!(c.find_in_graveyard(P1, &LEVITATION).is_some());
}

/// P0's `spell` cast and resolved with their Sanctifier en-Vec, and P1's
/// black and green creatures, on the battlefield.
fn sanctifier_facing(spell: &OracleId) -> GameState {
    let s = ready(Scenario::new())
        .hand(P0, std::slice::from_ref(spell))
        .battlefield(P0, &[SANCTIFIER_EN_VEC])
        .battlefield(P1, &[HYPNOTIC_SPECTER, BEAR_CUB])
        .build();
    play(&s, P0, spell, vec![])
}

#[test]
fn sanctifier_en_vec_exiles_what_dies_with_it() {
    for spell in [DAY_OF_JUDGMENT, DAMNATION] {
        let s = sanctifier_facing(&spell);
        exiled(&s, &HYPNOTIC_SPECTER);
        assert!(s.find_in_graveyard(P0, &SANCTIFIER_EN_VEC).is_some());
        assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    }
    // Infest leaves it with 0 toughness: it dies only afterwards.
    let s = sanctifier_facing(&INFEST);
    assert!(s.find_in_graveyard(P0, &SANCTIFIER_EN_VEC).is_some());
    exiled(&s, &INFEST);
    exiled(&s, &HYPNOTIC_SPECTER);
}

/// It left as Damnation resolved, so Damnation isn't exiled (ruling).
#[test]
fn sanctifier_en_vec_doesnt_exile_the_spell_that_removed_it() {
    let s = sanctifier_facing(&DAMNATION);
    assert!(s.find_in_graveyard(P0, &DAMNATION).is_some());
}

/// The color it has where it is, not the card's color in the graveyard.
#[test]
fn sanctifier_en_vec_looks_at_the_color_in_the_zone_it_leaves() {
    // A Clone (blue) that's a copy of a red creature.
    let s = ready(Scenario::new())
        .hand(P0, &[CLONE, UNSUMMON, DOOM_BLADE])
        .battlefield(P0, &[SANCTIFIER_EN_VEC, HILL_GIANT])
        .build();
    let s = play(&s, P0, &CLONE, vec![]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    let clone = s
        .find_all_on_battlefield(P0, &HILL_GIANT)
        .into_iter()
        .find(|id| *id != giant)
        .unwrap();
    assert_eq!(pt(&s, clone), (3, 3));
    let s = play_targeting(&s, P0, &DOOM_BLADE, clone);
    exiled(&s, &CLONE);

    // Order, the white half of Order // Chaos.
    let s = ready(Scenario::new().step(Step::DeclareAttackers))
        .hand(P0, &[ORDER_CHAOS])
        .battlefield(P0, &[SANCTIFIER_EN_VEC, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&cast_first_half(&s, P0, &ORDER_CHAOS, obj(bear)));
    assert!(s.find_in_graveyard(P0, &ORDER_CHAOS).is_some());
    // Discarded, the card is both colors.
    let s = ready(Scenario::new())
        .hand(P0, &[ORDER_CHAOS, LIGHTNING_BOLT, BEAR_CUB])
        .battlefield(P0, &[SANCTIFIER_EN_VEC])
        .permanent(P0, discarder())
        .build();
    let discard = |s: &GameState, c: &OracleId| discard_for_life(s, s.find_in_hand(P0, c).unwrap());
    let s = discard(&s, &ORDER_CHAOS);
    let s = discard(&discard(&s, &LIGHTNING_BOLT), &BEAR_CUB);
    exiled(&s, &ORDER_CHAOS);
    exiled(&s, &LIGHTNING_BOLT);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn scour_the_desert_makes_birds_for_the_toughness() {
    let s = ready(Scenario::new())
        .hand(P0, &[SCOUR_THE_DESERT])
        .graveyard(P0, &[AIR_ELEMENTAL, ORNITHOPTER, SOL_RING])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    for (card, birds) in [(AIR_ELEMENTAL, 4), (ORNITHOPTER, 2)] {
        let id = s.find_in_graveyard(P0, &card).unwrap();
        let c = play_targeting(&s, P0, &SCOUR_THE_DESERT, id);
        exiled(&c, &card);
        let made = c.permanents_controlled_by(P0);
        assert_eq!(made.len(), birds, "{card}");
        for bird in made {
            assert_eq!(pt(&c, bird), (1, 1));
            assert!(c.has_keyword(bird, Keyword::Flying));
        }
    }
    let refused = |p, c: &OracleId| {
        let id = s.find_in_graveyard(p, c).unwrap();
        try_cast(&s, P0, &SCOUR_THE_DESERT, obj(id), pool()).is_err()
    };
    assert!(refused(P0, &SOL_RING) && refused(P1, &BEAR_CUB));
}

#[test]
fn search_the_premises_investigates_for_each_attacker() {
    let s = ready(Scenario::new())
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEARCH_THE_PREMISES, JACE_BELEREN])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let jace = bf(&s, P0, &JACE_BELEREN);
    let attackers = [HILL_GIANT, BEAR_CUB, GRIZZLY_BEARS]
        .iter()
        .enumerate()
        .map(|(i, c)| AttackDeclaration {
            attacker: bf(&s, P1, c),
            target: if i == 0 {
                AttackTarget::Planeswalker(jace)
            } else {
                AttackTarget::Player(P0)
            },
        })
        .collect();
    let s = act(&s, GameAction::declare_attackers(P1, attackers).build());
    assert_eq!(s.stack.len(), 3);
    let s = resolve_stack(&s);
    let clues = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype("Clue"))
        .count();
    assert_eq!(clues, 3);
    // Your own attack doesn't.
    let s = ready(Scenario::new().step(Step::DeclareAttackers))
        .battlefield(P0, &[SEARCH_THE_PREMISES, BEAR_CUB])
        .build();
    assert!(
        attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1)
            .stack
            .is_empty()
    );
}

/// Serra's Emissary cast by P0 and entering with `chosen`, beside a Bear
/// Cub; P1 has a creature, an artifact creature and burn.
fn emissary(chosen: &str) -> GameState {
    let s = ready(Scenario::new())
        .hand(P0, &[SERRAS_EMISSARY, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, STONE_RAIN, MIND_ROT])
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[HILL_GIANT, MEMNITE])
        .build();
    let s = play(&s, P0, &SERRAS_EMISSARY, vec![]);
    let refused = GameAction::ChooseName {
        player: P0,
        name: "Snow".into(),
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = name(&s, P0, chosen);
    assert!(s.stack.is_empty(), "not a trigger");
    play(&s, P0, &BEAR_CUB, vec![])
}

#[test]
fn serras_emissary_protects_you_and_your_creatures_from_a_card_type() {
    let hits = |s: &GameState, spell: &OracleId, t: Target| {
        let s = refill(&main_phase_of(s, 2));
        try_cast(&s, P1, spell, vec![t], pool()).is_ok()
    };
    let you = Target::Player(P0);
    let s = emissary("Instant");
    for card in [SERRAS_EMISSARY, GRIZZLY_BEARS, BEAR_CUB] {
        assert!(!hits(
            &s,
            &LIGHTNING_BOLT,
            Target::Object(bf(&s, P0, &card))
        ));
    }
    assert!(!hits(&s, &LIGHTNING_BOLT, you));
    assert!(hits(
        &s,
        &LIGHTNING_BOLT,
        Target::Object(bf(&s, P1, &MEMNITE))
    ));
    assert!(hits(&s, &MIND_ROT, you), "a sorcery");

    let s = emissary("Sorcery");
    assert!(!hits(&s, &MIND_ROT, you));
    assert!(hits(&s, &LIGHTNING_BOLT, you));
    let plains = Target::Object(bf(&s, P0, &PLAINS));
    assert!(hits(&s, &STONE_RAIN, plains), "a land isn't a creature");
}

#[test]
fn serras_emissary_stops_creatures_or_artifacts_in_combat() {
    // P1's Hill Giant and Memnite attack; P0's Bears block the Giant.
    let attacked = |chosen: &str| {
        let s = main_phase_of(&emissary(chosen), 2);
        let (giant, memnite) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &MEMNITE));
        let s = attack(&to_declare_attackers(&s), P1, &[giant, memnite], P0);
        let s = to_declare_blockers(&s);
        let s = block(&s, P0, bf(&s, P0, &GRIZZLY_BEARS), giant);
        advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
    };
    let s = attacked("Creature");
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = attacked("Artifact");
    assert_eq!(s.player(P0).life, 20, "Memnite is an artifact");
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    for other in ["Kindred", "Battle", "Land"] {
        let s = attacked(other);
        assert_eq!(s.player(P0).life, 19, "{other}");
    }

    // Protection from creatures: creatures can't block yours.
    let s = to_declare_attackers(&emissary("Creature"));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::CombatDamage
    });
    let blocks = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: bf(&s, P1, &HILL_GIANT),
            attacker: bears,
        }],
    )
    .build();
    assert!(apply(&s, blocks, &ApplyFlags::NONE).is_err());
}

/// The index of Skyblade's Boon's ability that works from the graveyard, or
/// from the battlefield.
fn boon(s: &GameState, id: ObjectId, graveyard: bool) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.from_graveyard == graveyard))
        .unwrap()
}

#[test]
fn skyblades_boon_returns_from_the_battlefield_or_the_graveyard() {
    let s = ready(Scenario::new())
        .hand(P0, &[DISENCHANT])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &SKYBLADES_BOON, P1, &BEAR_CUB)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (3, 3));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let aura = bf(&s, P0, &SKYBLADES_BOON);
    let i = boon(&s, aura, false);
    let up = activate(&s, P0, aura, i, vec![], pool()).unwrap();
    let back = resolve_top(&up);
    assert!(back.find_in_hand(P0, &SKYBLADES_BOON).is_some());
    assert_eq!(pt(&back, bear), (2, 2));

    // Moved to the graveyard in response: it stays there.
    let s = resolve_stack(&cast_targeting(&up, P0, &DISENCHANT, aura));
    let card = s.find_in_graveyard(P0, &SKYBLADES_BOON).unwrap();
    // From there it can be returned, by its owner alone.
    assert!(activate(&s, P0, card, boon(&s, card, false), vec![], pool()).is_err());
    let g = boon(&s, card, true);
    let theirs = act(&s, GameAction::pass(P0));
    assert!(activate(&theirs, P1, card, g, vec![], pool()).is_err());
    let s = resolve_top(&activate(&s, P0, card, g, vec![], pool()).unwrap());
    assert!(s.find_in_hand(P0, &SKYBLADES_BOON).is_some());
}

fn evoke_exiling(id: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Evoke),
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::default()
    }
}

#[test]
fn solitude_exiles_a_creature_for_life() {
    let s = ready(Scenario::new())
        .active_player(P1)
        .hand(P0, &[SOLITUDE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let s = play(&act(&s, GameAction::pass(P1)), P0, &SOLITUDE, vec![]);
    let it = bf(&s, P0, &SOLITUDE);
    assert!(targets_refused(&s, P0, it), "other");
    let theirs = choose_targets(&s, P0, obj(bf(&s, P1, &AIR_ELEMENTAL)));
    assert_eq!(theirs.stack.len(), 1, "not evoked");
    let theirs = resolve_top(&theirs);
    exiled(&theirs, &AIR_ELEMENTAL);
    assert_eq!((theirs.player(P0).life, theirs.player(P1).life), (20, 24));
    bf(&theirs, P0, &SOLITUDE);
    let mine = choose_targets(&s, P0, obj(bf(&s, P0, &BEAR_CUB)));
    let mine = resolve_top(&mine);
    assert_eq!((mine.player(P0).life, mine.player(P1).life), (22, 20));
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!((none.player(P0).life, none.player(P1).life), (20, 20));
    assert!(none.exile.is_empty());
}

#[test]
fn solitude_evoked_by_exiling_a_white_card() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SOLITUDE, SERRA_ANGEL, SHOCK])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let at = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    let evoke = |id| try_cast(&s, P0, &SOLITUDE, vec![], evoke_exiling(id));
    assert!(evoke(at(&SHOCK)).is_err(), "not white");
    assert!(evoke(at(&SOLITUDE)).is_err(), "not itself");
    assert!(try_cast(&s, P0, &SOLITUDE, vec![], pool()).is_err());
    let s = evoke(at(&SERRA_ANGEL)).unwrap();
    exiled(&s, &SERRA_ANGEL);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, obj(bf(&s, P1, &AIR_ELEMENTAL)));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    exiled(&s, &AIR_ELEMENTAL);
    assert_eq!(s.player(P1).life, 24);
    assert!(s.find_in_graveyard(P0, &SOLITUDE).is_some());
}

#[test]
fn soul_of_migration_brings_birds_and_leaves_when_evoked() {
    let s = ready(Scenario::new())
        .hand(P0, &[SOUL_OF_MIGRATION])
        .build();
    let cast_for = |alternative| {
        let payment = Payment {
            alternative,
            ..pool()
        };
        resolve_stack(&cast(&s, P0, &SOUL_OF_MIGRATION, vec![], payment))
    };
    let hard = cast_for(None);
    let soul = bf(&hard, P0, &SOUL_OF_MIGRATION);
    assert_eq!(pt(&hard, soul), (2, 4));
    assert!(hard.has_keyword(soul, Keyword::Flying));
    assert_eq!(hard.permanents_controlled_by(P0).len(), 3);
    let evoked = cast_for(Some(AlternativeCost::Evoke));
    assert!(evoked.find_in_graveyard(P0, &SOUL_OF_MIGRATION).is_some());
    let birds = evoked.permanents_controlled_by(P0);
    assert_eq!(birds.len(), 2);
    assert_eq!(pt(&evoked, birds[0]), (1, 1));
    assert!(evoked.has_keyword(birds[0], Keyword::Flying));
}

#[test]
fn thraben_watcher_helps_your_other_nontoken_creatures() {
    let s = ready(Scenario::new())
        .hand(P0, &[RAISE_THE_ALARM])
        .battlefield(P0, &[THRABEN_WATCHER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let before = s.permanents_controlled_by(P0);
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let token = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| !before.contains(id))
        .unwrap();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (3, 3));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(pt(&s, bf(&s, P0, &THRABEN_WATCHER)), (2, 2));
    assert_eq!(pt(&s, token), (1, 1));
    assert!(!s.has_keyword(token, Keyword::Vigilance));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

#[test]
fn timeless_dragon_cycles_for_a_plains_and_eternalizes() {
    let s = ready(Scenario::new())
        .hand(P0, &[TIMELESS_DRAGON])
        .library(P0, &[PLAINS, FOREST])
        .build();
    let s = resolve_top(&cycle(&s, P0, &TIMELESS_DRAGON));
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(apply(&s, pick(forest), &ApplyFlags::NONE).is_err());
    let s = act(&s, pick(find_in_library(&s, P0, &PLAINS).unwrap()));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    let s = activate_from_graveyard(&s, P0, &TIMELESS_DRAGON, "Eternalize", pool());
    exiled(&s, &TIMELESS_DRAGON);
    let token = s.find_on_battlefield_named(P0, "Timeless Dragon").unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token && c.has_subtype("Zombie") && c.has_subtype("Dragon"));
    assert_eq!(
        (c.colors.clone(), c.mana_cost.clone()),
        (vec![Color::Black], None)
    );
    assert_eq!(pt(&s, token), (4, 4));
    assert!(s.has_keyword(token, Keyword::Flying));
}

#[test]
fn unbounded_potential_grows_proliferates_or_both() {
    let s = ready(Scenario::new())
        .hand(P0, &[UNBOUNDED_POTENTIAL])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let card = s.find_in_hand(P0, &UNBOUNDED_POTENTIAL).unwrap();
    let (cub, bears) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let with = |modes: Vec<usize>, targets: &[ObjectId]| {
        let cast = GameAction::cast(P0, card)
            .mode((modes.len() == 1).then(|| modes[0]))
            .modes(if modes.len() > 1 { modes } else { vec![] })
            .targets(targets.iter().map(|t| Target::Object(*t)).collect())
            .payment(pool())
            .build();
        apply(&s, cast, &ApplyFlags::NONE)
    };
    let both = |s: &GameState| (counters(s, cub), counters(s, bears));
    let grown = resolve_top(&with(vec![0], &[cub, bears]).unwrap());
    assert_eq!(both(&grown), (2, 1));
    assert!(with(vec![0], &[cub, bears, giant]).is_err());
    assert_eq!(both(&resolve_top(&with(vec![0], &[]).unwrap())), (1, 0));

    let s1 = resolve_top(&with(vec![1], &[]).unwrap());
    assert_eq!(both(&choose_targets(&s1, P0, obj(cub))), (2, 0));
    assert_eq!(both(&choose_targets(&s1, P0, vec![])), (1, 0));
    // Entwined: the counters just placed are proliferated.
    let spent = |s: &GameState| 54 - s.player(P0).mana_pool.total();
    let entwined = with(vec![0, 1], &[bears]).unwrap();
    assert_eq!(spent(&entwined), 6);
    let s2 = resolve_top(&entwined);
    let s2 = choose_targets(&s2, P0, vec![Target::Object(cub), Target::Object(bears)]);
    assert_eq!(both(&s2), (2, 2));
}

/// The exiled creature's last controller gains life for the power it had: a
/// Hill Giant P0 borrowed, grown to 6/6.
#[test]
fn solitude_uses_the_creatures_last_controller_and_power() {
    let s = ready(Scenario::new())
        .hand(P0, &[ACT_OF_TREASON, GIANT_GROWTH, SOLITUDE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play_targeting(&s, P0, &ACT_OF_TREASON, giant);
    let s = play_targeting(&s, P0, &GIANT_GROWTH, giant);
    let s = play(&s, P0, &SOLITUDE, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, obj(giant)));
    assert!(s.object(giant).is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (26, 20));
}

/// An Aura can't come back attached to an enchantment creature returning with
/// it (303.4g, 608.2h): it stays in the graveyard.
#[test]
fn resurgent_belief_leaves_an_aura_with_only_a_returning_creature() {
    let s = ready(Scenario::new())
        .hand(P0, &[RESURGENT_BELIEF])
        .graveyard(P0, &[NYX_FLEECE_RAM, HOLY_STRENGTH])
        .build();
    let card = s.find_in_hand(P0, &RESURGENT_BELIEF).unwrap();
    let s = act(&s, GameAction::suspend(P0, card).payment(pool()).build());
    let s = advance_until(&s, |s| s.turn.number == 5 && s.pending.is_some());
    let card = exiled(&s, &RESURGENT_BELIEF);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert!(s.pending.is_none());
    bf(&s, P0, &NYX_FLEECE_RAM);
    assert!(s.find_in_graveyard(P0, &HOLY_STRENGTH).is_some());
}

/// Ruling: the toughness in the graveyard, where Tarmogoyf counts itself and
/// Territorial Kavu your lands' types.
#[test]
fn scour_the_desert_reads_a_toughness_defined_in_the_graveyard() {
    let s = ready(Scenario::new())
        .hand(P0, &[SCOUR_THE_DESERT])
        .battlefield(P0, &[PLAINS, FOREST, FOREST])
        .graveyard(P0, &[TARMOGOYF, TERRITORIAL_KAVU, SOL_RING])
        .build();
    for (card, birds) in [(TARMOGOYF, 3), (TERRITORIAL_KAVU, 2)] {
        let id = s.find_in_graveyard(P0, &card).unwrap();
        let c = play_targeting(&s, P0, &SCOUR_THE_DESERT, id);
        exiled(&c, &card);
        assert_eq!(c.permanents_controlled_by(P0).len(), 3 + birds, "{card}");
    }
}

/// Two Emissaries each give protection from the type chosen for them, not
/// from the one chosen for the creature that has it.
#[test]
fn serras_emissary_twice_protects_from_both_types() {
    let s = refill(&emissary("Instant"));
    let s = play(
        &Scenario::new().hand(P0, &[SERRAS_EMISSARY]).add_to(&s),
        P0,
        &SERRAS_EMISSARY,
        vec![],
    );
    let s = refill(&main_phase_of(&name(&s, P0, "Sorcery"), 2));
    let mut targets = vec![Target::Player(P0)];
    targets.extend(
        s.find_all_on_battlefield(P0, &SERRAS_EMISSARY)
            .into_iter()
            .map(Target::Object),
    );
    assert_eq!(targets.len(), 3);
    for t in targets {
        assert!(try_cast(&s, P1, &LIGHTNING_BOLT, vec![t], pool()).is_err());
    }
    let you = vec![Target::Player(P0)];
    assert!(try_cast(&s, P1, &MIND_ROT, you, pool()).is_err());
}

/// "Permanent", tokens too: a black token that would die is exiled, so
/// nothing died.
#[test]
fn sanctifier_en_vec_exiles_a_black_token() {
    for sanctifier in [true, false] {
        let mut s = ready(Scenario::new())
            .hand(P0, &[SHOCK])
            .battlefield(P1, &[BLOOD_ARTIST])
            .permanent(
                P1,
                cards::tokens::made_in("mh2", &cards::token_ids::ZOMBIE_2_2_BLACK),
            );
        if sanctifier {
            s = s.battlefield(P0, &[SANCTIFIER_EN_VEC]);
        }
        let s = s.build();
        let zombie = bf(&s, P1, &cards::token_ids::ZOMBIE_2_2_BLACK);
        let s = play_targeting(&s, P0, &SHOCK, zombie);
        assert!(s.object(zombie).is_none());
        assert_eq!(s.stack.is_empty() && s.pending.is_none(), sanctifier);
    }
}

/// Constable of the Realm entering with a +1/+1 counter had it put on it
/// (rule 122.6), so it exiles something.
#[test]
fn constable_of_the_realm_entering_with_a_counter_exiles() {
    let s = ready(Scenario::new())
        .hand(P0, &[GRACEFUL_RESTORATION])
        .graveyard(P0, &[CONSTABLE_OF_THE_REALM])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let card = s.find_in_hand(P0, &GRACEFUL_RESTORATION).unwrap();
    let constable = s.find_in_graveyard(P0, &CONSTABLE_OF_THE_REALM).unwrap();
    let restore = GameAction::cast(P0, card)
        .mode(Some(0))
        .targets(obj(constable))
        .payment(pool())
        .build();
    let s = resolve_top(&act(&s, restore));
    assert_eq!(counters(&s, bf(&s, P0, &CONSTABLE_OF_THE_REALM)), 1);
    let s = resolve_top(&choose_targets(&s, P0, obj(bf(&s, P1, &HILL_GIANT))));
    exiled(&s, &HILL_GIANT);
}

/// Ruling: gone before its ability resolves, it asks for the power it last
/// had, not the card's.
#[test]
fn esper_sentinel_uses_the_power_it_last_had() {
    let start =
        sentinel(Scenario::new().counters(P0, &ESPER_SENTINEL, CounterKind::PlusOnePlusOne, 1));
    let me = bf(&start, P0, &ESPER_SENTINEL);
    assert_eq!(pt(&start, me), (2, 2));
    let s = resolve_top(&cast_targeting(&start, P1, &LIGHTNING_BOLT, me));
    assert!(s.find_in_graveyard(P0, &ESPER_SENTINEL).is_some());
    asked_to_pay(&resolve_top(&s), 2);
}

/// With two Thopters created it's attached to one of them.
#[test]
fn barbed_spike_with_twice_the_tokens_goes_on_one() {
    let s = ready(Scenario::new())
        .battlefield(P0, &[PARALLEL_LIVES])
        .hand(P0, &[BARBED_SPIKE])
        .build();
    let s = resolve_stack(&cast(&s, P0, &BARBED_SPIKE, vec![], pool()));
    let mut powers: Vec<i32> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| pt(&s, o.id).0)
        .collect();
    powers.sort();
    assert_eq!(powers, [1, 2]);
}
