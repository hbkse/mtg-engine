//! Behaviour tests for the red Eldritch Moon (EMN) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cast_modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Borrowed Hostility: both modes cost {R}{3}: +3/+0 and first strike.
#[test]
fn borrowed_hostility_both_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BORROWED_HOSTILITY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = vec![Target::Object(bears), Target::Object(bears)];
    let s = cast_modes(&s, &BORROWED_HOSTILITY, vec![0, 1], t).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Collective Defiance: the wheel draws as many as were discarded; 4 to a
/// creature, 3 to the opponent; {1}{R}{R} + {1} + {1}.
#[test]
fn collective_defiance_all_three_modes() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[COLLECTIVE_DEFIANCE])
        .hand(P1, &[FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_modes(
        &s,
        &COLLECTIVE_DEFIANCE,
        vec![0, 1, 2],
        vec![
            Target::Player(P1),
            Target::Object(giant),
            Target::Player(P1),
        ],
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 3, "two Forests and the Giant");
    assert_eq!(s.player(P1).hand.len(), 2, "two Islands drawn");
    assert_eq!(s.player(P1).life, 17);
}

/// Savage Alliance: trample for a player's creatures, 2 to a creature and
/// 1 to each creature an opponent controls.
#[test]
fn savage_alliance_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[SAVAGE_ALLIANCE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast_modes(
        &s,
        &SAVAGE_ALLIANCE,
        vec![0, 1, 2],
        vec![
            Target::Player(P0),
            Target::Object(giant),
            Target::Player(P1),
        ],
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "2 + 1");
}

/// Mirrorwing Dragon: a spell its controller casts targeting only it is
/// copied for each other creature that player controls.
#[test]
fn mirrorwing_dragon_copies_for_its_controllers_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRORWING_DRAGON, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let dragon = bf(&s, P0, &MIRRORWING_DRAGON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the spell and one copy");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.power(dragon), Some(7));
    assert_eq!(s.power(bears), Some(5));
    assert_eq!(s.power(lions), Some(2));
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    resolve_top(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Discards `card` from P0's hand with the test discarder (`sc` has the
/// hand and mana) and resolves the madness trigger: the cast is offered.
fn discard_for_madness(sc: Scenario, card: &OracleId) -> GameState {
    let s = sc.permanent(P0, discarder()).build();
    let c = s.find_in_hand(P0, card).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(
        &s,
        P0,
        d,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(c)],
            ..Payment::default()
        },
    )
    .unwrap();
    resolve_top(&s)
}

/// Casts the card offered by the pending madness decision for its madness
/// cost.
fn cast_madness(s: &GameState, targets: Vec<Target>) -> GameState {
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("no madness offer: {other:?}"),
    };
    let payment = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    act(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(payment)
            .build(),
    )
}

#[test]
fn abandon_reason_gives_two_creatures_plus_one_and_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[ABANDON_REASON])
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &ABANDON_REASON,
            bears.iter().map(|b| obj(*b)).collect(),
            Payment::from_pool()
        )
        .is_err(),
        "up to two"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABANDON_REASON,
        vec![obj(bears[0]), obj(bears[1])],
        Payment::from_pool(),
    ));
    for b in &bears[..2] {
        assert_eq!(s.power(*b), Some(3));
        assert!(s.has_keyword(*b, Keyword::FirstStrike));
    }
    assert_eq!(s.power(bears[2]), Some(2));
}

#[test]
fn the_madness_spells_cast_for_their_madness_costs() {
    // Abandon Reason {1}{R}.
    let sc = Scenario::new()
        .hand(P0, &[ABANDON_REASON])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2);
    let s = discard_for_madness(sc, &ABANDON_REASON);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_all(&cast_madness(&s, vec![obj(bear)]));
    assert_eq!(s.power(bear), Some(3));
    // Alchemist's Greeting {1}{R}: 4 damage.
    let sc = Scenario::new()
        .hand(P0, &[ALCHEMISTS_GREETING])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .mana(P0, ManaType::Red, 2);
    let s = discard_for_madness(sc, &ALCHEMISTS_GREETING);
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_all(&cast_madness(&s, vec![obj(m)]));
    assert!(in_gy(&s, P1, &CANYON_MINOTAUR));
    // Distemper of the Blood {R}.
    let sc = Scenario::new()
        .hand(P0, &[DISTEMPER_OF_THE_BLOOD])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1);
    let s = discard_for_madness(sc, &DISTEMPER_OF_THE_BLOOD);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_all(&cast_madness(&s, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Trample));
    // Insatiable Gorgers {3}{R} and Stromkirk Occultist {1}{R}.
    for (card, mana) in [(INSATIABLE_GORGERS, 4), (STROMKIRK_OCCULTIST, 2)] {
        let sc =
            Scenario::new()
                .hand(P0, std::slice::from_ref(&card))
                .mana(P0, ManaType::Red, mana);
        let s = discard_for_madness(sc, &card);
        let s = resolve_all(&cast_madness(&s, vec![]));
        assert!(s.find_on_battlefield(P0, &card).is_some());
    }
}

#[test]
fn alchemists_greeting_deals_four() {
    let s = Scenario::new()
        .hand(P0, &[ALCHEMISTS_GREETING])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .mana(P0, ManaType::Red, 5)
        .build();
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALCHEMISTS_GREETING,
        vec![obj(m)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &CANYON_MINOTAUR));
}

#[test]
fn assembled_alphas_hit_the_creature_and_its_controller_when_blocking_or_blocked() {
    // Blocking.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASSEMBLED_ALPHAS])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let a = bf(&s, P0, &ASSEMBLED_ALPHAS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&attack(&s, P1, &[bear], P0), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, a, bear);
    let s = resolve_top(&s);
    assert!(in_gy(&s, P1, &BEAR_CUB), "3 damage kills the Bear");
    assert_eq!(life(&s, P1), 17);
    // Becoming blocked.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASSEMBLED_ALPHAS])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let a = bf(&s, P0, &ASSEMBLED_ALPHAS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&attack(&s, P0, &[a], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, a);
    let s = resolve_top(&s);
    assert!(in_gy(&s, P1, &BEAR_CUB));
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn bedlam_reveler_costs_less_and_refreshes_your_hand() {
    let s = Scenario::new()
        .hand(P0, &[BEDLAM_REVELER, ISLAND, ISLAND])
        .graveyard(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, BURN_FROM_WITHIN, BEAR_CUB],
        )
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    // Three instants and sorceries in the graveyard: {5}{R}{R}... {3}{R}{R}.
    let s = resolve_top(&cast(&s, P0, &BEDLAM_REVELER, vec![], Payment::from_pool()));
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &BEDLAM_REVELER).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 6, "two discards added");
}

#[test]
fn blood_mist_gives_double_strike_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_MIST, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn bold_impaler_and_brazen_wolves_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[BOLD_IMPALER])
        .mana(P0, ManaType::Red, 6)
        .build();
    let b = bf(&s, P0, &BOLD_IMPALER);
    let i = ability_index(&s, b, "+2/+0");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(b), Some(5));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRAZEN_WOLVES])
        .build();
    let w = bf(&s, P0, &BRAZEN_WOLVES);
    let s = resolve_top(&attack(&s, P0, &[w], P1));
    assert_eq!((s.power(w), s.toughness(w)), (Some(4), Some(3)));
}

#[test]
fn conduit_of_storms_adds_mana_after_attacking_and_transforms() {
    let setup = |back: bool| {
        let sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if back {
            sc.battlefield_transformed(P0, &[CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL])
        } else {
            sc.battlefield(P0, &[CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL])
        }
        .build()
    };
    for (back, color, n) in [(false, ManaType::Red, 1), (true, ManaType::Colorless, 2)] {
        let s = setup(back);
        let c = bf(&s, P0, &CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL);
        let s = resolve_all(&attack(&s, P0, &[c], P1));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
        });
        let s = resolve_all(&s);
        assert_eq!(s.player(P0).mana_pool.get(color), n, "back: {back}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let c = bf(&s, P0, &CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL);
    let i = ability_index(&s, c, "Transform");
    let s = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(c), s.toughness(c)), (Some(5), Some(4)));
}

#[test]
fn deranged_whelp_and_falkenrath_reaver() {
    let s = Scenario::new()
        .battlefield(P0, &[DERANGED_WHELP, FALKENRATH_REAVER])
        .build();
    let w = bf(&s, P0, &DERANGED_WHELP);
    assert!(s.has_keyword(w, Keyword::Menace));
    let r = bf(&s, P0, &FALKENRATH_REAVER);
    assert_eq!((s.power(r), s.toughness(r)), (Some(2), Some(2)));
}

#[test]
fn distemper_of_the_blood_pumps_and_tramples() {
    let s = Scenario::new()
        .hand(P0, &[DISTEMPER_OF_THE_BLOOD])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISTEMPER_OF_THE_BLOOD,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn furyblade_vampire_may_discard_for_plus_three() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[FURYBLADE_VAMPIRE])
            .hand(P0, &[ISLAND])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let go = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::EffectChoice { .. })) || !s.stack.is_empty()
        })
    };
    let s = go(&setup());
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let v = bf(&s, P0, &FURYBLADE_VAMPIRE);
    assert_eq!(s.power(v), Some(4));
    assert!(in_gy(&s, P0, &ISLAND));
    let s = go(&setup());
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.power(bf(&s, P0, &FURYBLADE_VAMPIRE)), Some(1));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn galvanic_bombardment_counts_copies_in_your_graveyard() {
    let sc = |yard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[GALVANIC_BOMBARDMENT])
            .graveyard(P0, yard)
            .battlefield(P1, &[CANYON_MINOTAUR])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = sc(&[]);
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GALVANIC_BOMBARDMENT,
        vec![obj(m)],
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&s, m), 2, "2 plus none");
    let s = sc(&[GALVANIC_BOMBARDMENT]);
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GALVANIC_BOMBARDMENT,
        vec![obj(m)],
        Payment::from_pool(),
    ));
    assert!(
        in_gy(&s, P1, &CANYON_MINOTAUR),
        "3 damage with one in the graveyard"
    );
}

#[test]
fn hanweir_garrison_creates_two_attacking_humans() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HANWEIR_GARRISON])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let g = bf(&s, P0, &HANWEIR_GARRISON);
    let s = resolve_all(&attack(&s, P0, &[g], P1));
    let humans = tokens_named(&s, P0, "Human Token");
    assert_eq!(humans.len(), 2);
    for h in humans {
        assert!(s.object(h).unwrap().tapped);
        assert!(s.object(h).unwrap().is_attacking());
        assert_eq!((s.power(h), s.toughness(h)), (Some(1), Some(1)));
    }
}

#[test]
fn hanweir_battlements_taps_gives_haste_and_melds_with_the_garrison() {
    let s = Scenario::new()
        .battlefield(P0, &[HANWEIR_BATTLEMENTS, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = bf(&s, P0, &HANWEIR_BATTLEMENTS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, b, "gains haste");
    let s = resolve_top(&activate(&s, P0, b, i, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::Haste));
    // Melding needs the Garrison.
    let s = Scenario::new()
        .battlefield(P0, &[HANWEIR_BATTLEMENTS, HANWEIR_GARRISON])
        .mana(P0, ManaType::Red, 5)
        .build();
    let b = bf(&s, P0, &HANWEIR_BATTLEMENTS);
    let i = ability_index(&s, b, "meld them");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    let t = bf(&s, P0, &HANWEIR_THE_WRITHING_TOWNSHIP);
    assert_eq!((s.power(t), s.toughness(t)), (Some(7), Some(4)));
    assert!(s.has_keyword(t, Keyword::Trample) && s.has_keyword(t, Keyword::Haste));
    assert!(s.find_on_battlefield(P0, &HANWEIR_GARRISON).is_none());
    // Without the Garrison, nothing melds.
    let s = Scenario::new()
        .battlefield(P0, &[HANWEIR_BATTLEMENTS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let b = bf(&s, P0, &HANWEIR_BATTLEMENTS);
    let i = ability_index(&s, b, "meld them");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &HANWEIR_BATTLEMENTS).is_some());
}

#[test]
fn hanweir_the_writhing_township_makes_two_eldrazi_horrors_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[HANWEIR_BATTLEMENTS, HANWEIR_GARRISON])
        .mana(P0, ManaType::Red, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let b = bf(&s, P0, &HANWEIR_BATTLEMENTS);
    let i = ability_index(&s, b, "meld them");
    let s = resolve_top(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    let s = to_attackers(&s);
    let t = bf(&s, P0, &HANWEIR_THE_WRITHING_TOWNSHIP);
    let s = resolve_all(&attack(&s, P0, &[t], P1));
    let horrors = tokens_named(&s, P0, "Eldrazi Horror Token");
    assert_eq!(horrors.len(), 2);
    for h in horrors {
        assert_eq!((s.power(h), s.toughness(h)), (Some(3), Some(2)));
        assert!(s.object(h).unwrap().is_attacking() && s.object(h).unwrap().tapped);
    }
}

#[test]
fn impetuous_devils_forces_a_block_and_is_sacrificed_at_the_end_step() {
    let wall = CardDefinition::creature(OracleId::new("test-wall"), "Wall", "{1}", &[], 0, 4);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IMPETUOUS_DEVILS])
        .permanent(P1, wall)
        .battlefield(P1, &[CANYON_MINOTAUR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let d = bf(&s, P0, &IMPETUOUS_DEVILS);
    let wall = s.find_on_battlefield_named(P1, "Wall").unwrap();
    let s = attack(&s, P0, &[d], P1);
    let s = choose_targets(&s, P0, vec![obj(wall)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // The Wall has to block, so declaring no blockers is refused.
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = block(&s, P1, wall, d);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert!(in_gy(&s, P0, &IMPETUOUS_DEVILS), "sacrificed");
}

#[test]
fn incendiary_flow_exiles_a_creature_it_damages_that_dies() {
    let s = Scenario::new()
        .hand(P0, &[INCENDIARY_FLOW])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .mana(P0, ManaType::Red, 2)
        .build();
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INCENDIARY_FLOW,
        vec![obj(m)],
        Payment::from_pool(),
    ));
    assert!(!in_gy(&s, P1, &CANYON_MINOTAUR));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Canyon Minotaur")
    );
    // Players take 3.
    let s = Scenario::new()
        .hand(P0, &[INCENDIARY_FLOW])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INCENDIARY_FLOW,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn insatiable_gorgers_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[INSATIABLE_GORGERS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn make_mischief_pings_and_makes_a_devil() {
    let s = Scenario::new()
        .hand(P0, &[MAKE_MISCHIEF])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAKE_MISCHIEF,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 19);
    assert_eq!(tokens_named(&s, P0, "Devil Token").len(), 1);
}

#[test]
fn nahiris_wrath_deals_the_discarded_mana_value_to_up_to_x_targets() {
    let s = Scenario::new()
        .hand(P0, &[NAHIRIS_WRATH, BEAR_CUB, HULKING_DEVIL])
        .battlefield(P1, &[CANYON_MINOTAUR, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let bear = bf(&s, P1, &BEAR_CUB);
    let my_bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let devil = s.find_in_hand(P0, &HULKING_DEVIL).unwrap();
    // X = 2: discard both cards (mana value 2 + 4); two targets.
    let wrath = s.find_in_hand(P0, &NAHIRIS_WRATH).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, wrath)
            .targets(vec![obj(m), obj(bear)])
            .x(2)
            .payment(Payment {
                additional: vec![
                    AdditionalCost::Discard(my_bear),
                    AdditionalCost::Discard(devil),
                ],
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert!(in_gy(&s, P1, &CANYON_MINOTAUR));
    assert!(in_gy(&s, P1, &BEAR_CUB));
    assert!(in_gy(&s, P0, &HULKING_DEVIL));
}

#[test]
fn otherworldly_outburst_makes_a_horror_when_the_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[OTHERWORLDLY_OUTBURST, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OTHERWORLDLY_OUTBURST,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3));
    let s = resolve_all(&bolt(&s, P0, obj(bear)));
    let horrors = tokens_named(&s, P0, "Eldrazi Horror Token");
    assert_eq!(horrors.len(), 1);
    assert_eq!(
        (s.power(horrors[0]), s.toughness(horrors[0])),
        (Some(3), Some(2))
    );
}

#[test]
fn prophetic_ravings_grants_haste_and_a_loot() {
    let s = Scenario::new()
        .hand(P0, &[PROPHETIC_RAVINGS, ISLAND])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROPHETIC_RAVINGS,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Haste));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let i = ability_index(&s, bear, "Discard a card");
    let s = activate(
        &s,
        P0,
        bear,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(island)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(in_gy(&s, P0, &ISLAND));
}

#[test]
fn shreds_of_sanity_returns_an_instant_and_a_sorcery_then_discards_and_exiles() {
    let s = Scenario::new()
        .hand(P0, &[SHREDS_OF_SANITY, ISLAND])
        .graveyard(P0, &[LIGHTNING_BOLT, BURN_FROM_WITHIN, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bolt_id = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let burn = s.find_in_graveyard(P0, &BURN_FROM_WITHIN).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHREDS_OF_SANITY,
            vec![obj(bear), Target::Unchosen],
            Payment::from_pool()
        )
        .is_err(),
        "an instant card"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHREDS_OF_SANITY,
        vec![obj(bolt_id), obj(burn)],
        Payment::from_pool(),
    ));
    // Then discard a card (two in hand now: the Bolt and the Sorcery... plus the Island).
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &BURN_FROM_WITHIN).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Shreds of Sanity")
    );
}

#[test]
fn smoldering_werewolf_pings_two_creatures_and_transforms() {
    let s = Scenario::new()
        .hand(P0, &[SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF])
        .battlefield(P1, &[BEAR_CUB, CANYON_MINOTAUR, HULKING_DEVIL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear), obj(m)]));
    assert_eq!(damage_on(&s, bear), 1);
    assert_eq!(damage_on(&s, m), 1);
    // Transform: Erupting Dreadwolf deals 2 damage to any target when attacking.
    let s = Scenario::new()
        .battlefield(P0, &[SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF])
        .mana(P0, ManaType::Red, 6)
        .build();
    let w = bf(&s, P0, &SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF);
    let i = ability_index(&s, w, "Transform");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(w), s.toughness(w)), (Some(6), Some(4)));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let w = bf(&s, P0, &SMOLDERING_WEREWOLF_ERUPTING_DREADWOLF);
    let s = attack(&s, P0, &[w], P1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn spreading_flames_divides_six_damage() {
    let s = Scenario::new()
        .hand(P0, &[SPREADING_FLAMES])
        .battlefield(P1, &[BEAR_CUB, CANYON_MINOTAUR])
        .mana(P0, ManaType::Red, 7)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPREADING_FLAMES,
        vec![obj(bear), obj(bear), obj(m), obj(m), obj(m), obj(m)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &BEAR_CUB));
    assert!(in_gy(&s, P1, &CANYON_MINOTAUR), "4 damage");
}

#[test]
fn stensia_banquet_hits_for_the_vampires_you_control_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[STENSIA_BANQUET])
        .battlefield(P0, &[FALKENRATH_REAVER, BOLD_IMPALER, BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STENSIA_BANQUET,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 18, "two Vampires");
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    // Not yourself.
    let s = Scenario::new()
        .hand(P0, &[STENSIA_BANQUET])
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &STENSIA_BANQUET,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn stensia_innkeeper_taps_a_land_that_stays_tapped() {
    let s = Scenario::new()
        .hand(P0, &[STENSIA_INNKEEPER])
        .battlefield(P1, &[MOUNTAIN])
        .battlefield(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let theirs = bf(&s, P1, &MOUNTAIN);
    let mine = bf(&s, P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STENSIA_INNKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(mine)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's land"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(theirs)]));
    assert!(s.object(theirs).unwrap().tapped);
    // Their next untap step: it stays tapped.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(theirs).unwrap().tapped, "doesn't untap");
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(!s.object(theirs).unwrap().tapped, "untaps later");
}

#[test]
fn stromkirk_occultist_exiles_the_top_card_to_play_after_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STROMKIRK_OCCULTIST])
        .library(P0, &[MOUNTAIN, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let o = bf(&s, P0, &STROMKIRK_OCCULTIST);
    assert!(s.has_keyword(o, Keyword::Trample));
    let s = attack(&s, P0, &[o], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 17);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Mountain")
    );
}

#[test]
fn vildin_pack_outcast_pumps_and_transforms_into_dronepack_kindred() {
    let s = Scenario::new()
        .battlefield(P0, &[VILDIN_PACK_OUTCAST_DRONEPACK_KINDRED])
        .mana(P0, ManaType::Red, 9)
        .build();
    let o = bf(&s, P0, &VILDIN_PACK_OUTCAST_DRONEPACK_KINDRED);
    let i = ability_index(&s, o, "+1/-1");
    let s = resolve_top(&activate(&s, P0, o, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(o), s.toughness(o)), (Some(5), Some(3)));
    let t = ability_index(&s, o, "Transform");
    let s = resolve_top(&activate(&s, P0, o, t, vec![], Payment::from_pool()).unwrap());
    // The +1/-1 lasts until end of turn: 5/7 with +1/-1.
    assert_eq!((s.power(o), s.toughness(o)), (Some(6), Some(6)));
    assert!(s.has_keyword(o, Keyword::Trample));
    let j = ability_index(&s, o, "+1/+0");
    let s = resolve_top(&activate(&s, P0, o, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(o), Some(7));
}

#[test]
fn weaver_of_lightning_pings_an_opponents_creature_when_you_cast_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[WEAVER_OF_LIGHTNING, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, HULKING_DEVIL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let w = bf(&s, P0, &WEAVER_OF_LIGHTNING);
    assert!(s.has_keyword(w, Keyword::Reach));
    let theirs = bf(&s, P1, &BEAR_CUB);
    // A creature spell doesn't trigger it.
    let s = resolve_all(&resolve_top(&cast(
        &s,
        P0,
        &HULKING_DEVIL,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(damage_on(&s, theirs), 0);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![obj(theirs)]);
    let s = resolve_all(&s);
    assert_eq!(damage_on(&s, theirs), 1);
}

/// Ruling: Shreds of Sanity may be cast with no targets (just to discard);
/// with no other card in hand, a returned card has to be the one discarded.
#[test]
fn shreds_of_sanity_works_with_one_or_no_target() {
    let s = Scenario::new()
        .hand(P0, &[SHREDS_OF_SANITY, ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHREDS_OF_SANITY,
        vec![Target::Unchosen, Target::Unchosen],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s
    } else {
        s.clone()
    };
    let island = s.find_in_hand(P0, &ISLAND);
    let s = match island {
        Some(i) => choose(&s, P0, vec![i]),
        None => s,
    };
    assert!(in_gy(&s, P0, &ISLAND), "the only card in hand is discarded");
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Shreds of Sanity")
    );
    // One target: with nothing else in hand the returned card is discarded.
    let s = Scenario::new()
        .hand(P0, &[SHREDS_OF_SANITY])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let b = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHREDS_OF_SANITY,
        vec![obj(b), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P0, &LIGHTNING_BOLT), "returned, then discarded");
}

/// Ruling: the mana is added whether or not Conduit of Storms is still on
/// the battlefield.
#[test]
fn conduit_of_storms_adds_its_mana_even_after_it_leaves() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = bf(&s, P0, &CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL);
    let s = resolve_all(&attack(&s, P0, &[c], P1));
    let s = resolve_all(&bolt(&s, P0, obj(c)));
    assert!(in_gy(&s, P0, &CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Ruling: Bedlam Reveler's reduction can't reduce its {R}{R}.
#[test]
fn bedlam_reveler_cant_cost_less_than_rr() {
    let yard = [LIGHTNING_BOLT; 10];
    let sc = |mana: u32| {
        Scenario::new()
            .hand(P0, &[BEDLAM_REVELER])
            .graveyard(P0, &yard)
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    assert!(try_cast(&sc(1), P0, &BEDLAM_REVELER, vec![], Payment::from_pool()).is_err());
    let s = resolve_all(&resolve_top(&cast(
        &sc(2),
        P0,
        &BEDLAM_REVELER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &BEDLAM_REVELER).is_some());
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "no cards in hand: just draws three"
    );
}

/// Spreading Flames: "6 damage divided as you choose among any number of
/// target creatures". Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total: it may be cast with no targets.
#[test]
fn spreading_flames_may_have_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[SPREADING_FLAMES])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 7)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPREADING_FLAMES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P0, &SPREADING_FLAMES), "it resolved");
    assert_eq!(s.object(bear).unwrap().damage, 0);
}
