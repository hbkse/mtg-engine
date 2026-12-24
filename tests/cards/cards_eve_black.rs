//! Eventide (EVE) black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Casts `card` from P0's graveyard with retrace, discarding the first
/// Forest in P0's hand, paying from the pool.
fn retrace(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let spell = s.find_in_graveyard(P0, card).unwrap();
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    cast_from(
        s,
        P0,
        spell,
        targets,
        Payment {
            additional: vec![AdditionalCost::Discard(land)],
            ..Payment::from_pool()
        },
    )
    .unwrap()
}

/// Raven's Crime: "Target player discards a card. Retrace". Ruling: the
/// active player may retrace it again as soon as it resolves.
#[test]
fn ravens_crime_retraced_twice() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .graveyard(P0, &[RAVENS_CRIME])
        .hand(P0, &[FOREST, FOREST])
        .hand(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let discard = |s: &GameState| {
        let s = resolve_top(s);
        if s.pending.is_none() {
            return s;
        }
        let card = s.player(P1).hand[0];
        choose(&s, P1, vec![card])
    };
    let s = discard(&retrace(&s, &RAVENS_CRIME, vec![Target::Player(P1)]));
    let s = discard(&retrace(&s, &RAVENS_CRIME, vec![Target::Player(P1)]));
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert!(s.find_in_graveyard(P0, &RAVENS_CRIME).is_some());
}

/// Syphon Life: "Target player loses 2 life and you gain 2 life. Retrace".
#[test]
fn syphon_life_retraced() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .graveyard(P0, &[SYPHON_LIFE])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&retrace(&s, &SYPHON_LIFE, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_in_graveyard(P0, &SYPHON_LIFE).is_some());
}

/// Umbra Stalker: "Chroma — Umbra Stalker's power and toughness are each
/// equal to the number of black mana symbols in the mana costs of cards in
/// your graveyard." Rulings: a characteristic-defining ability that works
/// in every zone, counting itself while in the graveyard; hybrid symbols
/// count.
#[test]
fn umbra_stalker_counts_black_symbols_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[UMBRA_STALKER])
        // {B}{B}{B} and {2}{B/G}{B/G}{B/G}: six; the opponent's don't count.
        .graveyard(P0, &[SYPHON_LIFE, WORM_HARVEST, FOREST])
        .graveyard(P1, &[SYPHON_LIFE])
        .build();
    let stalker = s.find_on_battlefield(P0, &UMBRA_STALKER).unwrap();
    assert_eq!(s.power(stalker), Some(5));
    assert_eq!(s.toughness(stalker), Some(5));
}

#[test]
fn umbra_stalker_counts_itself_in_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[UMBRA_STALKER, SYPHON_LIFE])
        .build();
    let stalker = s.find_in_graveyard(P0, &UMBRA_STALKER).unwrap();
    assert_eq!(s.power(stalker), Some(5));
}

/// Ashling, the Extinguisher: whenever it deals combat damage to a player,
/// choose target creature that player controls; that player sacrifices it
/// (regeneration doesn't help).
#[test]
fn ashling_makes_the_player_sacrifice_the_chosen_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASHLING_THE_EXTINGUISHER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let a = s
        .find_on_battlefield(P0, &ASHLING_THE_EXTINGUISHER)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let mut s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        let r = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)],
            },
            &ApplyFlags::NONE,
        );
        assert!(r.is_err(), "only a creature the damaged player controls");
        s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let _ = s.object(a);
}

/// Ashling, the Extinguisher: a blocked Ashling doesn't trigger.
#[test]
fn ashling_blocked_does_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASHLING_THE_EXTINGUISHER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let a = s
        .find_on_battlefield(P0, &ASHLING_THE_EXTINGUISHER)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareBlockers);
    let s = block(&s, P1, angel, a);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Advances to P0's next upkeep, where the trigger asks for its target.
fn upkeep_targets(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

fn counters_on(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).map(|o| o.counter(&kind)).unwrap_or(0)
}

fn life_total(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Creakwood Ghoul: "{B/G}{B/G}: Exile target card from a graveyard. You gain
/// 1 life." Either colour pays each hybrid symbol.
#[test]
fn creakwood_ghoul_exiles_a_card_and_gains_life() {
    for mana in [ManaType::Black, ManaType::Green] {
        let s = Scenario::new()
            .battlefield(P0, &[CREAKWOOD_GHOUL])
            .graveyard(P1, &[SHOCK])
            .mana(P0, mana, 2)
            .build();
        let g = s.find_on_battlefield(P0, &CREAKWOOD_GHOUL).unwrap();
        let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
        let i = ability_index(&s, g, "Exile target card from a graveyard");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                g,
                i,
                vec![Target::Object(shock)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
        assert_eq!(life_total(&s, P0), 21);
    }
}

/// Crumbling Ashes: "At the beginning of your upkeep, destroy target creature
/// with a -1/-1 counter on it." Only a creature that already has the counter
/// is a legal target, whoever controls it.
#[test]
fn crumbling_ashes_destroys_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUMBLING_ASHES, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = upkeep_targets(&s);
    // Only the creature that already has a counter is a legal target.
    for illegal in [bears, air] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "no -1/-1 counter"
        );
    }
    let s = settle_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Crumbling Ashes is mandatory: with only your own creature carrying a
/// counter, you must target it.
#[test]
fn crumbling_ashes_must_target_your_own_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUMBLING_ASHES, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = upkeep_targets(&s);
    let s = settle_stack(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Lingering Tormentor: "Fear. Persist."
#[test]
fn lingering_tormentor_has_fear() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LINGERING_TORMENTOR])
        .battlefield(P1, &[GRIZZLY_BEARS, WALKING_CORPSE])
        .build();
    let lt = s.find_on_battlefield(P0, &LINGERING_TORMENTOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let corpse = s.find_on_battlefield(P1, &WALKING_CORPSE).unwrap();
    let s = attack(&s, P0, &[lt], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, lt)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(corpse, lt)]).is_ok());
}

#[test]
fn lingering_tormentor_persists_once() {
    let s = Scenario::new()
        .hand(P1, &[HEROS_DOWNFALL, HEROS_DOWNFALL])
        .battlefield(P0, &[LINGERING_TORMENTOR])
        .mana(P1, ManaType::Black, 6)
        .active_player(P1)
        .build();
    let lt = s.find_on_battlefield(P0, &LINGERING_TORMENTOR).unwrap();
    let s = settle_stack(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(lt)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &LINGERING_TORMENTOR).unwrap();
    assert_eq!(counters_on(&s, back, CounterKind::MinusOneMinusOne), 1);
    let s = settle_stack(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(back)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &LINGERING_TORMENTOR).is_none());
    assert!(s.find_in_graveyard(P0, &LINGERING_TORMENTOR).is_some());
}

/// Merrow Bonegnawer: "{T}: Target player exiles a card from their graveyard."
/// The targeted player chooses which card.
#[test]
fn merrow_bonegnawer_makes_a_player_exile_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MERROW_BONEGNAWER])
        .graveyard(P1, &[SHOCK, GRIZZLY_BEARS])
        .build();
    let m = s.find_on_battlefield(P0, &MERROW_BONEGNAWER).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let i = ability_index(&s, m, "exiles a card from their graveyard");
    let s =
        resolve_top(&activate(&s, P0, m, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    let s = choose(&s, P1, vec![shock]);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// "Whenever you cast a black spell, you may untap this creature."
#[test]
fn merrow_bonegnawer_may_untap_for_black_spells() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[MERROW_BONEGNAWER])
            .hand(P0, &[WALKING_CORPSE])
            .mana(P0, ManaType::Black, 2)
            .build();
        let m = s.find_on_battlefield(P0, &MERROW_BONEGNAWER).unwrap();
        let s = cast(&s, P0, &WALKING_CORPSE, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(!s.object(m).unwrap().tapped, yes);
    }
}

#[test]
fn merrow_bonegnawer_ignores_nonblack_spells() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[MERROW_BONEGNAWER])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "only the spell");
}

/// Necroskitter: "Whenever a creature an opponent controls with a -1/-1
/// counter on it dies, you may return that card to the battlefield under your
/// control."
#[test]
fn necroskitter_steals_an_opponents_creature_with_a_counter() {
    for (yes, expected) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .hand(P0, &[HEROS_DOWNFALL])
            .battlefield(P0, &[NECROSKITTER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P1, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
            .mana(P0, ManaType::Black, 3)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = cast(
            &s,
            P0,
            &HEROS_DOWNFALL,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS);
        assert_eq!(mine.is_some(), expected);
        if let Some(id) = mine {
            assert_eq!(counters_on(&s, id, CounterKind::MinusOneMinusOne), 0);
        }
    }
}

#[test]
fn necroskitter_ignores_creatures_without_a_counter_and_its_own() {
    // An opponent's creature with no counter.
    let s = Scenario::new()
        .hand(P0, &[HEROS_DOWNFALL])
        .battlefield(P0, &[NECROSKITTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle_stack(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // My own creature with a counter.
    let s = Scenario::new()
        .hand(P0, &[HEROS_DOWNFALL])
        .battlefield(P0, &[NECROSKITTER, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle_stack(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Necroskitter has wither: combat damage to a creature is -1/-1 counters.
#[test]
fn necroskitter_deals_wither_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NECROSKITTER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let n = s.find_on_battlefield(P0, &NECROSKITTER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[n], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, n);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(counters_on(&s, giant, CounterKind::MinusOneMinusOne), 1);
}

/// Needle Specter: "Whenever this creature deals combat damage to a player,
/// that player discards that many cards."
#[test]
fn needle_specter_makes_the_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[NEEDLE_SPECTER])
        .hand(P1, &[SHOCK, GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let n = s.find_on_battlefield(P0, &NEEDLE_SPECTER).unwrap();
    let s = hit_unblocked(&s, n);
    let s = settle_stack(&s);
    let s = if s.pending.is_some() {
        let c = s.find_in_hand(P1, &SHOCK).unwrap();
        choose(&s, P1, vec![c])
    } else {
        s
    };
    assert_eq!(life_total(&s, P1), 19);
    assert_eq!(s.player(P1).hand.len(), 1, "one card for one damage");
}

/// Smoldering Butcher: wither.
#[test]
fn smoldering_butcher_deals_wither_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SMOLDERING_BUTCHER])
        .battlefield(P1, &[INDOMITABLE_ANCIENTS])
        .build();
    let b = s.find_on_battlefield(P0, &SMOLDERING_BUTCHER).unwrap();
    let giant = s.find_on_battlefield(P1, &INDOMITABLE_ANCIENTS).unwrap();
    let s = attack(&s, P0, &[b], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, b);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(counters_on(&s, giant, CounterKind::MinusOneMinusOne), 4);
}

/// Soot Imp: "Whenever a player casts a nonblack spell, that player loses 1
/// life." It affects every player, you included.
#[test]
fn soot_imp_drains_whoever_casts_a_nonblack_spell() {
    // An opponent casts a nonblack spell.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SOOT_IMP])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle_stack(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(life_total(&s, P1), 19);
    assert_eq!(life_total(&s, P0), 20);
    // You cast one yourself.
    let s = Scenario::new()
        .battlefield(P0, &[SOOT_IMP])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(life_total(&s, P0), 19);
}

#[test]
fn soot_imp_ignores_black_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SOOT_IMP])
        .hand(P0, &[WALKING_CORPSE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast(&s, P0, &WALKING_CORPSE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger");
}

/// Soul Reap: "Destroy target nongreen creature. Its controller loses 3 life if
/// you've cast another black spell this turn."
#[test]
fn soul_reap_destroys_a_nongreen_creature() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_REAP])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, KITCHEN_FINKS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let finks = s.find_on_battlefield(P1, &KITCHEN_FINKS).unwrap();
    for illegal in [bears, finks] {
        assert!(
            try_cast(
                &s,
                P0,
                &SOUL_REAP,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err(),
            "green (a green-white hybrid is still green)"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_REAP,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(
        life_total(&s, P1),
        20,
        "Soul Reap itself isn't another spell"
    );
}

#[test]
fn soul_reap_costs_life_after_another_black_spell() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_REAP, WALKING_CORPSE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle_stack(&cast(&s, P0, &WALKING_CORPSE, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_REAP,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(life_total(&s, P1), 17);
}

/// Soul Reap checks as it resolves: a black spell cast in response counts.
#[test]
fn soul_reap_counts_a_black_spell_cast_in_response() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_REAP, HEROS_DOWNFALL])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = cast(
        &s,
        P0,
        &SOUL_REAP,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(air)],
        Payment::from_pool(),
    );
    let s = settle_stack(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(life_total(&s, P1), 17);
}

/// Soul Snuffers: "When this creature enters, put a -1/-1 counter on each
/// creature", itself included.
#[test]
fn soul_snuffers_puts_a_counter_on_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_SNUFFERS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle_stack(&cast(&s, P0, &SOUL_SNUFFERS, vec![], Payment::from_pool()));
    let sn = s.find_on_battlefield(P0, &SOUL_SNUFFERS).unwrap();
    for id in [bears, giant, sn] {
        assert_eq!(counters_on(&s, id, CounterKind::MinusOneMinusOne), 1);
    }
    assert_eq!((s.power(sn), s.toughness(sn)), (Some(2), Some(2)));
}

/// Talara's Bane: "Target opponent reveals their hand. You choose a green or
/// white creature card from it. You gain life equal to that creature card's
/// toughness, then that player discards that card."
#[test]
fn talaras_bane_takes_a_green_or_white_creature() {
    for (pick, name_gain) in [(GRIZZLY_BEARS, 2), (ELITE_VANGUARD, 1)] {
        let s = Scenario::new()
            .hand(P0, &[TALARAS_BANE])
            .hand(P1, &[GRIZZLY_BEARS, ELITE_VANGUARD, HILL_GIANT])
            .mana(P0, ManaType::Black, 2)
            .build();
        let target = s.find_in_hand(P1, &pick).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TALARAS_BANE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = choose(&s, P0, vec![target]);
        assert_eq!(life_total(&s, P0), 20 + name_gain);
        assert!(s.find_in_graveyard(P1, &pick).is_some());
        assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
        assert_eq!(s.player(P1).hand.len(), 2);
    }
}

#[test]
fn talaras_bane_does_nothing_without_a_green_or_white_creature() {
    let s = Scenario::new()
        .hand(P0, &[TALARAS_BANE])
        .hand(P1, &[HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle_stack(&cast(
        &s,
        P0,
        &TALARAS_BANE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life_total(&s, P0), 20);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Nightmare Incursion: "Search target player's library for up to X cards,
/// where X is the number of Swamps you control, and exile them. Then that
/// player shuffles." With two Swamps: at most two, fewer allowed.
#[test]
fn nightmare_incursion_exiles_up_to_x_from_a_library() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[NIGHTMARE_INCURSION])
        .mana(P0, ManaType::Black, 6)
        .library(P1, &[FOREST, ISLAND, MOUNTAIN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIGHTMARE_INCURSION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let library = s.player(P1).library.clone();
    let pick = |ids: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(library.clone()).is_err(), "at most two");
    assert!(pick(vec![library[0]]).is_ok(), "up to");
    let s = pick(vec![library[0], library[1]]).unwrap();
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Shuffled { player, .. } if *player == P1)),
        "that player shuffles"
    );
}
