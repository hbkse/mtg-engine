//! Commander 2021 (C21): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Audacious Reshapers: the artifact found is put onto the battlefield, the
/// rest on the bottom, and it deals damage for every card revealed.
#[test]
fn audacious_reshapers_dig_for_an_artifact() {
    let build = |library: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[AUDACIOUS_RESHAPERS, MEMNITE])
            .library(P0, library)
            .build()
    };
    let go = |s: &GameState| {
        let r = bf(s, P0, &AUDACIOUS_RESHAPERS);
        let i = ability_index(s, r, "Reveal cards");
        assert!(
            activate(s, P0, r, i, vec![], Payment::default()).is_err(),
            "an artifact is sacrificed"
        );
        let paid = sacrificing(bf(s, P0, &MEMNITE));
        resolve_top(&activate(s, P0, r, i, vec![], paid).unwrap())
    };
    let s = go(&build(&[FOREST, GRIZZLY_BEARS, SOL_RING, SHOCK]));
    bf(&s, P0, &SOL_RING);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.player(P0).library.first(),
        find_in_library(&s, P0, &SHOCK).as_ref()
    );
    // No artifact: every card is revealed, and none is put onto the battlefield.
    let s = go(&build(&[FOREST, GRIZZLY_BEARS]));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Battlemage's Bracers: haste, and {1} copies the equipped creature's
/// ability, with a new target if wanted; declining copies nothing.
#[test]
fn battlemages_bracers_copy_an_ability_for_one() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .attached(P0, &BATTLEMAGES_BRACERS, P0, &PRODIGAL_SORCERER)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tim = bf(&s, P0, &PRODIGAL_SORCERER);
    assert!(s.has_keyword(tim, Keyword::Haste));
    let i = ability_index(&s, tim, "1 damage");
    let s = activate(&s, P0, tim, i, vec![Target::Player(P1)], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let declined = resolve_stack(&pay(&s, P0, None));
    assert_eq!(declined.player(P1).life, 19);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Battlemage's Bracers: a mana ability isn't copied.
#[test]
fn battlemages_bracers_ignore_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .attached(P0, &BATTLEMAGES_BRACERS, P0, &LLANOWAR_ELVES)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = activate(&s, P0, elves, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Fiery Encore: the discarded nonland card's mana value as damage to a
/// creature or planeswalker; a land, or an empty hand, deals none, and a
/// card is drawn anyway.
#[test]
fn fiery_encore_deals_the_discarded_cards_mana_value() {
    let build = |hand: &[OracleId]| {
        let s = pool_for(
            Scenario::new()
                .hand(P0, &[FIERY_ENCORE])
                .hand(P0, hand)
                .library(P0, &[SHOCK, SHOCK])
                .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS]),
            P0,
            "{4}{R}",
        )
        .build();
        resolve_top(&cast(&s, P0, &FIERY_ENCORE, vec![], Payment::from_pool()))
    };
    // Storm: nothing cast before, no copy; its trigger resolves first.
    let s = resolve_top(&build(&[SERRA_ANGEL]));
    assert!(
        s.find_in_hand(P0, &SHOCK).is_some(),
        "drawn before the trigger"
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let player = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Player(P1)],
    };
    assert!(apply(&s, player, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "5 damage"
    );
    for hand in [vec![FOREST], vec![]] {
        let s = resolve_top(&build(&hand));
        assert!(s.stack.is_empty() && s.pending.is_none(), "{:?}", s.pending);
        assert!(s.find_in_hand(P0, &SHOCK).is_some());
    }
}

/// Fiery Encore: storm copies it for each spell cast before it.
#[test]
fn fiery_encore_has_storm() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SHOCK, FIERY_ENCORE])
            .library(P0, &[FOREST, FOREST, FOREST]),
        P0,
        "{4}{R}{R}",
    )
    .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = cast(&s, P0, &FIERY_ENCORE, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).library.len(), 1, "two draws");
}

/// Inferno Project: a +1/+1 counter for each mana of the instant and sorcery
/// cards in your graveyard, no other cards.
#[test]
fn inferno_project_enters_with_the_graveyards_mana_value() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[INFERNO_PROJECT])
            .graveyard(P0, &[DIVINATION, SHOCK, SERRA_ANGEL])
            .graveyard(P1, &[DIVINATION]),
        P0,
        "{6}{R}",
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFERNO_PROJECT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &INFERNO_PROJECT)), (4, 4));
}

/// Rousing Refrain: {R} for each card in the opponent's hand, kept as steps
/// end until end of turn, and it's exiled with three time counters, then
/// suspended.
#[test]
fn rousing_refrain_adds_lasting_mana_and_suspends_itself() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[ROUSING_REFRAIN])
            .unknown_hand(P1, 4)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{3}{R}{R}",
    )
    .build();
    assert!(
        try_cast(
            &s,
            P0,
            &ROUSING_REFRAIN,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &ROUSING_REFRAIN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
    let time = |s: &GameState| {
        s.object(exiled(s, &ROUSING_REFRAIN))
            .unwrap()
            .counter(&CounterKind::time())
    };
    assert_eq!(time(&s), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
    let s = resolve_top(&to_upkeep_trigger(&advance_until(&s, |s| {
        s.turn.number == 2
    })));
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
    assert_eq!(time(&s), 2);
}

/// Surge to Victory: X is the exiled card's mana value, and each creature of
/// yours that deals combat damage to a player lets you cast a copy free.
#[test]
fn surge_to_victory_pumps_and_copies_the_exiled_card() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SURGE_TO_VICTORY])
            .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{4}{R}{R}",
    )
    .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let dead = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SURGE_TO_VICTORY,
            vec![Target::Object(dead)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &SURGE_TO_VICTORY,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SERRA_ANGEL));
    assert_eq!((pt(&s, bears), pt(&s, angel)), ((3, 2), (5, 4)));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, angel], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(
        (s.player(P1).life, s.stack.len()),
        (12, 2),
        "one for each creature"
    );
    // Decline the first copy, cast the second.
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy: card, .. },
        ..
    }) = s.pending
    else {
        panic!("expected the copy to cast, got {:?}", s.pending)
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 9);
    exiled(&s, &LIGHTNING_BOLT);
}

/// Creative Technique: the only nonland card is revealed, exiled and may be
/// cast for free; declined, it stays exiled. The rest go back.
#[test]
fn creative_technique_casts_the_first_nonland_card() {
    let s = pool_for(Scenario::new(), P0, "{4}{R}")
        .hand(P0, &[CREATIVE_TECHNIQUE])
        .library(P0, &[FOREST, FOREST, LIGHTNING_BOLT, ISLAND])
        .library(P1, &[FOREST, GRIZZLY_BEARS])
        .build();
    let s = option(&play(&s, P0, &CREATIVE_TECHNIQUE, vec![]), P0, 0);
    assert_eq!(s.stack.len(), 1, "no copy");
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.player(P0).library.len(), 3);
    let t = option(&s, P0, 0);
    exiled(&t, &LIGHTNING_BOLT);
    assert!(t.stack.is_empty() && t.pending.is_none());
    let t = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(resolve_stack(&t).player(P1).life, 17);
    assert_eq!(t.player(P1).library.len(), 2, "the opponent did nothing");
}

/// Creative Technique: demonstrated, the opponent's copy resolves first and
/// uses their own library; a library with only lands finds nothing.
#[test]
fn creative_technique_demonstrated() {
    let s = pool_for(Scenario::new(), P0, "{4}{R}")
        .hand(P0, &[CREATIVE_TECHNIQUE])
        .library(P0, &[FOREST, LIGHTNING_BOLT, ISLAND])
        .library(P1, &[FOREST, GRIZZLY_BEARS])
        .build();
    let s = option(&play(&s, P0, &CREATIVE_TECHNIQUE, vec![]), P0, 1);
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, bears, vec![], free()).is_err());
    let s = resolve_top(&cast_from(&s, P1, bears, vec![], free()).unwrap());
    bf(&s, P1, &GRIZZLY_BEARS);
    // Your copy.
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    // The spell itself: only lands are left.
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty() && s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Radiant Performer: cast from the hand, it copies an ability (or a spell)
/// that targets a single permanent or player for each other one it could
/// target, and you control the copies; put onto the battlefield otherwise,
/// it does nothing.
#[test]
fn radiant_performer_copies_a_spell_or_ability_for_each_other_target() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[PRODIGAL_PYROMANCER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RADIANT_PERFORMER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let pyro = s.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ping = ability_index(&s, pyro, "1 damage");
    let at = vec![Target::Player(P0)];
    let s = activate(&s, P1, pyro, ping, at, Payment::default()).unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &RADIANT_PERFORMER, vec![], Payment::from_pool());
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Object(ability)]);
    }
    let s = resolve_top(&s);
    // P1, the Pyromancer, the Bears and the Performer itself.
    assert_eq!(s.stack.len(), 5);
    assert!(s.stack[1..].iter().all(|e| e.controller == P0));
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert!(s.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).is_none());
    assert_eq!(s.object(bears).unwrap().damage, 1);

    // Returned by another spell: it wasn't cast.
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, REANIMATE])
        .graveyard(P0, &[RADIANT_PERFORMER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = Target::Object(s.player(P0).graveyard[0]);
    let s = resolve_top(&cast(&s, P0, &REANIMATE, vec![card], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &RADIANT_PERFORMER).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}
