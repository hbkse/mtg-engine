//! Behaviour tests for the multicolor cards of the Jurassic World Collection
//! (REX): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this subtype the player controls.
fn count_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p)
        .filter(|o| s.characteristics(o.id).unwrap().has_subtype(subtype))
        .count()
}

/// Resolves the stack until it's empty or something is asked.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Compy Swarm: "create a tapped token that's a copy of this creature", only
/// if a creature died this turn.
#[test]
fn compy_swarm_copies_itself_tapped_when_a_creature_died() {
    for died in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[COMPY_SWARM])
            .counters(P0, &COMPY_SWARM, CounterKind::PlusOnePlusOne, 1)
            .creature_died_this_turn(died)
            .build();
        let me = bf(&s, P0, &COMPY_SWARM);
        let s = through_end_step(&s);
        let token = s
            .permanents()
            .find(|o| o.id != me && o.controller == P0)
            .map(|o| o.id);
        assert_eq!(token.is_some(), died);
        if let Some(token) = token {
            assert_eq!(pt(&s, token), (2, 2), "not its counters");
            assert!(s.object(token).unwrap().tapped);
            assert_eq!(s.characteristics(token).unwrap().name, "Compy Swarm");
        }
    }
}

/// Ruling: gone in response, it's copied as it last was.
#[test]
fn compy_swarm_gone_is_copied_as_it_last_was() {
    let s = Scenario::new()
        .battlefield(P0, &[COMPY_SWARM])
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[MOUNTAIN])
        .creature_died_this_turn(true)
        .build();
    let me = bf(&s, P0, &COMPY_SWARM);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(me)],
        Payment::tap(&[bf(&s, P0, &MOUNTAIN)]),
    ));
    assert!(s.find_on_battlefield(P0, &COMPY_SWARM).is_none());
    let s = resolve_top(&s);
    assert_eq!(count_type(&s, P0, "Dinosaur"), 1);
}

/// Ellie and Alan: "Discover X, where X is the mana value of the exiled
/// card": Hill Giant's 4 finds a card with mana value 4 or less.
#[test]
fn ellie_and_alan_discover_the_exiled_cards_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[ELLIE_AND_ALAN_PALEONTOLOGISTS])
        .graveyard(P0, &[HILL_GIANT, SHOCK])
        .library(P0, &[SERRA_ANGEL, FOREST, GIANT_SPIDER, GRIZZLY_BEARS])
        .build();
    let me = bf(&s, P0, &ELLIE_AND_ALAN_PALEONTOLOGISTS);
    let i = ability_index(&s, me, "Discover X");
    let exiling = |c: &OracleId| Payment {
        additional: vec![AdditionalCost::Exile(s.find_in_graveyard(P0, c).unwrap())],
        ..Payment::default()
    };
    assert!(activate(&s, P0, me, i, vec![], exiling(&SHOCK)).is_err());
    let s = resolve_top(&activate(&s, P0, me, i, vec![], exiling(&HILL_GIANT)).unwrap());
    let spider = exiled(&s, &GIANT_SPIDER);
    let cast = settle(&cast_from(&s, P0, spider, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &GIANT_SPIDER).is_some());
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_hand(P0, &GIANT_SPIDER).is_some());
}

/// Grim Giganotosaurus: {1} less for each creature with power 4 or greater
/// your opponents control; monstrous, it destroys everything else that's an
/// artifact or a creature.
#[test]
fn grim_giganotosaurus_becomes_monstrous_for_less() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GRIM_GIGANOTOSAURUS, CRAW_WURM, SOL_RING, GLORIOUS_ANTHEM],
        )
        .battlefield(P1, &[CRAW_WURM, SERRA_ANGEL, GRIZZLY_BEARS, ORNITHOPTER])
        .mana(P0, ManaType::Black, 9)
        .mana(P0, ManaType::Green, 1)
        .build();
    let me = bf(&s, P0, &GRIM_GIGANOTOSAURUS);
    let mut short = s.clone();
    short.players[0].mana_pool = ManaPool::default();
    short.players[0].mana_pool.add(ManaType::Black, 8);
    short.players[0].mana_pool.add(ManaType::Green, 1);
    assert!(use_ability(&short, P0, &GRIM_GIGANOTOSAURUS, "Monstrosity", vec![]).is_err());
    let s = use_ability(&s, P0, &GRIM_GIGANOTOSAURUS, "Monstrosity", vec![]).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{10}}{{B}}{{G}} less 2");
    let s = settle(&s);
    assert_eq!(plus_counters(&s, me), 10);
    assert!(is_monstrous(&s, me));
    let left: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    assert_eq!(left.len(), 2);
    assert!(left.contains(&me) && s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
}

/// Henry Wu on the battlefield and a Human cast, its exploit sacrificing
/// `sacrificed`.
fn wu_exploits(sacrificed: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[HENRY_WU_INGEN_GENETICIST, HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[SAVANNAH_LIONS, ELITE_VANGUARD])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &ELITE_VANGUARD, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "exploit");
    let s = resolve_top(&s);
    settle(&choose(&s, P0, vec![bf(&s, P0, sacrificed)]))
}

/// Henry Wu: other Humans have exploit; exploiting a non-Human draws a card,
/// and one with power 3 or greater makes a Treasure too; a Human, neither.
#[test]
fn henry_wu_rewards_exploiting_non_humans() {
    for (sacrificed, drawn, treasures) in [
        (HILL_GIANT, 1, 1),
        (GRIZZLY_BEARS, 1, 0),
        (ELITE_VANGUARD, 0, 0),
        (HENRY_WU_INGEN_GENETICIST, 0, 0),
    ] {
        let s = wu_exploits(&sacrificed);
        assert!(s.find_in_graveyard(P0, &sacrificed).is_some());
        assert_eq!(s.player(P0).hand.len(), 1 + drawn, "{sacrificed}");
        assert_eq!(count_type(&s, P0, "Treasure"), treasures, "{sacrificed}");
    }
}

/// He has it himself; a creature that isn't Human doesn't; it's a "may".
#[test]
fn henry_wu_exploits_himself_and_only_humans_do() {
    let s = Scenario::new()
        .hand(P0, &[HENRY_WU_INGEN_GENETICIST, SAVANNAH_LIONS])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HENRY_WU_INGEN_GENETICIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let giant = bf(&s, P0, &HILL_GIANT);
    let sacrificed = settle(&choose(&s, P0, vec![giant]));
    assert_eq!(count_type(&sacrificed, P0, "Treasure"), 1);
    let mut kept = settle(&choose(&s, P0, vec![]));
    assert!(kept.find_on_battlefield(P0, &HILL_GIANT).is_some());
    kept.players[0].mana_pool.add(ManaType::White, 1);
    let s = resolve_top(&cast(
        &kept,
        P0,
        &SAVANNAH_LIONS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "a Cat");
}

/// Indominus Rex cast from a hand with these cards; the state asking which
/// to discard.
fn indominus(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[INDOMINUS_REX_ALPHA])
        .hand(P0, hand)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P0, 10)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &INDOMINUS_REX_ALPHA,
        vec![],
        Payment::from_pool(),
    ))
}

fn named_counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(name.to_string()))
}

/// Indominus Rex: one counter of each kind for the cards discarded (ruling),
/// and a card for each counter.
#[test]
fn indominus_rex_gets_a_counter_for_each_keyword_discarded() {
    let s = indominus(&[
        SERRA_ANGEL,
        SKY_TERROR,
        GRIZZLY_BEARS,
        SHOCK,
        COLOSSAL_DREADMAW,
    ]);
    let id = |c: &OracleId| s.find_in_hand(P0, c).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![id(&SHOCK)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "creature cards"
    );
    // Flying and vigilance, flying and menace, nothing: three counters.
    let done = choose(
        &s,
        P0,
        vec![id(&SERRA_ANGEL), id(&SKY_TERROR), id(&GRIZZLY_BEARS)],
    );
    let rex = bf(&done, P0, &INDOMINUS_REX_ALPHA);
    for (keyword, name) in [
        (Keyword::Flying, "flying"),
        (Keyword::Vigilance, "vigilance"),
        (Keyword::Menace, "menace"),
    ] {
        assert_eq!(named_counters(&done, rex, name), 1, "{name}");
        assert!(done.has_keyword(rex, keyword));
    }
    assert!(!done.has_keyword(rex, Keyword::Trample), "not discarded");
    assert!(done.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(done.player(P0).hand.len(), 2);
    let done = settle(&done);
    assert_eq!(done.player(P0).hand.len(), 5);
    // None: no counters, no cards.
    let none = settle(&choose(&s, P0, vec![]));
    assert_eq!(none.player(P0).hand.len(), 5);
    let rex = bf(&none, P0, &INDOMINUS_REX_ALPHA);
    assert!(!none.has_keyword(rex, Keyword::Flying));
}

/// Every other keyword it names.
#[test]
fn indominus_rex_looks_for_every_keyword() {
    for (card, counters) in [
        (
            ZETALPA_PRIMAL_DAWN,
            &[
                "flying",
                "double strike",
                "vigilance",
                "trample",
                "indestructible",
            ][..],
        ),
        (YOUTHFUL_KNIGHT, &["first strike"]),
        (TYPHOID_RATS, &["deathtouch"]),
        (SLIPPERY_BOGLE, &["hexproof"]),
        (NEST_ROBBER, &["haste"]),
        (CHILD_OF_NIGHT, &["lifelink"]),
        (GIANT_SPIDER, &["reach"]),
        // Rule 702.11e: hexproof from black.
        (KNIGHT_OF_GRACE, &["first strike", "hexproof"]),
    ] {
        let s = indominus(std::slice::from_ref(&card));
        let s = choose(&s, P0, vec![s.find_in_hand(P0, &card).unwrap()]);
        let rex = bf(&s, P0, &INDOMINUS_REX_ALPHA);
        for name in counters {
            assert_eq!(named_counters(&s, rex, name), 1, "{card} {name}");
        }
        let s = settle(&s);
        assert_eq!(s.player(P0).hand.len(), counters.len(), "{card}");
    }
}

/// Ruling: gone as the trigger resolves, its counters as it last existed.
#[test]
fn indominus_rex_gone_still_draws_for_its_counters() {
    let s = indominus(&[SERRA_ANGEL, MURDER]);
    let mut s = choose(&s, P0, vec![s.find_in_hand(P0, &SERRA_ANGEL).unwrap()]);
    s.players[0].mana_pool.add(ManaType::Black, 3);
    let rex = bf(&s, P0, &INDOMINUS_REX_ALPHA);
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(rex)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &INDOMINUS_REX_ALPHA).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Indoraptor: bloodthirst X: the damage the opponent was dealt this turn.
#[test]
fn indoraptor_enters_with_the_damage_dealt_to_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[INDORAPTOR_THE_PERFECT_HYBRID, LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let mut s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    s.players[0].mana_pool = ManaPool::default();
    s.players[0].mana_pool.add(ManaType::Red, 2);
    s.players[0].mana_pool.add(ManaType::Green, 1);
    let s = settle(&cast(
        &s,
        P0,
        &INDORAPTOR_THE_PERFECT_HYBRID,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &INDORAPTOR_THE_PERFECT_HYBRID)), (6, 4));
}

/// Enrage: the opponent sacrifices a nontoken creature or takes damage
/// equal to its power, as it last existed when the damage killed it.
#[test]
fn indoraptor_enrage_asks_for_a_nontoken_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[INDORAPTOR_THE_PERFECT_HYBRID])
        .counters(
            P0,
            &INDORAPTOR_THE_PERFECT_HYBRID,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = bf(&s, P0, &INDORAPTOR_THE_PERFECT_HYBRID);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &INDORAPTOR_THE_PERFECT_HYBRID)
            .is_none()
    );
    let s = resolve_top(&s);
    assert_eq!(s.pending.as_ref().map(|d| d.player()), Some(P1));
    let paid = choose(&s, P1, vec![bf(&s, P1, &GRIZZLY_BEARS)]);
    assert!(paid.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(paid.player(P1).life, 20);
    let refused = choose(&s, P1, vec![]);
    assert_eq!(refused.player(P1).life, 16);
}

/// With only a token to sacrifice, the damage is dealt.
#[test]
fn indoraptor_enrage_doesnt_take_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[INDORAPTOR_THE_PERFECT_HYBRID])
        .hand(P1, &[RAISE_THE_ALARM])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::White, 2)
        .build();
    let me = bf(&s, P0, &INDORAPTOR_THE_PERFECT_HYBRID);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(me)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(count_type(&s, P1, "Soldier"), 2);
}

/// Permission Denied: counters a noncreature spell; its controller can cast
/// only creature spells for the rest of the turn.
#[test]
fn permission_denied_counters_and_locks_noncreature_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[PERMISSION_DENIED, SHOCK])
        .hand(P1, &[DIVINATION, SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let creature = {
        let mut s = s.clone();
        s.players[1].mana_pool.add(ManaType::Green, 2);
        let s = act(
            &cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()),
            GameAction::pass(P1),
        );
        try_cast(
            &s,
            P0,
            &PERMISSION_DENIED,
            vec![Target::Object(spell_at(&s, 0))],
            Payment::from_pool(),
        )
    };
    assert!(creature.is_err(), "a noncreature spell");
    let s = act(
        &cast(&s, P1, &DIVINATION, vec![], Payment::from_pool()),
        GameAction::pass(P1),
    );
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &PERMISSION_DENIED,
        vec![Target::Object(spell_at(&s, 0))],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &DIVINATION).is_some());
    s.players[1].mana_pool.add(ManaType::Red, 1);
    s.players[1].mana_pool.add(ManaType::Green, 2);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let after = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let after = act(&after, GameAction::pass(P1));
    cast(
        &after,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
}

/// Ravenous Tyrannosaurus: devour 3.
#[test]
fn ravenous_tyrannosaurus_devours() {
    let s = Scenario::new()
        .hand(P0, &[RAVENOUS_TYRANNOSAURUS])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_TYRANNOSAURUS,
        vec![],
        Payment::from_pool(),
    ));
    let food = vec![bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = choose(&s, P0, food);
    assert_eq!(pt(&s, bf(&s, P0, &RAVENOUS_TYRANNOSAURUS)), (12, 12));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Its attack: damage equal to its power to another creature, the excess to
/// that creature's controller; up to one, never itself.
#[test]
fn ravenous_tyrannosaurus_deals_excess_damage_to_the_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_TYRANNOSAURUS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let me = bf(&s, P0, &RAVENOUS_TYRANNOSAURUS);
    let s = attack(&at_declare_attackers(&s), P0, &[me], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(me)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let hit = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(hit.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(hit.player(P1).life, 17);
    let none = settle(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P1).life, 20);
}

/// Swooping Pteranodon: the creature is yours until end of turn, untapped,
/// flying and hasty; at the next end step a land deals 3 damage to it.
#[test]
fn swooping_pteranodon_takes_a_creature_and_drops_it_on_a_land() {
    let s = Scenario::new()
        .hand(P0, &[SWOOPING_PTERANODON])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 1)
        .unknown_library(P1, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWOOPING_PTERANODON,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let o = s.object(giant).unwrap();
    assert!(o.controller == P0 && !o.tapped);
    assert!(s.has_keyword(giant, Keyword::Flying) && s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let island = bf(&s, P1, &ISLAND);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "target land"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(island)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// It triggers for another Dinosaur with flying, not for one without it;
/// what survives the fall goes back to its controller.
#[test]
fn swooping_pteranodon_triggers_for_flying_dinosaurs() {
    let s = Scenario::new()
        .hand(P0, &[SKY_TERROR, NEST_ROBBER, WIND_DRAKE])
        .battlefield(P0, &[SWOOPING_PTERANODON, FOREST])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P1, 3)
        .build();
    for card in [&NEST_ROBBER, &WIND_DRAKE] {
        let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
        assert!(s.stack.is_empty() && s.pending.is_none(), "{card}");
    }
    let mut s = s;
    s.players[0].mana_pool = ManaPool::default();
    s.players[0].mana_pool.add(ManaType::Red, 1);
    s.players[0].mana_pool.add(ManaType::White, 1);
    let s = resolve_top(&cast(&s, P0, &SKY_TERROR, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bf(&s, P1, &CRAW_WURM))])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    let wurm = bf(&s, P0, &CRAW_WURM);
    assert_eq!(s.object(wurm).unwrap().damage, 3);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_some());
}

/// Blue, Loyal Raptor: other Dinosaurs of yours enter with one counter of each
/// kind she has; not other creatures.
#[test]
fn blue_teaches_the_pack() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[BLUE_LOYAL_RAPTOR])
            .counters(P0, &BLUE_LOYAL_RAPTOR, CounterKind::PlusOnePlusOne, 2)
            .counters(
                P0,
                &BLUE_LOYAL_RAPTOR,
                CounterKind::Named("haste".into()),
                1,
            )
            .hand(P0, &[COLOSSAL_DREADMAW, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = play(&s, P0, &COLOSSAL_DREADMAW, vec![]);
    let maw = bf(&s, P0, &COLOSSAL_DREADMAW);
    assert_eq!(
        (plus_counters(&s, maw), named_counters(&s, maw, "haste")),
        (1, 1)
    );
    assert!(s.has_keyword(maw, Keyword::Haste));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Owen Grady, Raptor Trainer: finds Blue for the player who wants her, and
/// trains any Dinosaur with the counter you choose.
#[test]
fn owen_grady_trains_dinosaurs() {
    let s = Scenario::new()
        .hand(P0, &[OWEN_GRADY_RAPTOR_TRAINER])
        .library(P0, &[BLUE_LOYAL_RAPTOR])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = play(&s, P0, &OWEN_GRADY_RAPTOR_TRAINER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let s = option(&s, P0, 1);
    let blue = find_in_library(&s, P0, &BLUE_LOYAL_RAPTOR).unwrap();
    let s = choose(&s, P0, vec![blue]);
    assert!(s.find_in_hand(P0, &BLUE_LOYAL_RAPTOR).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[OWEN_GRADY_RAPTOR_TRAINER, GRIZZLY_BEARS])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .build();
    let train = |id| {
        let targets = vec![Target::Object(id)];
        use_ability(
            &s,
            P0,
            &OWEN_GRADY_RAPTOR_TRAINER,
            "Put your choice",
            targets,
        )
    };
    assert!(train(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    let maw = bf(&s, P1, &COLOSSAL_DREADMAW);
    let s = option(&resolve_top(&train(maw).unwrap()), P0, 1);
    assert_eq!(named_counters(&s, maw, "menace"), 1);
    assert!(s.has_keyword(maw, Keyword::Menace));
}

/// Ian Malcolm, Chaotician: each player's second draw in a turn exiles their
/// top card; on their own turn a player may cast one spell from among those
/// they don't own, with any mana.
#[test]
fn ian_malcolm_spreads_chaos() {
    let draw = CardDefinition::sorcery(OracleId::new("test-draw"), "Test Draw", "{0}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(3),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[IAN_MALCOLM_CHAOTICIAN, FOREST, FOREST])
        .battlefield(P1, &[SWAMP, SWAMP])
        .library(P0, &[FOREST, FOREST, FOREST, SHOCK])
        .library(P1, &[FOREST, FOREST, FOREST, DARK_RITUAL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .card_in_hand(P0, draw)
        .build();
    let card = s.find_in_hand_named(P0, "Test Draw").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 2, "one for each player");
    let s = resolve_stack(&s);
    let (shock, ritual) = (exiled(&s, &SHOCK), exiled(&s, &DARK_RITUAL));
    let me = vec![Target::Player(P0)];
    let forest = bf(&s, P0, &FOREST);
    let pay = Payment::tap(&[forest]);
    assert!(
        cast_from(&s, P0, shock, me.clone(), pay.clone()).is_err(),
        "their own card"
    );
    let cast = cast_from(&s, P0, ritual, vec![], pay).unwrap();
    assert_eq!(cast.stack.len(), 1);
    // The other player only on their own turn.
    let swamp = Payment::tap(&[bf(&s, P1, &SWAMP)]);
    let waiting = act(&s, GameAction::pass(P0));
    assert!(cast_from(&waiting, P1, shock, me.clone(), swamp.clone()).is_err());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&cast_from(&s, P1, shock, me, swamp).unwrap());
    assert_eq!(s.player(P0).life, 18);
}
