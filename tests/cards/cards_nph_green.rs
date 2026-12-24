//! Behaviour tests for the green New Phyrexia (NPH) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Chancellor of the Tangle: "You may reveal this card from your opening
/// hand. If you do, at the beginning of your first main phase of the
/// game, add {G}." Rulings: the opening hand is the hand after mulligans.
#[test]
fn chancellor_of_the_tangle_adds_g_in_the_first_main_phase() {
    let mut deck0: Vec<OracleId> = vec![CHANCELLOR_OF_THE_TANGLE];
    deck0.extend(vec![FOREST; 20]);
    let g = Game::new(&deck0, &[FOREST; 20]);
    let chancellor = g.hand(P0, &CHANCELLOR_OF_THE_TANGLE);
    let s = choose(&g.s, P0, vec![chancellor]);
    assert!(s.find_in_hand(P0, &CHANCELLOR_OF_THE_TANGLE).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.stack.len(), 1, "the delayed trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    // Not again on a later main phase.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}

/// Melira, Sylvok Outcast: "You can't get poison counters. Creatures you
/// control can't have -1/-1 counters put on them. Creatures your
/// opponents control lose infect." Rulings: an infect creature an
/// opponent controls deals regular damage to you (no poison) and to your
/// creatures (no -1/-1 counters).
#[test]
fn melira_sylvok_outcast_shuts_off_infect() {
    let s = Scenario::new()
        .battlefield(P0, &[MELIRA_SYLVOK_OUTCAST])
        .battlefield(P1, &[GLISTENER_ELF])
        .step(Step::PrecombatMain)
        .active_player(P1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let elf = s.find_on_battlefield(P1, &GLISTENER_ELF).unwrap();
    assert!(!s.has_keyword(elf, Keyword::Infect));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[elf], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).poison(), 0);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn life_payment(n: u32) -> Payment {
    Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    }
}

fn token_golems(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).unwrap().card.is_token
                && s.characteristics(*id).unwrap().has_subtype("Golem")
        })
        .collect()
}

/// Beast Within: "Destroy target permanent. Its controller creates a 3/3 green
/// Beast creature token."
#[test]
fn beast_within_gives_the_controller_a_beast() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SOL_RING])
        .hand(P0, &[BEAST_WITHIN, BEAST_WITHIN])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &BEAST_WITHIN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    let beast = |c: &GameState, p: PlayerId| {
        c.battlefield.iter().copied().find(|id| {
            let o = c.object(*id).unwrap();
            o.controller == p && o.card.is_token
        })
    };
    let theirs = beast(&c, P1).expect("P1 gets the Beast");
    assert_eq!((c.power(theirs), c.toughness(theirs)), (Some(3), Some(3)));
    assert!(beast(&c, P0).is_none());
    // Destroying your own permanent gives you the Beast.
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &BEAST_WITHIN,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )));
    assert!(beast(&c, P0).is_some());
}

/// Birthing Pod: "{1}{G/P}, {T}, Sacrifice a creature: Search your library for
/// a creature card with mana value equal to 1 plus the sacrificed creature's
/// mana value, put that card onto the battlefield, then shuffle. Activate only
/// as a sorcery."
#[test]
fn birthing_pod_finds_one_mana_value_higher() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRTHING_POD, SAVANNAH_LIONS])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let pod = s.find_on_battlefield(P0, &BIRTHING_POD).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, pod, "Search your library");
    let pay = Payment {
        phyrexian_life: 1,
        additional: vec![AdditionalCost::Sacrifice(lions)],
        ..Payment::from_pool()
    };
    let c = resolve_top(&activate(&s, P0, pod, i, vec![], pay).unwrap());
    assert_eq!(c.player(P0).life, 18);
    // Savannah Lions has mana value 1: only a mana value 2 creature is found.
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&c, P0, &HILL_GIANT).unwrap()]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let c = settle(&choose(&c, P0, vec![bears]));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(c.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
}

/// Birthing Pod: a token has mana value 0, so it finds a mana value 1 creature;
/// with no match the sacrifice is still paid.
#[test]
fn birthing_pod_with_a_token_and_with_no_match() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRTHING_POD, MYR_SIRE])
        .library(P0, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let pod = s.find_on_battlefield(P0, &BIRTHING_POD).unwrap();
    let sire = s.find_on_battlefield(P0, &MYR_SIRE).unwrap();
    let i = ability_index(&s, pod, "Search your library");
    // Myr Sire has mana value 2: nothing of mana value 3 is in the library.
    let c = settle(
        &activate(
            &s,
            P0,
            pod,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sire)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P0, &MYR_SIRE).is_none());
    assert_eq!(c.player(P0).library.len(), 2);
    // Only a sorcery-speed ability.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BIRTHING_POD, MYR_SIRE])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let pod = s.find_on_battlefield(P0, &BIRTHING_POD).unwrap();
    let sire = s.find_on_battlefield(P0, &MYR_SIRE).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            pod,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sire)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// Brutalizer Exarch: "choose one — Search your library for a creature card,
/// reveal it, then shuffle and put that card on top; or put target noncreature
/// permanent on the bottom of its owner's library."
#[test]
fn brutalizer_exarch_tutors_or_buries_a_noncreature_permanent() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BRUTALIZER_EXARCH])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
            .library(P0, &[ISLAND, SERRA_ANGEL, FOREST])
            .library(P1, &[FOREST, ISLAND])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 5)
            .build()
    };
    let s = build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &BRUTALIZER_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 0);
    let c = resolve_top(&c);
    let angel = find_in_library(&c, P0, &SERRA_ANGEL).unwrap();
    let c = settle(&choose(&c, P0, vec![angel]));
    let top = c.player(P0).library[0];
    assert_eq!(
        c.object(top).unwrap().card.oracle_id,
        Some(SERRA_ANGEL.clone())
    );
    let s = build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &BRUTALIZER_EXARCH,
        vec![],
        Payment::from_pool(),
    ));
    let c = option(&c, P0, 1);
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature isn't a noncreature permanent"
    );
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(ring)]));
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    let bottom = *c.player(P1).library.last().unwrap();
    assert_eq!(
        c.object(bottom).unwrap().card.oracle_id,
        Some(SOL_RING.clone())
    );
}

/// Corrosive Gale: "({G/P} can be paid with either {G} or 2 life.) Corrosive
/// Gale deals X damage to each creature with flying."
#[test]
fn corrosive_gale_hits_only_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[CORROSIVE_GALE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let card = s.find_in_hand(P0, &CORROSIVE_GALE).unwrap();
    let c = settle(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .payment(life_payment(1))
                .x(4)
                .build(),
            &ApplyFlags::NONE,
        )
        .map(|c| resolve_top(&c))
        .unwrap(),
    );
    assert_eq!(c.player(P0).life, 18);
    assert!(c.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let giant = c.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(c.object(giant).unwrap().damage, 0);
    assert_eq!(c.player(P1).life, 20);
}

/// Death-Hood Cobra: "{1}{G}: gains reach until end of turn. {1}{G}: gains
/// deathtouch until end of turn."
#[test]
fn death_hood_cobra_gains_reach_and_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATH_HOOD_COBRA])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cobra = s.find_on_battlefield(P0, &DEATH_HOOD_COBRA).unwrap();
    assert!(!s.has_keyword(cobra, Keyword::Reach));
    let r = ability_index(&s, cobra, "gains reach");
    let c = resolve_top(&activate(&s, P0, cobra, r, vec![], Payment::from_pool()).unwrap());
    assert!(c.has_keyword(cobra, Keyword::Reach));
    assert!(!c.has_keyword(cobra, Keyword::Deathtouch));
    let d = ability_index(&c, cobra, "gains deathtouch");
    let c = resolve_top(&activate(&c, P0, cobra, d, vec![], Payment::from_pool()).unwrap());
    assert!(c.has_keyword(cobra, Keyword::Deathtouch));
}

/// Fresh Meat: "Create a 3/3 green Beast creature token for each creature put
/// into your graveyard from the battlefield this turn." Ruling: it counts
/// creatures you own that died, not the opponent's.
#[test]
fn fresh_meat_counts_your_creatures_that_died_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(
            P0,
            &[FRESH_MEAT, LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT],
        )
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mut c = s;
    for victim in [bears, lions, giant] {
        c = settle(&resolve_top(&cast(
            &c,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(victim)],
            Payment::from_pool(),
        )));
    }
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &FRESH_MEAT,
        vec![],
        Payment::from_pool(),
    )));
    let beasts = c
        .battlefield
        .iter()
        .filter(|id| c.object(**id).unwrap().card.is_token)
        .count();
    assert_eq!(beasts, 2, "Bears and Lions, not the opponent's Giant");
}

/// Glissa's Scorn: "Destroy target artifact. Its controller loses 1 life."
#[test]
fn glissas_scorn_destroys_an_artifact_and_drains() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[GLISSAS_SCORN])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GLISSAS_SCORN,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &GLISSAS_SCORN,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(c.player(P1).life, 19);
}

/// Greenhilt Trainee: "{T}: Target creature gets +4/+4 until end of turn.
/// Activate only if this creature's power is 4 or greater."
#[test]
fn greenhilt_trainee_needs_four_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GREENHILT_TRAINEE, GRIZZLY_BEARS])
        .build();
    let trainee = s.find_on_battlefield(P0, &GREENHILT_TRAINEE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, trainee, "+4/+4");
    assert!(
        activate(
            &s,
            P0,
            trainee,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "power 2"
    );
    let s = Scenario::new()
        .battlefield(P0, &[GREENHILT_TRAINEE, GRIZZLY_BEARS])
        .counters(P0, &GREENHILT_TRAINEE, CounterKind::PlusOnePlusOne, 2)
        .build();
    let trainee = s.find_on_battlefield(P0, &GREENHILT_TRAINEE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(trainee), Some(4));
    let c = resolve_top(
        &activate(
            &s,
            P0,
            trainee,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(6), Some(6)));
}

/// Leeching Bite: "Target creature gets +1/+1 until end of turn. Another target
/// creature gets -1/-1 until end of turn." Two different creatures.
#[test]
fn leeching_bite_pumps_one_and_shrinks_another() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LEECHING_BITE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LEECHING_BITE,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target must be another creature"
    );
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &LEECHING_BITE,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    )));
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(3), Some(3)));
    assert!(
        c.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "2/1 gets -1/-1"
    );
}

/// Maul Splicer: "create two 3/3 colorless Phyrexian Golem artifact creature
/// tokens. Golem creatures you control have trample."
#[test]
fn maul_splicer_makes_two_trampling_golems() {
    let s = Scenario::new()
        .hand(P0, &[MAUL_SPLICER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &MAUL_SPLICER,
        vec![],
        Payment::from_pool(),
    )));
    let golems = token_golems(&c);
    assert_eq!(golems.len(), 2);
    for g in golems {
        assert!(c.has_keyword(g, Keyword::Trample));
        assert!(c.characteristics(g).unwrap().has_subtype("Phyrexian"));
    }
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!c.has_keyword(bears, Keyword::Trample));
}

/// Mycosynth Fiend: "gets +1/+1 for each poison counter your opponents have."
#[test]
fn mycosynth_fiend_grows_with_opposing_poison() {
    let mut s = Scenario::new().battlefield(P0, &[MYCOSYNTH_FIEND]).build();
    let fiend = s.find_on_battlefield(P0, &MYCOSYNTH_FIEND).unwrap();
    assert_eq!(s.power(fiend), Some(2));
    s.player_mut(P1).set_poison(3);
    s.player_mut(P0).set_poison(4);
    assert_eq!((s.power(fiend), s.toughness(fiend)), (Some(5), Some(5)));
}

/// Noxious Revival: "({G/P} can be paid with either {G} or 2 life.) Put target
/// card from a graveyard on top of its owner's library."
#[test]
fn noxious_revival_returns_a_card_to_its_owners_library() {
    let s = Scenario::new()
        .hand(P0, &[NOXIOUS_REVIVAL])
        .graveyard(P1, &[HILL_GIANT])
        .library(P1, &[ISLAND, FOREST])
        .build();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &NOXIOUS_REVIVAL,
        vec![Target::Object(giant)],
        life_payment(1),
    ));
    assert_eq!(c.player(P0).life, 18);
    assert!(c.find_in_graveyard(P1, &HILL_GIANT).is_none());
    let top = c.player(P1).library[0];
    assert_eq!(
        c.object(top).unwrap().card.oracle_id,
        Some(HILL_GIANT.clone())
    );
}

/// Phyrexian Swarmlord: "Infect. At the beginning of your upkeep, create a 1/1
/// green Phyrexian Insect creature token with infect for each poison counter
/// your opponents have."
#[test]
fn phyrexian_swarmlord_makes_an_insect_per_poison_counter() {
    let mut s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[PHYREXIAN_SWARMLORD])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    s.player_mut(P1).set_poison(3);
    let lord = s.find_on_battlefield(P0, &PHYREXIAN_SWARMLORD).unwrap();
    assert!(s.has_keyword(lord, Keyword::Infect));
    let c = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let c = settle(&c);
    let insects: Vec<ObjectId> = c
        .battlefield
        .iter()
        .copied()
        .filter(|id| c.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(insects.len(), 3);
    for i in insects {
        assert!(c.has_keyword(i, Keyword::Infect));
        assert!(c.characteristics(i).unwrap().has_subtype("Phyrexian"));
    }
}

/// Rotted Hystrix is a vanilla 3/6.
#[test]
fn rotted_hystrix_is_a_three_six() {
    let s = Scenario::new().battlefield(P0, &[ROTTED_HYSTRIX]).build();
    let id = s.find_on_battlefield(P0, &ROTTED_HYSTRIX).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(6)));
}

/// Spinebiter: "Infect. You may have this creature assign its combat damage as
/// though it weren't blocked." Blocked, it can poison the player.
#[test]
fn spinebiter_can_poison_through_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINEBITER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let biter = s.find_on_battlefield(P0, &SPINEBITER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(biter, Keyword::Infect));
    let a = attack(&to_declare_attackers(&s), P0, &[biter], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let b = block(&b, P1, giant, biter);
    let d = advance_until_pending_or_damage(&b);
    let (amount, to) = match d.pending.clone() {
        Some(Decision::AssignCombatDamage {
            amount,
            as_though_unblocked: Some(to),
            ..
        }) => (amount, to),
        other => panic!("expected the as-though-unblocked option, got {other:?}"),
    };
    let done = act(
        &d,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![DamageAssignment { target: to, amount }],
        },
    );
    let done = advance_until(&done, |s| s.turn.step == Step::End);
    assert_eq!(done.player(P1).poison(), 3);
    let giant_after = done.object(giant).map_or(0, |o| o.damage);
    assert_eq!(giant_after, 0, "no damage went to the blocker");
}

fn advance_until_pending_or_damage(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if matches!(
            s.pending,
            Some(Decision::AssignCombatDamage { .. }) | Some(Decision::EffectChoice { .. })
        ) {
            return s;
        }
        let action = match s.pending.clone() {
            None => GameAction::pass(s.priority.expect("priority")),
            Some(Decision::DeclareBlockers { player, .. }) => {
                GameAction::declare_blockers(player, vec![]).build()
            }
            Some(other) => panic!("unexpected {other:?}"),
        };
        s = act(&s, action);
    }
    s
}

/// Thundering Tanadon: a 5/4 trampling artifact creature castable with life.
#[test]
fn thundering_tanadon_tramples() {
    let s = Scenario::new()
        .hand(P0, &[THUNDERING_TANADON])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = resolve_top(&cast(&s, P0, &THUNDERING_TANADON, vec![], life_payment(2)));
    assert_eq!(c.player(P0).life, 16);
    let id = c.find_on_battlefield(P0, &THUNDERING_TANADON).unwrap();
    assert!(c.has_keyword(id, Keyword::Trample));
    assert!(c.characteristics(id).unwrap().has_type(CardType::Artifact));
}

/// Triumph of the Hordes: "Until end of turn, creatures you control get +1/+1
/// and gain trample and infect." Creatures that enter later aren't affected.
#[test]
fn triumph_of_the_hordes_pumps_and_poisons() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TRIUMPH_OF_THE_HORDES, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &TRIUMPH_OF_THE_HORDES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(3), Some(3)));
    assert!(c.has_keyword(bears, Keyword::Trample) && c.has_keyword(bears, Keyword::Infect));
    assert!(!c.has_keyword(giant, Keyword::Infect));
    let c = resolve_top(&cast(&c, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = c.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(!c.has_keyword(lions, Keyword::Infect), "arrived later");
}

/// Viridian Betrayers: "This creature has infect as long as an opponent is
/// poisoned."
#[test]
fn viridian_betrayers_has_infect_while_an_opponent_is_poisoned() {
    let mut s = Scenario::new()
        .battlefield(P0, &[VIRIDIAN_BETRAYERS])
        .build();
    let id = s.find_on_battlefield(P0, &VIRIDIAN_BETRAYERS).unwrap();
    assert!(!s.has_keyword(id, Keyword::Infect));
    s.player_mut(P0).set_poison(5);
    assert!(
        !s.has_keyword(id, Keyword::Infect),
        "only an opponent's poison"
    );
    s.player_mut(P1).set_poison(1);
    assert!(s.has_keyword(id, Keyword::Infect));
}

/// Viridian Harvest: "Enchant artifact. When enchanted artifact is put into a
/// graveyard, you gain 6 life."
#[test]
fn viridian_harvest_gains_six_when_the_artifact_goes() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING])
        .attached(P0, &VIRIDIAN_HARVEST, P1, &SOL_RING)
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P0).life, 26);
}

/// Vital Splicer: "create a 3/3 colorless Phyrexian Golem artifact creature
/// token. {1}: Regenerate target Golem you control."
#[test]
fn vital_splicer_regenerates_golems() {
    let s = Scenario::new()
        .hand(P0, &[VITAL_SPLICER, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &VITAL_SPLICER,
        vec![],
        Payment::from_pool(),
    )));
    let golem = token_golems(&c)[0];
    let splicer = c.find_on_battlefield(P0, &VITAL_SPLICER).unwrap();
    let i = ability_index(&c, splicer, "Regenerate target Golem");
    assert!(
        activate(
            &c,
            P0,
            splicer,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "only a Golem"
    );
    let bolt = cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(golem)],
        Payment::from_pool(),
    );
    let shield = resolve_top(
        &activate(
            &bolt,
            P0,
            splicer,
            i,
            vec![Target::Object(golem)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let after = settle(&resolve_top(&shield));
    assert!(after.object(golem).is_some_and(|o| o.is_on_battlefield()));
    assert!(after.object(golem).unwrap().tapped);
}

/// Vorinclex, Voice of Hunger: "Trample. Whenever you tap a land for mana, add
/// one mana of any type that land produced."
#[test]
fn vorinclex_doubles_your_land_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[VORINCLEX_VOICE_OF_HUNGER, FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        s.has_keyword(
            s.find_on_battlefield(P0, &VORINCLEX_VOICE_OF_HUNGER)
                .unwrap(),
            Keyword::Trample
        )
    );
    let c = activate_for_mana(&s, P0, forest, 0, Payment::from_pool(), ManaType::Green).unwrap();
    let c = settle(&c);
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// Vorinclex: "Whenever an opponent taps a land for mana, that land doesn't
/// untap during its controller's next untap step."
#[test]
fn vorinclex_freezes_the_lands_opponents_tap() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VORINCLEX_VOICE_OF_HUNGER])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let tapped = mountains[0];
    let other = mountains[1];
    let c = activate_for_mana(&s, P1, tapped, 0, Payment::from_pool(), ManaType::Red).unwrap();
    let c = settle(&c);
    assert!(c.object(tapped).unwrap().tapped);
    // Through P0's turn and into P1's next untap step: it stays tapped.
    let c = advance_until(&c, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.turn.number > 1
    });
    assert!(c.object(tapped).unwrap().tapped, "didn't untap");
    assert!(!c.object(other).unwrap().tapped);
}

/// Fresh Meat ruling: it counts creature tokens that went to your graveyard...
#[test]
fn fresh_meat_counts_a_token_creature_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_SIRE])
        .hand(P0, &[FRESH_MEAT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sire = s.find_on_battlefield(P0, &MYR_SIRE).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sire)],
        Payment::from_pool(),
    )));
    let myr = c
        .battlefield
        .iter()
        .copied()
        .find(|id| c.object(*id).unwrap().card.is_token)
        .expect("the Myr token");
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(myr)],
        Payment::from_pool(),
    )));
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &FRESH_MEAT,
        vec![],
        Payment::from_pool(),
    )));
    let beasts = c
        .battlefield
        .iter()
        .filter(|id| c.object(**id).unwrap().card.is_token)
        .count();
    assert_eq!(beasts, 2, "Myr Sire and its Myr token");
}

/// ...and the Oracle text says "your graveyard", so a creature you own that
/// an opponent controlled counts (ruling), while one you control but don't own
/// doesn't.
#[test]
fn fresh_meat_goes_by_ownership_not_control() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HARMLESS_OFFERING, ACT_OF_AGGRESSION, FRESH_MEAT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 8)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Your Bears, controlled by the opponent, die.
    let c = give_away(&s, P0, bears);
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    // The opponent's Giant, controlled by you, dies.
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &ACT_OF_AGGRESSION,
        vec![Target::Object(giant)],
        Payment {
            phyrexian_life: 2,
            ..Payment::from_pool()
        },
    )));
    let stolen = c.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(stolen)],
        Payment::from_pool(),
    )));
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &FRESH_MEAT,
        vec![],
        Payment::from_pool(),
    )));
    let beasts = c
        .battlefield
        .iter()
        .filter(|id| c.object(**id).unwrap().card.is_token)
        .count();
    assert_eq!(beasts, 1, "only the Bears you own");
}
