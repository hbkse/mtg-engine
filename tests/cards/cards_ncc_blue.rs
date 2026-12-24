//! New Capenna Commander, blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cephalid Facetaker: until end of turn it's a copy of the target, but 1/4
/// and still unblockable; declining leaves it as it is.
#[test]
fn cephalid_facetaker_becomes_an_unblockable_copy_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CEPHALID_FACETAKER])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 5)
        .build();
    let taker = bf(&s, P0, &CEPHALID_FACETAKER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = advance_until(&s, |s| s.pending.is_some());
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(taker)],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err(), "another");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let no = option(&s, P0, 0);
    assert_eq!(no.object(taker).unwrap().card.name, "Cephalid Facetaker");
    assert!(!no.has_keyword(taker, Keyword::Flying));

    let yes = option(&s, P0, 1);
    assert!(yes.characteristics(taker).unwrap().has_name("Serra Angel"));
    assert_eq!(pt(&yes, taker), (1, 4));
    assert!(yes.has_keyword(taker, Keyword::Flying));
    let s = attack(&to_declare_attackers(&yes), P0, &[taker], P1);
    let blocked = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. })) || s.player(P1).life < 20
    });
    if blocked.pending.is_some() {
        assert!(try_declare_blocks(&blocked, P1, &[(angel, taker)]).is_err());
    }
    let next = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(!next.has_keyword(taker, Keyword::Flying));
}

/// Change of Plans: exactly X of your creatures connive one after the
/// other, then you choose which phase out.
#[test]
fn change_of_plans_connives_then_phases_out() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CHANGE_OF_PLANS])
        .library(P0, &[SHOCK, FOREST, ISLAND, ISLAND])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &CHANGE_OF_PLANS).unwrap();
    let cast_on = |targets: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.iter().map(|t| Target::Object(*t)).collect())
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_on(&[bears]).is_err(), "exactly X");
    assert!(cast_on(&[bears, angel]).is_err(), "you control");
    let mut s = resolve_top(&cast_on(&[bears, giant]).unwrap());
    // The first draws Shock, its only card, and discards it; the second a
    // Forest. Which goes first is asked if the engine asks it.
    while !matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) if candidates.contains(&bears)
    ) {
        let hand = s.player(P0).hand.clone();
        s = choose(&s, P0, vec![hand[0]]);
    }
    let counters = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(&s, bears) + counters(&s, giant), 1);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = choose(&s, P0, vec![giant]);
    assert!(s.object(giant).unwrap().phased_out.is_some());
    assert!(s.object(bears).unwrap().phased_out.is_none());
}

/// Flawless Forgery: the opponent's card is exiled and stays there; the
/// copy is cast free, or not at all.
#[test]
fn flawless_forgery_casts_a_copy_of_their_card() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .graveyard(P0, &[SHOCK])
        .hand(P0, &[FLAWLESS_FORGERY])
        .build();
    let refused = |p, c: &OracleId| {
        let id = s.find_in_graveyard(p, c).unwrap();
        let targets = vec![Target::Object(id)];
        try_cast(&s, P0, &FLAWLESS_FORGERY, targets, Payment::from_pool()).is_err()
    };
    assert!(refused(P0, &SHOCK) && refused(P1, &GRIZZLY_BEARS));
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = play(&s, P0, &FLAWLESS_FORGERY, vec![Target::Object(bolt)]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("cast the copy: {:?}", s.pending);
    };
    let s = resolve_top(&cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.exile.len(), 1);
    exiled(&s, &LIGHTNING_BOLT);
}

/// In Too Deep: no response but mana abilities; the creature becomes a
/// colorless Clue artifact with only "{2}, Sacrifice this artifact: Draw a
/// card", which its controller can use.
#[test]
fn in_too_deep_makes_a_clue_of_a_creature() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
        .hand(P0, &[IN_TOO_DEEP])
        .hand(P1, &[SHOCK])
        .unknown_library(P1, 3)
        .build();
    let (angel, ring) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &SOL_RING));
    let on = |id| {
        let targets = vec![Target::Object(id)];
        try_cast(&s, P0, &IN_TOO_DEEP, targets, Payment::from_pool())
    };
    assert!(on(ring).is_err());
    let s = act(&on(angel).unwrap(), GameAction::pass(P0));
    let shock = try_cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert!(shock.is_err(), "split second");
    let s = act(&s, GameAction::pass(P1));
    let now = s.characteristics(angel).unwrap();
    assert!(now.has_type(CardType::Artifact) && !now.has_type(CardType::Creature));
    assert_eq!(now.subtypes, ["Clue"]);
    assert!(now.colors.is_empty());
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let s = act(&s, GameAction::pass(P0));
    let draw = ability_index(&s, angel, "Draw a card");
    let s = activate(&s, P1, angel, draw, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &IN_TOO_DEEP).is_some());
}

/// Mask of the Schemer: connive X, the combat damage dealt.
#[test]
fn mask_of_the_schemer_connives_the_damage_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &MASK_OF_THE_SCHEMER, P0, &HILL_GIANT)
        .library(P0, &[SHOCK, FOREST, SHOCK, ISLAND])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&hit_unblocked(&s, giant));
    // Draws three, and has only those three to discard.
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(pt(&s, giant), (5, 5), "two nonland cards");
}

/// Shield Broker: the creature is yours until its shield counter is gone.
#[test]
fn shield_broker_keeps_the_creature_while_it_has_its_shield() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHIELD_BROKER, SHOCK])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let yours = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = play(&s, P0, &SHIELD_BROKER, vec![]);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![yours],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.object(giant).unwrap().controller, P0);
    // The damage is prevented, the counter removed.
    let s = play(&s, P0, &SHOCK, vec![Target::Object(giant)]);
    let giant = s.object(giant).unwrap();
    assert_eq!((giant.damage, giant.controller), (0, P1));
}

/// Sinister Concierge: exiled with the target, each with three time
/// counters and suspend, each owner's to count down; declined, neither moves.
#[test]
fn sinister_concierge_suspends_itself_and_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SINISTER_CONCIERGE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let concierge = Target::Object(bf(&s, P0, &SINISTER_CONCIERGE));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &SHOCK, vec![concierge]);
    let s = resolve_top(&choose_targets(&s, P0, vec![giant]));
    let no = option(&s, P0, 0);
    bf(&no, P1, &HILL_GIANT);
    assert!(no.find_in_graveyard(P0, &SINISTER_CONCIERGE).is_some());

    let s = option(&s, P0, 1);
    let time = |s: &GameState, c: &OracleId| {
        let id = exiled(s, c);
        s.object(id).unwrap().counter(&CounterKind::time())
    };
    let both = |s: &GameState| (time(s, &SINISTER_CONCIERGE), time(s, &HILL_GIANT));
    assert_eq!(both(&s), (3, 3));
    assert_eq!(
        s.objects_matching(&ObjectFilter::suspended(), P0, None)
            .len(),
        2
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(both(&s), (3, 2), "its owner's upkeep");
}

/// Storm of Forms: a copy for each kind of counter among your permanents,
/// each with a new target if you like.
#[test]
fn storm_of_forms_copies_itself_for_each_kind_of_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, ORNITHOPTER])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::shield(), 1)
        .counters(P0, &SOL_RING, CounterKind::shield(), 1)
        .counters(P1, &HILL_GIANT, CounterKind::Named("stun".into()), 1)
        .hand(P0, &[STORM_OF_FORMS])
        .build();
    let on = |c: &OracleId| vec![Target::Object(bf(&s, P1, c))];
    let s2 = cast(
        &s,
        P0,
        &STORM_OF_FORMS,
        on(&HILL_GIANT),
        Payment::from_pool(),
    );
    let s2 = resolve_top(&s2);
    let s2 = choose_targets(&s2, P0, on(&SERRA_ANGEL));
    let s2 = choose_targets(&s2, P0, on(&ORNITHOPTER));
    assert!(s2.pending.is_none());
    assert_eq!(s2.stack.len(), 3, "two kinds, two copies");
    let s2 = resolve_stack(&s2);
    assert_eq!(s2.player(P1).hand.len(), 3);
}

/// Swindler's Scheme: a revealed card that shares a card type counters the
/// spell, and its caster may cast the revealed card free; otherwise nothing.
#[test]
fn swindlers_scheme_swaps_a_spell_for_the_top_card() {
    let position = |top: &OracleId| {
        let s = plenty(Scenario::new(), P1)
            .active_player(P1)
            .battlefield(P0, &[SWINDLERS_SCHEME])
            .library(P0, &[top.clone(), FOREST])
            .hand(P1, &[HILL_GIANT])
            .build();
        let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
        resolve_top(&s)
    };
    let s = position(&GRIZZLY_BEARS);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.stack.len(), 1);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let kept = option(&s, P1, 0);
    assert!(find_in_library(&kept, P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_stack(&cast_from(&s, P1, bears, vec![], free()).unwrap());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.object(bears).unwrap().owner, P0);

    let s = option(&position(&SHOCK), P0, 1);
    assert!(s.pending.is_none());
    let s = resolve_stack(&s);
    bf(&s, P1, &HILL_GIANT);
    assert!(find_in_library(&s, P0, &SHOCK).is_some());
}

/// Aven Courier: a counter of the chosen kind, only on a permanent without
/// one of that kind.
#[test]
fn aven_courier_delivers_a_kind_of_counter() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_COURIER, SOL_RING, GRIZZLY_BEARS])
        .counters(P0, &SOL_RING, charge.clone(), 2)
        .step(Step::DeclareAttackers)
        .build();
    let on = |s: &GameState, c: &OracleId| s.object(bf(s, P0, c)).unwrap().counter(&charge);
    let s = attack(&s, P0, &[bf(&s, P0, &AVEN_COURIER)], P1);
    let given = |c: &OracleId| {
        let to = vec![Target::Object(bf(&s, P0, c))];
        let s = resolve_top(&choose_targets(&s, P0, to));
        match s.pending {
            Some(_) => choose(&s, P0, vec![bf(&s, P0, &SOL_RING)]),
            None => s,
        }
    };
    let bears = given(&GRIZZLY_BEARS);
    assert_eq!((on(&bears, &GRIZZLY_BEARS), on(&bears, &SOL_RING)), (1, 2));
    assert_eq!(on(&given(&SOL_RING), &SOL_RING), 2, "it has one already");
}

/// Skyway Robber escaped: hitting a player, it casts one artifact, instant or
/// sorcery card among the five exiled for it.
#[test]
fn skyway_robber_casts_what_it_escaped_with() {
    let s = Scenario::new()
        .graveyard(
            P0,
            &[
                SKYWAY_ROBBER,
                SHOCK,
                SOL_RING,
                GRIZZLY_BEARS,
                FOREST,
                ISLAND,
            ],
        )
        .exile(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let robber = s.find_in_graveyard(P0, &SKYWAY_ROBBER).unwrap();
    let rest = s.player(P0).graveyard.iter().copied();
    let paid = Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: rest
            .filter(|id| *id != robber)
            .map(AdditionalCost::Exile)
            .collect(),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, robber, vec![], paid).unwrap());
    let robber = bf(&s, P0, &SKYWAY_ROBBER);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = advance_until(&attack(&s, P0, &[robber], P1), |s| {
        s.player(P1).life == 17 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let free_cast = |s: &GameState, c: &OracleId, t| cast_from(s, P0, exiled(s, c), t, free());
    let face = || vec![Target::Player(P1)];
    assert!(free_cast(&s, &GRIZZLY_BEARS, vec![]).is_err());
    assert!(free_cast(&s, &LIGHTNING_BOLT, face()).is_err());
    let s = free_cast(&s, &SHOCK, face()).unwrap();
    assert!(free_cast(&s, &SOL_RING, vec![]).is_err(), "one spell");
    assert_eq!(resolve_stack(&s).player(P1).life, 15);
}
