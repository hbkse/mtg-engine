//! Behaviour tests for the Time Spiral "Timeshifted" (TSB) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Arena: the activator names their creature; the opponent chooses
/// theirs; both are tapped and fight.
#[test]
fn arena_fights_a_creature_the_opponent_chooses() {
    let s = Scenario::new()
        .battlefield(P0, &[ARENA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let source = s.find_on_battlefield(P0, &ARENA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let asked = activate(
        &s,
        P0,
        source,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let Some(Decision::ChooseTargetOfOpponentsChoice { candidates, .. }) = &asked.pending else {
        panic!("{:?}", asked.pending);
    };
    let pick = candidates
        .iter()
        .position(|t| *t == Target::Object(elves))
        .unwrap();
    let s = resolve_top(&option(&asked, P1, pick));
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn mana_ability(s: &GameState, id: ObjectId) -> usize {
    let chars = s.characteristics(id).unwrap();
    (0..chars.abilities.len())
        .find(|i| {
            matches!(
                chars.abilities[*i],
                Ability::Activated(ActivatedAbility {
                    mana_ability: true,
                    ..
                })
            )
        })
        .expect("a mana ability")
}

/// Desert: "{T}: 1 damage to target attacking creature. Activate only during
/// the end of combat step."
#[test]
fn desert_pings_attackers_only_at_end_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[DESERT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let desert = bf(&s, P1, &DESERT);
    let s = attack(&s, P0, &[bears], P1);
    let i = ability_index(&s, desert, "1 damage to target attacking creature");
    let s = act(&s, GameAction::pass(P0));
    assert!(
        activate(
            &s,
            P1,
            desert,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "not the end of combat step"
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority.is_some()
    });
    let s = if s.priority == Some(P1) {
        s
    } else {
        act(&s, GameAction::pass(P0))
    };
    let s = resolve_top(
        &activate(
            &s,
            P1,
            desert,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Gemstone Mine: enters with three mining counters; each activation removes
/// one and adds a mana of any color; it's sacrificed when none are left.
#[test]
fn gemstone_mine_runs_out() {
    let s = Scenario::new().hand(P0, &[GEMSTONE_MINE]).build();
    let s = play_land(&s, P0, &GEMSTONE_MINE);
    let mine = bf(&s, P0, &GEMSTONE_MINE);
    let mining = CounterKind::Named("mining".into());
    assert_eq!(s.object(mine).unwrap().counter(&mining), 3);
    let mut s = Scenario::new()
        .battlefield(P0, &[GEMSTONE_MINE])
        .counters(P0, &GEMSTONE_MINE, mining.clone(), 3)
        .build();
    for n in (0..3).rev() {
        let mine = bf(&s, P0, &GEMSTONE_MINE);
        let i = mana_ability(&s, mine);
        s = activate_for_mana(&s, P0, mine, i, Payment::default(), ManaType::Blue).unwrap();
        if n > 0 {
            let mine = bf(&s, P0, &GEMSTONE_MINE);
            assert_eq!(s.object(mine).unwrap().counter(&mining), n);
            // Untap it for the next use.
            s = Scenario::new().add_to(&s);
            let mut t = s.clone();
            t.object_mut(mine).unwrap().tapped = false;
            s = t;
        }
    }
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 3);
    assert!(s.find_in_graveyard(P0, &GEMSTONE_MINE).is_some());
}

/// Pendelhaven: "{T}: Add {G}"; "{T}: Target 1/1 creature gets +1/+2".
#[test]
fn pendelhaven_pumps_only_one_one_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PENDELHAVEN, MOGG_WAR_MARSHAL, GRIZZLY_BEARS])
        .build();
    let haven = bf(&s, P0, &PENDELHAVEN);
    let marshal = bf(&s, P0, &MOGG_WAR_MARSHAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, haven, "Target 1/1 creature");
    assert!(
        activate(
            &s,
            P0,
            haven,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            haven,
            i,
            vec![Target::Object(marshal)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(marshal), s.toughness(marshal)), (Some(2), Some(3)));
}

/// Safe Haven: "{2}, {T}: Exile target creature you control"; at your
/// upkeep you may sacrifice it to return each card exiled with it under its
/// owner's control.
#[test]
fn safe_haven_hides_and_releases_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SAFE_HAVEN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let haven = bf(&s, P0, &SAFE_HAVEN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, haven, "Exile target creature you control");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            haven,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { .. },
            ..
        }) => {
            let h = bf(&s, P0, &SAFE_HAVEN);
            choose(&s, P0, vec![h])
        }
        _ => pay(&s, P0, Some(Payment::default())),
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &SAFE_HAVEN).is_some());
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "returned"
    );
}
