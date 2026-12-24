//! Behaviour tests for the black Rise of the Eldrazi (ROE) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Arrogant Bloodlord: whenever it blocks or becomes blocked by a creature
/// with power 1 or less, destroy it at end of combat (after damage).
#[test]
fn arrogant_bloodlord_dies_after_fighting_a_small_creature() {
    let run = |blocker: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ARROGANT_BLOODLORD])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let lord = s.find_on_battlefield(P0, &ARROGANT_BLOODLORD).unwrap();
        let b = s.find_on_battlefield(P1, &blocker).unwrap();
        let t = attack(&s, P0, &[lord], P1);
        let t = to_declare_blockers(&t);
        let t = block(&t, P1, b, lord);
        let t = advance_until(&t, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        // Combat damage was dealt; the Lord is still around until the end
        // of combat.
        let alive_after_damage = t.find_on_battlefield(P0, &ARROGANT_BLOODLORD).is_some();
        let t = advance_until(&t, |s| s.turn.step == Step::End && s.priority.is_some());
        (
            alive_after_damage,
            t.find_on_battlefield(P0, &ARROGANT_BLOODLORD).is_some(),
        )
    };
    assert_eq!(run(LLANOWAR_ELVES), (true, false));
    assert_eq!(run(GRIZZLY_BEARS), (true, true));
}

/// Arrogant Bloodlord blocking a small attacker is destroyed too.
#[test]
fn arrogant_bloodlord_blocking_a_small_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARROGANT_BLOODLORD])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lord = s.find_on_battlefield(P0, &ARROGANT_BLOODLORD).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let t = attack(&s, P1, &[elves], P0);
    let t = to_declare_blockers(&t);
    let t = block(&t, P0, lord, elves);
    let t = advance_until(&t, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(t.find_on_battlefield(P0, &ARROGANT_BLOODLORD).is_none());
    assert!(t.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
}

/// Bala Ged Scorpion: when it enters, you may destroy target creature with
/// power 1 or less.
#[test]
fn bala_ged_scorpion_destroys_a_small_creature() {
    for accept in [true, false] {
        let s = Scenario::new()
            .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
            .hand(P0, &[BALA_GED_SCORPION])
            .mana(P0, ManaType::Black, 4)
            .build();
        let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let t = cast(&s, P0, &BALA_GED_SCORPION, vec![], Payment::from_pool());
        let t = resolve_top(&t);
        assert!(
            apply(
                &t,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let t = choose_targets(&t, P0, vec![Target::Object(elves)]);
        let t = settle(&t);
        let t = settle(&option(&t, P0, usize::from(accept)));
        assert_eq!(t.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none(), accept);
        assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    }
}

/// Baneful Omen: at your end step you may reveal your top card; each
/// opponent loses life equal to its mana value.
#[test]
fn baneful_omen_drains_by_the_top_card() {
    let run = |top: OracleId, accept: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[BANEFUL_OMEN])
            .library(P0, &[top, FOREST])
            .unknown_library(P1, 10)
            .build();
        let t = through_end_step(&s);
        let t = if matches!(t.pending, Some(Decision::EffectChoice { .. })) {
            settle(&option(&t, P0, usize::from(accept)))
        } else {
            t
        };
        t.player(P1).life
    };
    assert_eq!(run(HILL_GIANT, true), 16);
    assert_eq!(run(HILL_GIANT, false), 20);
    assert_eq!(run(FOREST, true), 20);
}

/// Bloodrite Invoker: {8}: target player loses 3 life and you gain 3.
#[test]
fn bloodrite_invoker_drains_three() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODRITE_INVOKER])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let b = s.find_on_battlefield(P0, &BLOODRITE_INVOKER).unwrap();
    let i = ability_index(&s, b, "loses 3 life");
    let t =
        settle(&activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!((t.player(P0).life, t.player(P1).life), (23, 17));
}

/// Cadaver Imp: flying; when it enters, you may return target creature card
/// from your graveyard to your hand.
#[test]
fn cadaver_imp_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[CADAVER_IMP])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let t = resolve_top(&cast(&s, P0, &CADAVER_IMP, vec![], Payment::from_pool()));
    let imp = t.find_on_battlefield(P0, &CADAVER_IMP).unwrap();
    assert!(t.has_keyword(imp, Keyword::Flying));
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = choose_targets(&t, P0, vec![Target::Object(giant)]);
    let t = settle(&t);
    let declined = settle(&option(&t, P0, 0));
    assert!(declined.find_in_hand(P0, &HILL_GIANT).is_none());
    let accepted = settle(&option(&t, P0, 1));
    assert!(accepted.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Vendetta: destroy target nonblack creature (it can't be regenerated); you
/// lose life equal to its toughness.
#[test]
fn vendetta_costs_life_equal_to_toughness() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, DRUDGE_SKELETONS])
        .hand(P0, &[VENDETTA])
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let skel = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
    // Black creatures aren't legal.
    assert!(
        try_cast(
            &s,
            P0,
            &VENDETTA,
            vec![Target::Object(skel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &VENDETTA,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(t.player(P0).life, 17);
}

/// Vendetta: if umbra armor saves the creature, you lose life equal to its
/// current toughness (after the Aura is gone).
#[test]
fn vendetta_with_umbra_armor_uses_current_toughness() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &HYENA_UMBRA, P1, &GRIZZLY_BEARS)
        .hand(P0, &[VENDETTA])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &VENDETTA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P1, &HYENA_UMBRA).is_none());
    assert_eq!(t.player(P0).life, 18, "2 toughness without the Umbra");
}

/// Virulent Swipe: +2/+0 and deathtouch; rebound casts it again for free at
/// your next upkeep.
#[test]
fn virulent_swipe_pumps_and_rebounds() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VIRULENT_SWIPE])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &VIRULENT_SWIPE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(t.power(bears), Some(4));
    assert!(t.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(t.exile.len(), 1);
    // Next upkeep: the free cast.
    let turn = t.turn.number;
    let u = advance_until(&t, |x| {
        x.turn.number > turn + 1
            && x.turn.active_player == P0
            && x.turn.step == Step::Upkeep
            && (x.pending.is_some() || !x.stack.is_empty())
    });
    let u = settle(&u);
    let u = match u.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => cast_from(&u, P0, card, vec![Target::Object(bears)], free()).unwrap(),
        other => panic!("expected a cast offer, got {other:?}"),
    };
    let u = settle(&u);
    assert_eq!(u.power(bears), Some(4));
    assert!(u.has_keyword(bears, Keyword::Deathtouch));
    assert!(u.exile.is_empty());
    assert!(u.find_in_graveyard(P0, &VIRULENT_SWIPE).is_some());
}

/// Zulaport Enforcer: level 1-2 a 3/3, level 3+ a 5/5 that can't be blocked
/// except by black creatures.
#[test]
fn zulaport_enforcer_levels() {
    let at = |level: u32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ZULAPORT_ENFORCER])
            .battlefield(P1, &[GRIZZLY_BEARS, RUTHLESS_CULLBLADE])
            .counters(
                P0,
                &ZULAPORT_ENFORCER,
                CounterKind::Named("level".into()),
                level,
            )
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let z = s.find_on_battlefield(P0, &ZULAPORT_ENFORCER).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let cull = s.find_on_battlefield(P1, &RUTHLESS_CULLBLADE).unwrap();
        let size = (s.power(z), s.toughness(z));
        let t = attack(&s, P0, &[z], P1);
        let t = to_declare_blockers(&t);
        (
            size,
            try_declare_blocks(&t, P1, &[(bears, z)]).is_ok(),
            try_declare_blocks(&t, P1, &[(cull, z)]).is_ok(),
        )
    };
    assert_eq!(at(0), ((Some(1), Some(1)), true, true));
    assert_eq!(at(1), ((Some(3), Some(3)), true, true));
    assert_eq!(at(2), ((Some(3), Some(3)), true, true));
    assert_eq!(at(3), ((Some(5), Some(5)), false, true));
}

fn level_counter() -> CounterKind {
    CounterKind::Named("level".into())
}

/// P0's next upkeep (turn 3): the rebound trigger resolves, leaving the
/// free cast of the exiled card pending.
fn rebound_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.stack.len(), 1, "the rebound trigger");
    resolve_top(&s)
}

fn count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            let o = s.object(**id).unwrap();
            o.card.name == name && o.controller == player
        })
        .count()
}

/// Consume the Meek: "Destroy each creature with mana value 3 or less. They
/// can't be regenerated."
#[test]
fn consume_the_meek_destroys_small_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CONSUME_THE_MEEK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GLOOMHUNTER, SKELETAL_WURM])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSUME_THE_MEEK,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GLOOMHUNTER).is_none());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "mana value 4"
    );
    assert!(
        s.find_on_battlefield(P1, &SKELETAL_WURM).is_some(),
        "mana value 8"
    );
}

/// Consume the Meek: tokens (mana value 0) die too, and a regeneration
/// shield doesn't save a creature.
#[test]
fn consume_the_meek_cant_be_regenerated() {
    let s = Scenario::new()
        .hand(P0, &[CONSUME_THE_MEEK])
        .battlefield(P1, &[AUGUR_OF_SKULLS])
        .mana(P0, ManaType::Black, 5)
        .mana(P1, ManaType::Black, 2)
        .build();
    let augur = s.find_on_battlefield(P1, &AUGUR_OF_SKULLS).unwrap();
    let s = cast(&s, P0, &CONSUME_THE_MEEK, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, augur, "Regenerate");
    let s = activate(&s, P1, augur, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &AUGUR_OF_SKULLS).is_none());
}

/// Consuming Vapors: the target player sacrifices a creature of their choice
/// and you gain life equal to its toughness; rebound repeats it at your next
/// upkeep.
#[test]
fn consuming_vapors_sacrifices_and_gains_life_then_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMING_VAPORS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSUMING_VAPORS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // The opponent chooses: the Giant, toughness 3.
    let s = choose(&s, P1, vec![giant]);
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &CONSUMING_VAPORS).is_none());
    // Rebound: the Bears are the last creature (toughness 2).
    let s = rebound_upkeep(&s);
    let card = exiled(&s, &CONSUMING_VAPORS);
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 25);
    assert!(s.find_in_graveyard(P0, &CONSUMING_VAPORS).is_some());
}

/// Consuming Vapors ruling: no creature to sacrifice, no life.
#[test]
fn consuming_vapors_without_a_creature_gains_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMING_VAPORS])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSUMING_VAPORS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
}

/// Consuming Vapors: "Target player" may be you, and the creature's
/// toughness counts as it last existed (with a +1/+1 bonus, say).
#[test]
fn consuming_vapors_uses_the_toughness_it_had() {
    let s = Scenario::new()
        .hand(P0, &[CONSUMING_VAPORS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSUMING_VAPORS,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
}

/// Corpsehatch: "Destroy target nonblack creature. Create two 0/1 colorless
/// Eldrazi Spawn creature tokens."
#[test]
fn corpsehatch_destroys_a_nonblack_creature_and_makes_spawn() {
    let s = Scenario::new()
        .hand(P0, &[CORPSEHATCH])
        .battlefield(P1, &[GRIZZLY_BEARS, GLOOMHUNTER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let gloom = s.find_on_battlefield(P1, &GLOOMHUNTER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CORPSEHATCH,
            vec![Target::Object(gloom)],
            Payment::from_pool()
        )
        .is_err(),
        "black"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORPSEHATCH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(count(&s, P0, "Eldrazi Spawn Token"), 2);
}

/// Curse of Wizardry: "Whenever a player casts a spell of the chosen color,
/// that player loses 1 life": any player, you included; other colors don't.
#[test]
fn curse_of_wizardry_drains_casters_of_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_WIZARDRY, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSE_OF_WIZARDRY,
        vec![],
        Payment::from_pool(),
    ));
    // WUBRG: red is the fourth color.
    let s = option(&s, P0, 3);
    // A green spell: nothing.
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    // Your own red spell: you lose 1 life (plus the Bolt's 3 at P1).
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger above the Bolt");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 17);
    // An opponent's red spell drains them.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 16);
}

/// Death Cultist: "Sacrifice this creature: Target player loses 1 life and
/// you gain 1 life."
#[test]
fn death_cultist_drains_for_one() {
    let s = Scenario::new().battlefield(P0, &[DEATH_CULTIST]).build();
    let id = s.find_on_battlefield(P0, &DEATH_CULTIST).unwrap();
    let i = ability_index(&s, id, "Sacrifice");
    let s = resolve_top(
        &activate(&s, P0, id, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    assert!(s.find_on_battlefield(P0, &DEATH_CULTIST).is_none());
}

/// Demonic Appetite: "Enchant creature you control"; +3/+3; at the beginning
/// of your upkeep, sacrifice a creature (it may be the enchanted one).
#[test]
fn demonic_appetite_pumps_and_demands_a_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_APPETITE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEMONIC_APPETITE,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "only your creatures"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMONIC_APPETITE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Demonic Appetite ruling: with no other creature you must sacrifice the
/// enchanted one.
#[test]
fn demonic_appetite_eats_its_own_creature_when_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DEMONIC_APPETITE, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &DEMONIC_APPETITE).is_none());
}

/// Drana, Kalastria Bloodchief: "{X}{B}{B}: Target creature gets -0/-X until
/// end of turn and Drana gets +X/+0 until end of turn."
#[test]
fn drana_shrinks_a_creature_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[DRANA_KALASTRIA_BLOODCHIEF])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let drana = s
        .find_on_battlefield(P0, &DRANA_KALASTRIA_BLOODCHIEF)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, drana, "Target creature gets");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            drana,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
            3,
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "toughness 0"
    );
    assert_eq!((s.power(drana), s.toughness(drana)), (Some(7), Some(4)));
}

/// Drana ruling: it may target itself: X = 3 makes it a 7/1.
#[test]
fn drana_can_target_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[DRANA_KALASTRIA_BLOODCHIEF])
        .mana(P0, ManaType::Black, 5)
        .build();
    let drana = s
        .find_on_battlefield(P0, &DRANA_KALASTRIA_BLOODCHIEF)
        .unwrap();
    let i = ability_index(&s, drana, "Target creature gets");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            drana,
            i,
            vec![Target::Object(drana)],
            Payment::from_pool(),
            3,
        )
        .unwrap(),
    );
    assert_eq!((s.power(drana), s.toughness(drana)), (Some(7), Some(1)));
}

/// Drana ruling: if the target is illegal on resolution, Drana gets no bonus.
#[test]
fn drana_with_an_illegal_target_gets_no_bonus() {
    let s = Scenario::new()
        .battlefield(P0, &[DRANA_KALASTRIA_BLOODCHIEF])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::Black, 3)
        .build();
    let drana = s
        .find_on_battlefield(P0, &DRANA_KALASTRIA_BLOODCHIEF)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, drana, "Target creature gets");
    let s = activate_x(
        &s,
        P0,
        drana,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        2,
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.power(drana), Some(4));
}

/// Dread Drone: a 4/1 that makes two Eldrazi Spawn when it enters.
#[test]
fn dread_drone_makes_two_spawn() {
    let s = Scenario::new()
        .hand(P0, &[DREAD_DRONE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_stack(&cast(&s, P0, &DREAD_DRONE, vec![], Payment::from_pool()));
    assert_eq!(count(&s, P0, "Eldrazi Spawn Token"), 2);
}

/// Escaped Null: lifelink; blocks or becomes blocked: +5/+0 (once, however
/// many creatures).
#[test]
fn escaped_null_gets_bigger_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[ESCAPED_NULL])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let null = s.find_on_battlefield(P0, &ESCAPED_NULL).unwrap();
    let blockers = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[null], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            blockers
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: null,
                })
                .collect(),
        )
        .build(),
    );
    assert_eq!(s.stack.len(), 1, "one trigger however many block");
    let s = resolve_top(&s);
    assert_eq!(s.power(null), Some(6));
}

#[test]
fn escaped_null_gets_bigger_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ESCAPED_NULL])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let null = s.find_on_battlefield(P0, &ESCAPED_NULL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, null, giant);
    let s = resolve_top(&s);
    assert_eq!(s.power(null), Some(6));
    assert!(s.has_keyword(null, Keyword::Lifelink));
}

/// Essence Feed: target player loses 3; you gain 3 and make three Spawn.
#[test]
fn essence_feed_drains_and_makes_spawn() {
    let s = Scenario::new()
        .hand(P0, &[ESSENCE_FEED])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ESSENCE_FEED,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    assert_eq!(count(&s, P0, "Eldrazi Spawn Token"), 3);
}

/// Gloomhunter: a 2/1 flying Bat.
#[test]
fn gloomhunter_flies() {
    let s = Scenario::new().battlefield(P0, &[GLOOMHUNTER]).build();
    let id = s.find_on_battlefield(P0, &GLOOMHUNTER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
}

/// Guul Draz Assassin: LEVEL 2-3 2/2 "{B}, {T}: Target creature gets -2/-2";
/// LEVEL 4+ 4/4 "-4/-4"; 0-1 a 1/1.
#[test]
fn guul_draz_assassin_level_bands() {
    for (level, pt, shrink) in [
        (0, (1, 1), 0),
        (1, (1, 1), 0),
        (2, (2, 2), 2),
        (3, (2, 2), 2),
        (4, (4, 4), 4),
        (5, (4, 4), 4),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GUUL_DRAZ_ASSASSIN])
            .battlefield(P1, &[SKELETAL_WURM])
            .counters(P0, &GUUL_DRAZ_ASSASSIN, level_counter(), level)
            .mana(P0, ManaType::Black, 1)
            .build();
        let id = s.find_on_battlefield(P0, &GUUL_DRAZ_ASSASSIN).unwrap();
        let wurm = s.find_on_battlefield(P1, &SKELETAL_WURM).unwrap();
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(pt.0), Some(pt.1)),
            "{level}"
        );
        if shrink > 0 {
            let i = ability_index(&s, id, "Target creature gets");
            let s = resolve_top(
                &activate(
                    &s,
                    P0,
                    id,
                    i,
                    vec![Target::Object(wurm)],
                    Payment::from_pool(),
                )
                .unwrap(),
            );
            assert_eq!(s.power(wurm), Some(7 - shrink), "{level}");
            assert_eq!(s.toughness(wurm), Some(6 - shrink), "{level}");
            assert!(s.object(id).unwrap().tapped);
        }
    }
}

/// Guul Draz Assassin: level up {1}{B}.
#[test]
fn guul_draz_assassin_levels_up() {
    let s = Scenario::new()
        .battlefield(P0, &[GUUL_DRAZ_ASSASSIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = s.find_on_battlefield(P0, &GUUL_DRAZ_ASSASSIN).unwrap();
    let i = ability_index(&s, id, "Level up");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(id)
            .unwrap()
            .counters
            .get(&level_counter())
            .copied(),
        Some(1)
    );
}

/// Hellcarver Demon: on combat damage to a player, sacrifice all other
/// permanents you control, discard your hand, exile the top six cards and
/// cast any number of spells from among them for free; lands stay exiled.
#[test]
fn hellcarver_demon_wipes_your_board_and_casts_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLCARVER_DEMON, GRIZZLY_BEARS, FOREST])
        .hand(P0, &[HILL_GIANT])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                FOREST,
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                HILL_GIANT,
                ISLAND,
                MURDER,
            ],
        )
        .build();
    let demon = s.find_on_battlefield(P0, &HELLCARVER_DEMON).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[demon], P1);
    let s = to_declare_blockers(&s);
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &HELLCARVER_DEMON).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some(), "discarded");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastAnyOf { cards, lands, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(cards.len(), 4, "the nonland cards of the six");
    assert!(lands.is_empty());
    let bolt = cards
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.name == "Lightning Bolt")
        .unwrap();
    let bears = cards
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    // Decline the rest (the Giant and the second Bears).
    let s = option(&s, P0, 0);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 11, "6 combat damage and the Bolt");
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    // Lands and uncast spells stay exiled; the seventh card is untouched.
    exiled(&s, &FOREST);
    exiled(&s, &HILL_GIANT);
    assert!(find_in_library(&s, P0, &MURDER).is_some());
}

/// Inquisition of Kozilek: you choose a nonland card with mana value 3 or
/// less from the target player's hand; they discard it.
#[test]
fn inquisition_of_kozilek_takes_a_cheap_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[INQUISITION_OF_KOZILEK])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INQUISITION_OF_KOZILEK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Inquisition of Kozilek: nothing happens with no legal card (only lands and
/// expensive spells).
#[test]
fn inquisition_of_kozilek_ignores_lands_and_expensive_cards() {
    let s = Scenario::new()
        .hand(P0, &[INQUISITION_OF_KOZILEK])
        .hand(P1, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INQUISITION_OF_KOZILEK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Last Kiss: 2 damage to target creature and you gain 2 life.
#[test]
fn last_kiss_damages_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[LAST_KISS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAST_KISS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 22);
}

/// Last Kiss ruling: with the target gone, the spell doesn't resolve and you
/// gain no life.
#[test]
fn last_kiss_with_an_illegal_target_gains_nothing() {
    let s = Scenario::new()
        .hand(P0, &[LAST_KISS])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LAST_KISS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Mortician Beetle: "Whenever a player sacrifices a creature, you may put a
/// +1/+1 counter on this creature": any player's, including costs.
#[test]
fn mortician_beetle_grows_when_any_player_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[MORTICIAN_BEETLE, DEATH_CULTIST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CONSUMING_VAPORS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let beetle = s.find_on_battlefield(P0, &MORTICIAN_BEETLE).unwrap();
    let cultist = s.find_on_battlefield(P0, &DEATH_CULTIST).unwrap();
    // As a cost: the trigger resolves before the ability.
    let i = ability_index(&s, cultist, "Sacrifice");
    let s = activate(
        &s,
        P0,
        cultist,
        i,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.power(beetle), Some(2));
    let s = resolve_top(&s);
    // The opponent's sacrifice to Consuming Vapors; declined this time.
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSUMING_VAPORS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.power(beetle), Some(2));
}

/// Nighthaze: "Target creature gains swampwalk until end of turn. Draw a
/// card."
#[test]
fn nighthaze_gives_swampwalk_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTHAZE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SWAMP, HILL_GIANT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIGHTHAZE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Swampwalk));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
}

/// Nighthaze ruling: with the target gone you don't draw.
#[test]
fn nighthaze_with_an_illegal_target_doesnt_draw() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTHAZE])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &NIGHTHAZE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.player(P0).hand.is_empty());
}

/// Nirkana Cutthroat: LEVEL 1-2 4/3 deathtouch; LEVEL 3+ 5/4 first strike,
/// deathtouch; 3/2 below.
#[test]
fn nirkana_cutthroat_level_bands() {
    for (level, pt, first_strike, deathtouch) in [
        (0, (3, 2), false, false),
        (1, (4, 3), false, true),
        (2, (4, 3), false, true),
        (3, (5, 4), true, true),
        (6, (5, 4), true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[NIRKANA_CUTTHROAT])
            .counters(P0, &NIRKANA_CUTTHROAT, level_counter(), level)
            .build();
        let id = s.find_on_battlefield(P0, &NIRKANA_CUTTHROAT).unwrap();
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(pt.0), Some(pt.1)),
            "{level}"
        );
        assert_eq!(
            s.has_keyword(id, Keyword::FirstStrike),
            first_strike,
            "{level}"
        );
        assert_eq!(
            s.has_keyword(id, Keyword::Deathtouch),
            deathtouch,
            "{level}"
        );
    }
}

/// Nirkana Revenant: tapping a Swamp for mana adds an additional {B} (not
/// other lands, not an opponent's Swamp); {B}: +1/+1.
#[test]
fn nirkana_revenant_doubles_swamp_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[NIRKANA_REVENANT, SWAMP, FOREST])
        .battlefield(P1, &[SWAMP])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let s1 = activate(&s, P0, swamp, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s1.player(P0).mana_pool.total(), 2);
    let s2 = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s2.player(P0).mana_pool.total(), 1);
    let s3 = activate(
        &act(&s, GameAction::pass(P0)),
        P1,
        theirs,
        0,
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s3.player(P1).mana_pool.total(), 1);
    assert_eq!(s3.player(P0).mana_pool.total(), 0);
}

#[test]
fn nirkana_revenant_pumps_for_b() {
    let s = Scenario::new()
        .battlefield(P0, &[NIRKANA_REVENANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = s.find_on_battlefield(P0, &NIRKANA_REVENANT).unwrap();
    let i = ability_index(&s, id, "+1/+1");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(id), Some(5));
}

/// Null Champion: LEVEL 1-3 4/2; LEVEL 4+ 7/3 with "{B}: Regenerate this
/// creature."
#[test]
fn null_champion_level_bands() {
    for (level, pt) in [
        (0, (1, 1)),
        (1, (4, 2)),
        (3, (4, 2)),
        (4, (7, 3)),
        (9, (7, 3)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[NULL_CHAMPION])
            .counters(P0, &NULL_CHAMPION, level_counter(), level)
            .mana(P0, ManaType::Black, 1)
            .build();
        let id = s.find_on_battlefield(P0, &NULL_CHAMPION).unwrap();
        assert_eq!(
            (s.power(id), s.toughness(id)),
            (Some(pt.0), Some(pt.1)),
            "{level}"
        );
        let regenerates = s
            .object(id)
            .map(|_| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    ability_index(&s, id, "Regenerate")
                }))
                .is_ok()
            })
            .unwrap();
        assert_eq!(regenerates, level >= 4, "{level}");
    }
}

/// Null Champion: the regeneration at level 4 saves it from lethal damage.
#[test]
fn null_champion_regenerates_at_level_four() {
    let s = Scenario::new()
        .battlefield(P0, &[NULL_CHAMPION])
        .counters(P0, &NULL_CHAMPION, level_counter(), 4)
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let id = s.find_on_battlefield(P0, &NULL_CHAMPION).unwrap();
    let i = ability_index(&s, id, "Regenerate");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.object(id).unwrap().tapped);
}

/// Pawn of Ulamog: "Whenever this creature or another nontoken creature you
/// control dies, you may create a 0/1 Eldrazi Spawn": not tokens, not an
/// opponent's creature.
#[test]
fn pawn_of_ulamog_makes_spawn_when_creatures_die() {
    for (dying, owner, expect) in [
        (PAWN_OF_ULAMOG, P0, 1),
        (GRIZZLY_BEARS, P0, 1),
        (GRIZZLY_BEARS, P1, 0),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[PAWN_OF_ULAMOG])
            .battlefield(owner, std::slice::from_ref(&dying))
            .hand(P1, &[MURDER])
            .mana(P1, ManaType::Black, 3)
            .build();
        let target = if dying == PAWN_OF_ULAMOG {
            s.find_on_battlefield(P0, &PAWN_OF_ULAMOG).unwrap()
        } else {
            s.find_on_battlefield(owner, &dying).unwrap()
        };
        let s = act(&s, GameAction::pass(P0));
        let s = resolve_top(&cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        let s = if s.pending.is_some() || !s.stack.is_empty() {
            let s = resolve_top(&s);
            if s.pending.is_some() {
                option(&s, P0, 1)
            } else {
                s
            }
        } else {
            s
        };
        assert_eq!(count(&s, P0, "Eldrazi Spawn Token"), expect, "{dying:?}");
    }
}

/// Pawn of Ulamog ruling: two Pawns each trigger for a nontoken creature
/// dying; a token dying triggers nothing.
#[test]
fn pawn_of_ulamog_ignores_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[PAWN_OF_ULAMOG])
        .hand(P0, &[DREAD_DRONE])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Black, 5)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &DREAD_DRONE, vec![], Payment::from_pool()));
    let spawn = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Eldrazi Spawn Token")
        .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(spawn)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(count(&s, P0, "Eldrazi Spawn Token"), 1);
}

/// Perish the Thought: you choose a card from the target opponent's hand; they
/// shuffle it into their library.
#[test]
fn perish_the_thought_shuffles_a_card_away() {
    let s = Scenario::new()
        .hand(P0, &[PERISH_THE_THOUGHT])
        .hand(P1, &[GRIZZLY_BEARS, FOREST])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PERISH_THE_THOUGHT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Perish the Thought ruling: an empty hand means no card and no shuffle.
#[test]
fn perish_the_thought_on_an_empty_hand_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[PERISH_THE_THOUGHT])
        .library(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PERISH_THE_THOUGHT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Pestilence Demon: "{B}: This creature deals 1 damage to each creature and
/// each player", itself included (ruling).
#[test]
fn pestilence_demon_pings_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENCE_DEMON, GLOOMHUNTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let demon = s.find_on_battlefield(P0, &PESTILENCE_DEMON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, demon, "damage to each");
    let s = resolve_top(&activate(&s, P0, demon, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert_eq!(s.object(demon).unwrap().damage, 1);
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert!(s.find_on_battlefield(P0, &GLOOMHUNTER).is_none());
}

/// Repay in Kind: each player's life total becomes the lowest among all
/// players, by losing the difference (a gain is never needed).
#[test]
fn repay_in_kind_levels_life_totals_down() {
    for (mine, theirs) in [(20, 5), (5, 20), (7, 7)] {
        let s = Scenario::new()
            .hand(P0, &[REPAY_IN_KIND])
            .life(P0, mine)
            .life(P1, theirs)
            .mana(P0, ManaType::Black, 7)
            .build();
        let s = resolve_top(&cast(&s, P0, &REPAY_IN_KIND, vec![], Payment::from_pool()));
        let low = mine.min(theirs);
        assert_eq!(
            (s.player(P0).life, s.player(P1).life),
            (low, low),
            "{mine} {theirs}"
        );
    }
}

/// Skeletal Wurm: "{B}: Regenerate this creature."
#[test]
fn skeletal_wurm_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[SKELETAL_WURM])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let id = s.find_on_battlefield(P0, &SKELETAL_WURM).unwrap();
    let i = ability_index(&s, id, "Regenerate");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert!(s.object(id).is_some_and(|o| o.is_on_battlefield()));
}

/// Suffer the Past: exile X target cards from target player's graveyard; for
/// each, that player loses 1 life and you gain 1 life.
#[test]
fn suffer_the_past_drains_for_each_exiled_card() {
    let s = Scenario::new()
        .hand(P0, &[SUFFER_THE_PAST])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cards = [GRIZZLY_BEARS, HILL_GIANT]
        .iter()
        .map(|c| Target::Object(s.find_in_graveyard(P1, c).unwrap()))
        .collect::<Vec<_>>();
    let mut targets = vec![Target::Player(P1)];
    targets.extend(cards);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &SUFFER_THE_PAST,
        targets,
        2,
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Thought Gorger: a +1/+1 counter for each card in hand, then discard the
/// hand; when it leaves, draw a card for each +1/+1 counter on it.
#[test]
fn thought_gorger_eats_the_hand_and_pays_back() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_GORGER, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .hand(P1, &[MURDER])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &THOUGHT_GORGER, vec![], Payment::from_pool()));
    let gorger = s.find_on_battlefield(P0, &THOUGHT_GORGER).unwrap();
    assert_eq!((s.power(gorger), s.toughness(gorger)), (Some(5), Some(5)));
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(gorger)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3, "a card for each counter");
}

/// Thought Gorger: with an empty hand it gets no counters (and draws nothing
/// on leaving).
#[test]
fn thought_gorger_with_an_empty_hand_is_a_plain_two_two() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_GORGER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &THOUGHT_GORGER, vec![], Payment::from_pool()));
    let gorger = s.find_on_battlefield(P0, &THOUGHT_GORGER).unwrap();
    assert_eq!(s.power(gorger), Some(2));
    assert!(s.has_keyword(gorger, Keyword::Trample));
}

/// Thought Gorger ruling: if it has left the battlefield by the time its
/// "enters" ability resolves, no counters are put on it ("if you do" fails)
/// and the hand is kept.
#[test]
fn thought_gorger_keeps_its_hand_when_it_left_before_the_counters() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_GORGER, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, &[MURDER])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = cast(&s, P0, &THOUGHT_GORGER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let gorger = s.find_on_battlefield(P0, &THOUGHT_GORGER).unwrap();
    assert_eq!(s.stack.len(), 1, "its enters ability");
    // Killed in response to the ability.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(gorger)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "the hand is kept");
    assert!(s.find_in_graveyard(P0, &THOUGHT_GORGER).is_some());
}

// ----- Rulings ------------------------------------------------------------

/// Thought Gorger (ruling): if it has left the battlefield by the time its
/// enters trigger resolves, no counters are put on it, so the hand isn't
/// discarded; its leaves trigger counts no counters.
#[test]
fn thought_gorger_gone_before_its_trigger_keeps_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_GORGER, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P1, &[MURDER])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &THOUGHT_GORGER, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enters trigger waits");
    let gorger = s.find_on_battlefield(P0, &THOUGHT_GORGER).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(gorger)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "nothing discarded, nothing drawn"
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Pawn of Ulamog (ruling): when it and other nontoken creatures you control
/// die at the same time, it triggers once for each of them (an opponent's
/// creature doesn't count).
#[test]
fn pawn_of_ulamog_triggers_for_each_simultaneous_death() {
    let s = Scenario::new()
        .battlefield(P0, &[PAWN_OF_ULAMOG, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[CONSUME_THE_MEEK])
        .mana(P1, ManaType::Black, 5)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let mut s = resolve_top(&cast(
        &s,
        P1,
        &CONSUME_THE_MEEK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 3, "Pawn, Bears and Lions each trigger it");
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            option(&s, P0, 1)
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(count(&s, P0, "Eldrazi Spawn Token"), 3);
}

/// Suffer the Past (ruling): when the player becomes an illegal target but
/// the cards don't, the cards are still exiled and you gain the life; the
/// player loses none.
#[test]
fn suffer_the_past_with_a_hexproof_player_still_exiles_and_gains() {
    let s = Scenario::new()
        .hand(P0, &[SUFFER_THE_PAST])
        .hand(P1, &[SURGE_OF_SALVATION])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::White, 1)
        .build();
    let mut targets = vec![Target::Player(P1)];
    targets.extend(
        [GRIZZLY_BEARS, HILL_GIANT]
            .iter()
            .map(|c| Target::Object(s.find_in_graveyard(P1, c).unwrap())),
    );
    let s = cast_x(&s, P0, &SUFFER_THE_PAST, targets, 2, Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &SURGE_OF_SALVATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 20));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none());
}
