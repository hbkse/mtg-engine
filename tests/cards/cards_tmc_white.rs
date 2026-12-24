//! Behaviour tests for the white Teenage Mutant Ninja Turtles Eternal (TMC)
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Continue?: only your creature cards that went there from the battlefield
/// this turn; they come back untapped, any number up to four.
#[test]
fn continue_returns_the_creatures_that_died_this_turn() {
    let wrath = CardDefinition::sorcery(OracleId::new("test-wrath"), "Test Wrath", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[CONTINUE])
        .card_in_hand(P0, wrath)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Wrath").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let there = |p, id: &OracleId| Target::Object(s.find_in_graveyard(p, id).unwrap());
    for refused in [
        there(P0, &SERRA_ANGEL),
        there(P1, &BEAR_CUB),
        there(P0, &SOL_RING),
    ] {
        assert!(try_cast(&s, P0, &CONTINUE, vec![refused], Payment::from_pool()).is_err());
    }
    let s = play(
        &s,
        P0,
        &CONTINUE,
        vec![there(P0, &GRIZZLY_BEARS), there(P0, &HILL_GIANT)],
    );
    for id in [&GRIZZLY_BEARS, &HILL_GIANT] {
        assert!(!s.object(bf(&s, P0, id)).unwrap().tapped);
    }
}

/// Hamato Ninpō: 4 damage to an attacking or blocking creature only.
#[test]
fn hamato_ninpo_hits_attackers_and_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[HAMATO_NINPO])
        .step(Step::DeclareAttackers)
        .build();
    let (bears, angel, giant) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &SERRA_ANGEL),
        bf(&s, P1, &HILL_GIANT),
    );
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P0, &[bears], P1);
    let s = block(&to_declare_blockers(&s), P1, angel, bears);
    let shoot = |t| {
        try_cast(
            &s,
            P0,
            &HAMATO_NINPO,
            vec![Target::Object(t)],
            Payment::tap(&lands),
        )
    };
    assert!(shoot(giant).is_err());
    assert!(shoot(bears).is_ok());
    let s = resolve_top(&shoot(angel).unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Leonardo, Worldly Warrior: {1} less for each creature you control.
#[test]
fn leonardo_worldly_warrior_has_affinity_for_creatures() {
    let with = |mana| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[LEONARDO_WORLDLY_WARRIOR])
            .mana(P0, ManaType::White, mana)
            .build();
        try_cast(
            &s,
            P0,
            &LEONARDO_WORLDLY_WARRIOR,
            vec![],
            Payment::from_pool(),
        )
    };
    assert!(with(5).is_err());
    assert!(with(6).is_ok());
}

/// Leo's Guidance: a counter on each and each untaps.
#[test]
fn leos_guidance_grows_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[LEOS_GUIDANCE])
        .mana(P0, ManaType::White, 3)
        .build();
    let (bears, giant, cub) = (
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P0, &BEAR_CUB),
    );
    let s = play(
        &s,
        P0,
        &LEOS_GUIDANCE,
        vec![Target::Object(bears), Target::Object(giant)],
    );
    for id in [bears, giant] {
        assert_eq!(counters(&s, id), 1);
        assert!(!s.object(id).unwrap().tapped);
    }
    assert_eq!(counters(&s, cub), 0);
    assert!(s.object(cub).unwrap().tapped);
}

fn splinter_and_leo_entering() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SPLINTER_LEO_FATHER_SON])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P0, &SPLINTER_LEO_FATHER_SON, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    s
}

/// Splinter & Leo: both modes need two different players; the counters skip
/// Splinter & Leo.
#[test]
fn splinter_and_leo_choose_both_for_different_players() {
    let s = splinter_and_leo_entering();
    let s = option(&option(&s, P0, 0), P0, 1);
    let to = |a, b| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Player(a), Target::Player(b)],
    };
    assert!(apply(&s, to(P0, P0), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, to(P1, P0)));
    let mutant = s.find_on_battlefield_named(P1, "Mutant Token").unwrap();
    assert_eq!(pt(&s, mutant), (2, 2));
    assert_eq!(counters(&s, bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(counters(&s, bf(&s, P0, &SPLINTER_LEO_FATHER_SON)), 0);
    assert_eq!(counters(&s, bf(&s, P1, &HILL_GIANT)), 0);
}

/// Splinter & Leo: one mode alone; at least one must be chosen.
#[test]
fn splinter_and_leo_may_choose_one() {
    let s = splinter_and_leo_entering();
    let Some(Decision::TriggerMode { choose_none, .. }) = &s.pending else {
        unreachable!()
    };
    assert!(choose_none.is_none(), "one or both");
    let s = option(&s, P0, 1);
    let Some(Decision::TriggerMode {
        choose_none: Some(stop),
        ..
    }) = &s.pending
    else {
        panic!("the second mode is optional: {:?}", s.pending)
    };
    let s = option(&s, P0, *stop);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(counters(&s, bf(&s, P1, &HILL_GIANT)), 1);
    assert!(s.find_on_battlefield_named(P1, "Mutant Token").is_none());
}

/// Splinter, Aging Champion: entering destroys a tapped creature, if any is
/// chosen; leaving gives you and the other player a card each.
#[test]
fn splinter_aging_champion_enters_and_leaves() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SPLINTER_AGING_CHAMPION, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let white = Payment::from_pool();
    let s = resolve_top(&cast(&s, P0, &SPLINTER_AGING_CHAMPION, vec![], white));
    let aim = |t| GameAction::ChooseTargets {
        player: P0,
        targets: t,
    };
    assert!(
        apply(&s, aim(vec![Target::Object(bears)]), &ApplyFlags::NONE).is_err(),
        "it isn't tapped"
    );
    let none = resolve_top(&act(&s, aim(vec![])));
    assert!(none.object(giant).unwrap().is_on_battlefield());
    let s = resolve_top(&act(&s, aim(vec![Target::Object(giant)])));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());

    let splinter = bf(&s, P0, &SPLINTER_AGING_CHAMPION);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(splinter)]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Triceraton Regenta: untaps another creature as it attacks, or none.
#[test]
fn triceraton_regenta_untaps_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TRICERATON_REGENTA])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let (dino, bears) = (bf(&s, P0, &TRICERATON_REGENTA), bf(&s, P0, &GRIZZLY_BEARS));
    let s = attack(&s, P0, &[dino], P1);
    assert!(!s.object(dino).unwrap().tapped, "vigilance");
    let aim = |t| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: t,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(aim(vec![Target::Object(dino)]).is_err());
    let none = resolve_top(&aim(vec![]).unwrap());
    assert!(none.object(bears).unwrap().tapped);
    let s = resolve_top(&aim(vec![Target::Object(bears)]).unwrap());
    assert!(!s.object(bears).unwrap().tapped);
}

/// Wooden Cane: arrives on a new 2/2 Mutant, which it makes 4/3.
#[test]
fn wooden_cane_comes_with_a_mutant() {
    let s = Scenario::new()
        .hand(P0, &[WOODEN_CANE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &WOODEN_CANE, vec![]));
    let mutant = s.find_on_battlefield_named(P0, "Mutant Token").unwrap();
    assert_eq!(pt(&s, mutant), (4, 3));
}

/// Leonardo, the Balance: a token arriving may put a counter on each creature
/// of yours, and once done it doesn't trigger again that turn; declining
/// leaves the next token's trigger.
#[test]
fn leonardo_balances_once_a_turn() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[LEONARDO_THE_BALANCE])
            .hand(P0, &[RAISE_THE_ALARM, RAISE_THE_ALARM]),
        P0,
    )
    .build();
    let leo = bf(&s, P0, &LEONARDO_THE_BALANCE);
    // Two Soldiers, two triggers.
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    assert_eq!(s.stack.len(), 2);
    let asked = resolve_top(&s);
    let no = option(&asked, P0, 0);
    assert_eq!(no.stack.len(), 1);
    let yes = option(&resolve_top(&no), P0, 1);
    assert_eq!(counters(&yes, leo), 1);
    let soldiers = ObjectFilter::creature().token(true);
    for id in yes.objects_matching(&soldiers, P0, None) {
        assert_eq!(pt(&yes, id), (2, 2));
    }
    // The second trigger of a turn it was done in does nothing.
    let once = resolve_stack(&option(&asked, P0, 1));
    assert!(once.pending.is_none());
    assert_eq!(counters(&once, leo), 1);
    let again = play(&once, P0, &RAISE_THE_ALARM, vec![]);
    assert!(again.stack.is_empty());

    let s = use_ability(&once, P0, &LEONARDO_THE_BALANCE, "gain menace", vec![]);
    let s = resolve_top(&s.unwrap());
    for keyword in [Keyword::Menace, Keyword::Trample, Keyword::Lifelink] {
        assert!(s.has_keyword(leo, keyword));
    }
}

/// Endless Foot Assault: squad copies it as it enters; each one makes a
/// tapped, attacking Ninja whenever you attack.
#[test]
fn endless_foot_assault_brings_a_squad() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[ENDLESS_FOOT_ASSAULT]),
        P0,
    )
    .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Repeatable {
            instance: 0,
            times: 1,
        }],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &ENDLESS_FOOT_ASSAULT, vec![], payment);
    let s = resolve_stack(&s);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert_eq!(s.stack.len(), 2, "itself and its copy");
    let s = resolve_stack(&s);
    let ninjas = s.objects_matching(&ObjectFilter::creature().token(true), P0, None);
    assert_eq!(ninjas.len(), 2);
    for id in ninjas {
        let o = s.object(id).unwrap();
        assert!(o.tapped);
        assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    }
}
