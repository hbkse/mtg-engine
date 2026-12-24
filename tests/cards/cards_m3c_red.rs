//! Behaviour tests for the red Modern Horizons 3 Commander (M3C) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The tokens with this name but for "Token" (rule 111.4).
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name == format!("{name} Token"))
        .collect()
}

fn declaring_attackers(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
}

// ----- Aether Refinery ------------------------------------------------------------

#[test]
fn aether_refinery_doubles_energy_and_builds_an_aetherborn() {
    let mut s = Scenario::new().battlefield(P0, &[AETHER_REFINERY]).build();
    s.player_mut(P0).set_energy(1);
    let s =
        resolve_top(&use_ability(&s, P0, &AETHER_REFINERY, "then you may pay", vec![]).unwrap());
    // One, plus twice one.
    assert_eq!(s.player(P0).energy(), 3);
    assert!(s.pending.is_some());
    let mut sizes = vec![];
    for i in 0..4 {
        let after = option(&s, P0, i);
        let made = tokens_named(&after, P0, "Aetherborn");
        let paid = 3 - after.player(P0).energy() as i32;
        match made[..] {
            [] => assert_eq!(paid, 0),
            [token] => {
                assert_eq!(pt(&after, token), (paid, paid));
                assert_eq!(
                    after.characteristics(token).unwrap().colors,
                    vec![Color::Black]
                );
            }
            _ => panic!("one token"),
        }
        sizes.push(paid);
    }
    sizes.sort();
    assert_eq!(sizes, [0, 1, 2, 3]);
}

/// Only the energy you get is doubled, whatever gives it.
#[test]
fn aether_refinery_doubles_only_yours() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[AETHER_REFINERY])
        .hand(P0, &[HARNESSED_LIGHTNING])
        .battlefield(P1, &[SERRA_ANGEL, CONVERSION_APPARATUS])
        .build();
    let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
    let mine = play(&s, P0, &HARNESSED_LIGHTNING, vec![angel]);
    assert_eq!(mine.player(P0).energy(), 6);
    let s = act(&s, GameAction::pass(P0));
    let theirs =
        resolve_top(&use_ability(&s, P1, &CONVERSION_APPARATUS, "You get", vec![]).unwrap());
    assert_eq!(theirs.player(P1).energy(), 3);
}

// ----- Filigree Racer -------------------------------------------------------------

#[test]
fn filigree_racer_gives_a_spell_jump_start() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FILIGREE_RACER])
        .build();
    let s = resolve_stack(&play(&s, P0, &FILIGREE_RACER, vec![]));
    assert_eq!(s.player(P0).energy(), 4);

    let mut s = Scenario::new()
        .battlefield(P0, &[FILIGREE_RACER, GRIZZLY_BEARS, MOUNTAIN])
        .hand(P0, &[FOREST])
        .graveyard(P0, &[LIGHTNING_BOLT, HILL_GIANT])
        .build();
    s.player_mut(P0).set_energy(2);
    let racer = bf(&s, P0, &FILIGREE_RACER);
    let i = ability_index(&s, racer, "Crew");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&activate(&s, P0, racer, i, vec![], tapping(&[bears])).unwrap());
    assert_eq!(pt(&s, racer), (5, 5));
    let s = advance_until(&s, declaring_attackers);
    let s = resolve_top(&attack(&s, P0, &[racer], P1));
    // "You may pay": declined, there's no second trigger.
    let declined = option(&s, P0, 1);
    assert_eq!(declined.player(P0).energy(), 2);
    assert!(declined.stack.is_empty() && declined.pending.is_none());
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).energy(), 0);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let creature = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(giant)],
    };
    assert!(apply(&s, creature, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    // Cast from the graveyard by also discarding a card, then exiled.
    let mountain = bf(&s, P0, &MOUNTAIN);
    let face = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, bolt, face.clone(), Payment::tap(&[mountain])).is_err());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let jump = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::tap(&[mountain])
    };
    let s = resolve_top(&cast_from(&s, P0, bolt, face, jump).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    exiled(&s, &LIGHTNING_BOLT);
}

// ----- Hideous Taskmaster ---------------------------------------------------------

#[test]
fn hideous_taskmaster_borrows_a_creature_as_its_cast() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[HIDEOUS_TASKMASTER])
        .mana(P0, ManaType::Red, 7)
        .unknown_library(P1, 3)
        .build();
    let card = s.find_in_hand(P0, &HIDEOUS_TASKMASTER).unwrap();
    assert!(s.characteristics(card).unwrap().colors.is_empty(), "devoid");
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(&s, P0, &HIDEOUS_TASKMASTER, vec![], Payment::from_pool());
    let none = resolve_stack(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // The trigger resolves before the Taskmaster does.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P0, &HIDEOUS_TASKMASTER).is_none());
    assert_eq!(bf(&s, P0, &HILL_GIANT), giant);
    assert!(!s.object(giant).unwrap().tapped);
    assert!(s.has_keyword(giant, Keyword::Trample) && s.has_keyword(giant, Keyword::Haste));
    let s = resolve_top(&s);
    let taskmaster = bf(&s, P0, &HIDEOUS_TASKMASTER);
    assert!(s.has_keyword(taskmaster, Keyword::Trample));
    let s = advance_until(&s, declaring_attackers);
    // Both have haste and annihilator 1: two triggers, one permanent.
    let s = attack(&s, P0, &[giant, taskmaster], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "it goes back"
    );
}

// ----- Pyrogoyf -------------------------------------------------------------------

#[test]
fn pyrogoyf_burns_as_lhurgoyfs_enter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PYROGOYF, TARMOGOYF, GRIZZLY_BEARS])
        .graveyard(P0, &[LIGHTNING_BOLT, FOREST])
        .graveyard(P1, &[ORNITHOPTER, HILL_GIANT])
        .build();
    // Instant, land, artifact, creature: 4/5, in every zone.
    let card = s.find_in_hand(P0, &PYROGOYF).unwrap();
    assert_eq!(pt(&s, card), (4, 5));
    let s = play(&s, P0, &PYROGOYF, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    // Another Lhurgoyf: that creature deals the damage.
    let s = play(&s, P0, &TARMOGOYF, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 12);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// The ruling: gone from the battlefield, its last power there counts.
#[test]
fn pyrogoyf_burns_even_when_it_is_gone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PYROGOYF, MURDER])
        .graveyard(P0, &[FOREST])
        .build();
    let s = play(&s, P0, &PYROGOYF, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let goyf = Target::Object(bf(&s, P0, &PYROGOYF));
    // Murder resolves with only a land in the graveyards: a 1/2 as it dies.
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![goyf], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &PYROGOYF).is_none());
    assert_eq!(s.player(P1).life, 19);
}

// ----- Sawhorn Nemesis ------------------------------------------------------------

#[test]
fn sawhorn_nemesis_doubles_damage_to_the_chosen_player() {
    for (chosen, other) in [(P1, P0), (P0, P1)] {
        let s = plenty(Scenario::new(), P0)
            .hand(
                P0,
                &[
                    SAWHORN_NEMESIS,
                    LIGHTNING_BOLT,
                    LIGHTNING_BOLT,
                    LIGHTNING_BOLT,
                ],
            )
            .battlefield(P0, &[COLOSSAL_DREADMAW])
            .battlefield(P1, &[COLOSSAL_DREADMAW])
            .build();
        let s = play(&s, P0, &SAWHORN_NEMESIS, vec![]);
        let s = option(&s, P0, chosen.0 as usize);
        let bolt = |s: &GameState, t: Target| resolve_stack(&play(s, P0, &LIGHTNING_BOLT, vec![t]));
        let s = bolt(&s, Target::Player(chosen));
        assert_eq!(s.player(chosen).life, 14);
        let s = bolt(&s, Target::Player(other));
        assert_eq!(s.player(other).life, 17);
        // A 6/6 dies to six damage; the other player's survives three.
        let theirs = bf(&s, other, &COLOSSAL_DREADMAW);
        let one = bolt(&s, Target::Object(theirs));
        assert_eq!(one.object(theirs).unwrap().damage, 3);
        let one = bolt(&s, Target::Object(bf(&s, chosen, &COLOSSAL_DREADMAW)));
        assert!(
            one.find_on_battlefield(chosen, &COLOSSAL_DREADMAW)
                .is_none()
        );
    }
}

// ----- Siege-Gang Lieutenant ------------------------------------------------------

#[test]
fn siege_gang_lieutenant_throws_goblins_but_has_no_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_GANG_LIEUTENANT, RAGING_GOBLIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let goblin = bf(&s, P0, &RAGING_GOBLIN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lieutenant = bf(&s, P0, &SIEGE_GANG_LIEUTENANT);
    let i = ability_index(&s, lieutenant, "Sacrifice a Goblin");
    let throw = |what| {
        activate(
            &s,
            P0,
            lieutenant,
            i,
            vec![Target::Player(P1)],
            sacrificing(what),
        )
    };
    assert!(throw(bears).is_err());
    for what in [goblin, lieutenant] {
        let after = resolve_top(&throw(what).unwrap());
        assert_eq!(after.player(P1).life, 19);
        assert!(
            after
                .object(what)
                .is_none_or(|o| o.zone != Zone::Battlefield)
        );
    }
    // Nobody has a commander: no trigger at the beginning of combat.
    let s = advance_until(&s, declaring_attackers);
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
}

// ----- Tempt with Mayhem ----------------------------------------------------------

/// P0 bolts P1, then Tempt with Mayhem resolves: P1 is asked first.
fn tempted() -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[LIGHTNING_BOLT, TEMPT_WITH_MAYHEM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = Target::Object(spell_at(&s, 0));
    resolve_top(&cast(
        &s,
        P0,
        &TEMPT_WITH_MAYHEM,
        vec![bolt],
        Payment::from_pool(),
    ))
}

fn choosing_new_targets(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    )
}

#[test]
fn tempt_with_mayhem_copies_once_when_refused() {
    let s = option(&tempted(), P1, 0);
    assert!(choosing_new_targets(&s));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn tempt_with_mayhem_copies_twice_when_the_opponent_joins() {
    let s = option(&tempted(), P1, 1);
    // The opponent's own copy, with new targets of their choice.
    assert!(choosing_new_targets(&s));
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    assert_eq!(s.stack[1].controller, P1);
    let mut s = s;
    for _ in 0..2 {
        assert!(choosing_new_targets(&s));
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 4, "the original, theirs and two of yours");
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 11));
}

/// Only an instant or sorcery spell can be the target.
#[test]
fn tempt_with_mayhem_needs_an_instant_or_sorcery_spell() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ORNITHOPTER, TEMPT_WITH_MAYHEM])
        .build();
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    let spell = Target::Object(spell_at(&s, 0));
    assert!(
        try_cast(
            &s,
            P0,
            &TEMPT_WITH_MAYHEM,
            vec![spell],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Blaster Hulk ---------------------------------------------------------------

/// "This spell costs {1} less to cast for each {E} you've paid or lost this
/// turn": yours, not an opponent's.
#[test]
fn blaster_hulk_costs_less_for_the_energy_paid_this_turn() {
    let mut s = Scenario::new()
        .hand(P0, &[BLASTER_HULK])
        .battlefield(P0, &[LONGTUSK_CUB])
        .battlefield(P1, &[LONGTUSK_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    s.player_mut(P0).set_energy(9);
    s.player_mut(P1).set_energy(9);
    let castable =
        |s: &GameState| try_cast(s, P0, &BLASTER_HULK, vec![], Payment::from_pool()).is_ok();
    let grow = |s: &GameState, p| {
        let cub = bf(s, p, &LONGTUSK_CUB);
        let i = ability_index(s, cub, "Put a +1/+1 counter");
        resolve_top(&activate(s, p, cub, i, vec![], Payment::default()).unwrap())
    };
    assert!(!castable(&s), "it costs {{6}}{{R}}{{R}}");
    let s = act(&s, GameAction::pass(P0));
    let cub = bf(&s, P1, &LONGTUSK_CUB);
    let i = ability_index(&s, cub, "Put a +1/+1 counter");
    let s = activate(&s, P1, cub, i, vec![], Payment::default()).unwrap();
    let s = act(&act(&s, GameAction::pass(P1)), GameAction::pass(P0));
    let s = grow(&s, P0);
    assert!(!castable(&s), "{{4}}{{R}}{{R}}: P1's energy doesn't count");
    let s = grow(&s, P0);
    assert!(castable(&s), "{{2}}{{R}}{{R}}");
    // Six or more: {R}{R}, and no less.
    let s = grow(&grow(&s, P0), P0);
    assert_eq!(s.player(P0).energy(), 1);
    let s = cast(&s, P0, &BLASTER_HULK, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// P0's Blaster Hulk attacks with `energy` {E}, its trigger resolved.
fn hulk_attacked(energy: u32) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[BLASTER_HULK])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    s.player_mut(P0).set_energy(energy);
    let hulk = bf(&s, P0, &BLASTER_HULK);
    assert!(s.has_keyword(hulk, Keyword::Haste));
    resolve_top(&attack(&to_declare_attackers(&s), P0, &[hulk], P1))
}

/// The rulings: eight {E}, the two just got among them, once; then the
/// targets and the division, for the reflexive ability.
#[test]
fn blaster_hulk_deals_eight_divided_for_eight_energy() {
    let s = hulk_attacked(6);
    assert_eq!(s.player(P0).energy(), 8);
    let paid = option(&s, P0, 0);
    assert_eq!(paid.player(P0).energy(), 0);
    let giant = Target::Object(bf(&paid, P1, &HILL_GIANT));
    let mut targets = vec![giant; 3];
    targets.extend([Target::Player(P1); 4]);
    let seven = GameAction::ChooseTargets {
        player: P0,
        targets: targets.clone(),
    };
    assert!(apply(&paid, seven, &ApplyFlags::NONE).is_err(), "all eight");
    targets.push(Target::Player(P1));
    let hit = resolve_top(&choose_targets(&paid, P0, targets));
    assert_eq!(hit.player(P1).life, 15);
    assert!(hit.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // "Up to eight targets": none.
    let none = choose_targets(&paid, P0, vec![]);
    assert_eq!(resolve_stack(&none).player(P1).life, 20);

    let declined = option(&s, P0, 1);
    assert_eq!(declined.player(P0).energy(), 8);
    assert!(declined.pending.is_none() && declined.stack.is_empty());
}

/// Without eight {E}, only the two.
#[test]
fn blaster_hulk_cant_pay_what_it_doesnt_have() {
    let s = hulk_attacked(5);
    assert_eq!(s.player(P0).energy(), 7);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Overclocked Electromancer --------------------------------------------------

/// "At the beginning of combat on your turn, you may pay {E}{E}{E}. If you
/// do, put a +1/+1 counter on this creature."
#[test]
fn overclocked_electromancer_grows_for_three_energy() {
    let at_combat = |energy| {
        let mut s = Scenario::new()
            .battlefield(P0, &[OVERCLOCKED_ELECTROMANCER])
            .build();
        s.player_mut(P0).set_energy(energy);
        resolve_top(&advance_until(&s, |s| !s.stack.is_empty()))
    };
    let s = at_combat(4);
    let me = bf(&s, P0, &OVERCLOCKED_ELECTROMANCER);
    let paid = option(&s, P0, 0);
    assert_eq!((paid.player(P0).energy(), pt(&paid, me)), (1, (3, 3)));
    let declined = option(&s, P0, 1);
    assert_eq!(
        (declined.player(P0).energy(), pt(&declined, me)),
        (4, (2, 2))
    );
    assert!(at_combat(2).pending.is_none());
}

/// P0's Electromancer (2/2) attacks into P1's `blocker`, dealt `first`
/// damage by a Shock already if so, and combat damage is dealt.
fn electromancer_blocked_by(blocker: &OracleId, shocked: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[OVERCLOCKED_ELECTROMANCER])
        .battlefield(P1, std::slice::from_ref(blocker))
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &OVERCLOCKED_ELECTROMANCER);
    let them = bf(&s, P1, blocker);
    let s = if shocked {
        resolve_top(&play(&s, P0, &SHOCK, vec![Target::Object(them)]))
    } else {
        s
    };
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[me], P1));
    assert_eq!(pt(&s, me), (4, 2));
    let s = block(&to_declare_blockers(&s), P1, them, me);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// "Whenever this creature deals combat damage to a creature, if that
/// creature was dealt excess damage this turn, you get X {E}, where X is
/// that excess damage": all of the turn's.
#[test]
fn overclocked_electromancer_turns_excess_damage_into_energy() {
    // Four to a 3/3, which it trades with.
    let s = electromancer_blocked_by(&HILL_GIANT, false);
    assert!(
        s.find_in_graveyard(P0, &OVERCLOCKED_ELECTROMANCER)
            .is_some()
    );
    assert_eq!(resolve_top(&s).player(P0).energy(), 1);
    // Four to a 4/4: no excess.
    let s = electromancer_blocked_by(&SERRA_ANGEL, false);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).energy(), 0);
    // An indestructible 0/1: one from Shock, then four, all of it excess.
    let s = electromancer_blocked_by(&DARKSTEEL_MYR, true);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).energy(), 5);
}
