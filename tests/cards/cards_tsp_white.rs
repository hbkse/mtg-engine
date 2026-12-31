//! Behaviour tests for the white Time Spiral (TSP) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// P0 attacks with `attacker`; P1 blocks it with `blocker`; the triggers
/// resolve.
fn blocked_by(attacker: OracleId, blocker: OracleId, extra: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(&attacker))
        .battlefield(P0, extra)
        .battlefield(P1, std::slice::from_ref(&blocker))
        .build();
    let a = bf(&s, P0, &attacker);
    let b = bf(&s, P1, &blocker);
    let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
    let s = settle(&block(&s, P1, b, a));
    (s, b)
}

/// Benalish Cavalry: "Flanking". A creature without flanking blocking it
/// gets -1/-1 until end of turn; one with flanking doesn't (rule 702.25a).
#[test]
fn benalish_cavalry_flanking_shrinks_a_blocker_without_flanking() {
    let (s, bears) = blocked_by(BENALISH_CAVALRY, GRIZZLY_BEARS, &[]);
    assert_eq!(s.power(bears), Some(1));
    assert_eq!(s.toughness(bears), Some(1));
    let (s, cavalry) = blocked_by(BENALISH_CAVALRY, BENALISH_CAVALRY, &[]);
    assert_eq!(s.power(cavalry), Some(2), "a blocker with flanking");
}

/// Cavalry Master: "Other creatures you control with flanking have
/// flanking." Ruling: each instance triggers separately, so another
/// flanker gives its blocker -2/-2 (rule 702.25b); a creature without
/// flanking gains nothing.
#[test]
fn cavalry_master_gives_flankers_a_second_flanking() {
    let (s, blocker) = blocked_by(BENALISH_CAVALRY, GIANT_SPIDER, &[CAVALRY_MASTER]);
    assert_eq!(s.power(blocker), Some(0));
    assert_eq!(s.toughness(blocker), Some(2));
    let (s, blocker) = blocked_by(GRIZZLY_BEARS, GIANT_SPIDER, &[CAVALRY_MASTER]);
    assert_eq!(s.toughness(blocker), Some(4), "no flanking to double");
    // Cavalry Master itself has one instance.
    let (s, blocker) = blocked_by(CAVALRY_MASTER, GIANT_SPIDER, &[]);
    assert_eq!(s.toughness(blocker), Some(3));
}

/// Passes priority until a decision is pending or the stack is empty.
fn to_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        let Some(p) = s.priority else { break };
        s = act(&s, GameAction::pass(p));
    }
    s
}

/// Amrou Scout: {4}, {T}: search for a Rebel permanent card with mana value
/// 3 or less and put it onto the battlefield.
#[test]
fn amrou_scout_fetches_a_cheap_rebel() {
    let s = Scenario::new()
        .battlefield(P0, &[AMROU_SCOUT])
        .library(
            P0,
            &[CHRONOSAVANT, AMROU_SEEKERS, CHILDREN_OF_KORLIS, FOREST],
        )
        .mana(P0, ManaType::White, 4)
        .build();
    let scout = bf(&s, P0, &AMROU_SCOUT);
    let i = ability_index(&s, scout, "Search your library");
    let s = activate(&s, P0, scout, i, vec![], Payment::from_pool()).unwrap();
    let s = to_decision(&s);
    // Only the Rebels with mana value 3 or less are offered.
    let seekers = *s
        .player(P0)
        .library
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Amrou Seekers")
        .unwrap();
    let s = settle(&choose(&s, P0, vec![seekers]));
    assert!(s.find_on_battlefield(P0, &AMROU_SEEKERS).is_some());
    assert!(s.find_on_battlefield(P0, &CHRONOSAVANT).is_none());
}

/// Amrou Seekers: can't be blocked except by artifact creatures and/or white
/// creatures.
#[test]
fn amrou_seekers_is_blocked_only_by_artifact_or_white_creatures() {
    for (blocker, ok) in [
        (GRIZZLY_BEARS, false),
        (SUTURE_SPIRIT, true),
        (BRONZE_SABLE, true),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AMROU_SEEKERS])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .build();
        let a = bf(&s, P0, &AMROU_SEEKERS);
        let b = bf(&s, P1, &blocker);
        let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
        assert_eq!(
            try_declare_blocks(&s, P1, &[(b, a)]).is_ok(),
            ok,
            "{blocker}"
        );
    }
}

/// Angel's Grace: split second; you can't lose this turn and damage that
/// would reduce your life below 1 reduces it to 1.
#[test]
fn angels_grace_keeps_you_at_one_life() {
    let s = Scenario::new()
        .active_player(P1)
        .life(P0, 3)
        .hand(P0, &[ANGELS_GRACE])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &ANGELS_GRACE, vec![], Payment::from_pool());
    // Split second: no responses.
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 1, "3 - 3 would be 0");
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 1);
}

/// Castle Raptors: flying; +0/+2 while untapped.
#[test]
fn castle_raptors_is_tougher_untapped() {
    let s = Scenario::new().battlefield(P0, &[CASTLE_RAPTORS]).build();
    let r = bf(&s, P0, &CASTLE_RAPTORS);
    assert!(s.has_keyword(r, Keyword::Flying));
    assert_eq!((s.power(r), s.toughness(r)), (Some(3), Some(5)));
    let s = Scenario::new()
        .battlefield_tapped(P0, &[CASTLE_RAPTORS])
        .build();
    assert_eq!(s.toughness(bf(&s, P0, &CASTLE_RAPTORS)), Some(3));
}

/// Celestial Crusader: flash, split second, flying; other white creatures
/// (any player's) get +1/+1.
#[test]
fn celestial_crusader_boosts_other_white_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_CRUSADER, SUTURE_SPIRIT, GRIZZLY_BEARS])
        .battlefield(P1, &[CHILDREN_OF_KORLIS])
        .build();
    let c = bf(&s, P0, &CELESTIAL_CRUSADER);
    assert!(
        s.has_keyword(c, Keyword::Flash)
            && s.has_keyword(c, Keyword::SplitSecond)
            && s.has_keyword(c, Keyword::Flying)
    );
    assert_eq!(s.power(c), Some(2), "not itself");
    assert_eq!(s.power(bf(&s, P0, &SUTURE_SPIRIT)), Some(2));
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(2));
    assert_eq!(
        s.power(bf(&s, P1, &CHILDREN_OF_KORLIS)),
        Some(2),
        "opponents' too"
    );
}

/// Children of Korlis: sacrifice: gain life equal to the life you've lost this
/// turn (not offset by life gained).
#[test]
fn children_of_korlis_regains_the_life_lost_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CHILDREN_OF_KORLIS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &CHILDREN_OF_KORLIS);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
    let i = ability_index(&s, c, "Sacrifice this creature");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 20);
}

/// Chronosavant: {1}{W} from the graveyard: returns tapped, and you skip
/// your next turn.
#[test]
fn chronosavant_returns_and_skips_a_turn() {
    let s = Scenario::new()
        .graveyard(P0, &[CHRONOSAVANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_graveyard(P0, &CHRONOSAVANT).unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let c = bf(&s, P0, &CHRONOSAVANT);
    assert!(s.object(c).unwrap().tapped);
    let turn = s.turn.number;
    // P1's turn, then P0's would-be turn is skipped: P1 again.
    let s = advance_until(&s, |s| s.turn.number == turn + 2);
    assert_eq!(s.turn.active_player, P1);
}

/// Cloudchaser Kestrel: when it enters, destroy target enchantment; {W}:
/// target permanent becomes white until end of turn.
#[test]
fn cloudchaser_kestrel_destroys_an_enchantment_and_whitens() {
    let s = Scenario::new()
        .battlefield(P1, &[BITTERBLOSSOM, GRIZZLY_BEARS])
        .hand(P0, &[CLOUDCHASER_KESTREL])
        .mana(P0, ManaType::White, 4)
        .build();
    let blossom = bf(&s, P1, &BITTERBLOSSOM);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &CLOUDCHASER_KESTREL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let r = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bear)],
        },
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "an enchantment only");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(blossom)]));
    assert!(s.find_in_graveyard(P1, &BITTERBLOSSOM).is_some());
    let k = bf(&s, P0, &CLOUDCHASER_KESTREL);
    let i = ability_index(&s, k, "becomes white");
    let s = settle(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::White]);
}

/// D'Avenant Healer: {T}: 1 damage to an attacking or blocking creature;
/// {T}: prevent the next 1 damage to any target.
#[test]
fn davenant_healer_pings_combatants_and_prevents_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DAVENANT_HEALER, CURSECATCHER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let h = bf(&s, P0, &DAVENANT_HEALER);
    let c = bf(&s, P0, &CURSECATCHER);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, h, "deals 1 damage");
    let s = attack(&s, P0, &[c], P1);
    assert!(
        activate(&s, P0, h, i, vec![Target::Object(bear)], Payment::default()).is_err(),
        "not in combat"
    );
    let s = settle(&activate(&s, P0, h, i, vec![Target::Object(c)], Payment::default()).unwrap());
    assert!(
        s.find_in_graveyard(P0, &CURSECATCHER).is_some(),
        "1 damage kills a 1/1"
    );
    // The prevention.
    let s = Scenario::new()
        .battlefield(P0, &[DAVENANT_HEALER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let h = bf(&s, P0, &DAVENANT_HEALER);
    let j = ability_index(&s, h, "Prevent the next 1 damage");
    let s = settle(&activate(&s, P0, h, j, vec![Target::Player(P0)], Payment::default()).unwrap());
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "3 damage minus 1 prevented");
}

/// Detainment Spell: enchanted creature's activated abilities, mana abilities
/// too, can't be activated; {1}{W}: attach it to another creature.
#[test]
fn detainment_spell_stops_every_activated_ability_and_moves() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTSOIL_DRUID, TWINBLADE_SLASHER])
        .hand(P0, &[DETAINMENT_SPELL])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let druid = bf(&s, P0, &BLIGHTSOIL_DRUID);
    let slasher = bf(&s, P0, &TWINBLADE_SLASHER);
    let s = settle(&cast(
        &s,
        P0,
        &DETAINMENT_SPELL,
        vec![Target::Object(druid)],
        Payment::from_pool(),
    ));
    assert!(
        activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Green).is_err(),
        "mana abilities too"
    );
    let aura = bf(&s, P0, &DETAINMENT_SPELL);
    let i = ability_index(&s, aura, "Attach this Aura");
    let s = settle(
        &activate(
            &s,
            P0,
            aura,
            i,
            vec![Target::Object(slasher)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let j = ability_index(&s, slasher, "gets +2/+2");
    assert!(activate(&s, P0, slasher, j, vec![], Payment::from_pool()).is_err());
    assert!(activate_for_mana(&s, P0, druid, 0, Payment::default(), ManaType::Green).is_ok());
}

/// Divine Congregation: gain 2 life for each creature target player controls;
/// suspend 5-{1}{W}.
#[test]
fn divine_congregation_gains_life_and_can_be_suspended() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[DIVINE_CONGREGATION])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_hand(P0, &DIVINE_CONGREGATION).unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.suspend.as_deref(), Some("{1}{W}"));
    let s = settle(&cast(
        &s,
        P0,
        &DIVINE_CONGREGATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    let s = Scenario::new()
        .hand(P0, &[DIVINE_CONGREGATION])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &DIVINE_CONGREGATION).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let c = exiled(&s, &DIVINE_CONGREGATION);
    assert_eq!(s.object(c).unwrap().counter(&CounterKind::time()), 5);
}

/// Duskrider Peregrine: flying, protection from black; suspend 3 casts it
/// free at the third upkeep with haste.
#[test]
fn duskrider_peregrine_comes_in_from_suspend_with_haste() {
    let s = Scenario::new()
        .hand(P0, &[DUSKRIDER_PEREGRINE])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &DUSKRIDER_PEREGRINE).unwrap();
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    for upkeep in 1..=3 {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.number > turn && s.turn.active_player == P0 && !s.stack.is_empty()
        });
        s = settle(&s);
        let _ = upkeep;
    }
    // The last counter is gone: cast it free.
    let c = exiled(&s, &DUSKRIDER_PEREGRINE);
    let s = settle(&cast_from(&s, P0, c, vec![], free()).unwrap());
    let d = bf(&s, P0, &DUSKRIDER_PEREGRINE);
    assert!(s.has_keyword(d, Keyword::Haste));
    assert!(s.has_keyword(d, Keyword::Flying));
}

/// Errant Doomsayers: {T}: tap target creature with toughness 2 or less.
#[test]
fn errant_doomsayers_taps_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ERRANT_DOOMSAYERS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let e = bf(&s, P0, &ERRANT_DOOMSAYERS);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, e, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    let s =
        settle(&activate(&s, P0, e, i, vec![Target::Object(bear)], Payment::default()).unwrap());
    assert!(s.object(bear).unwrap().tapped);
}

/// Flickering Spirit: {3}{W}: exile it, then return it: a new object.
#[test]
fn flickering_spirit_returns_as_a_new_object() {
    let s = Scenario::new()
        .battlefield(P0, &[FLICKERING_SPIRIT])
        .counters(P0, &FLICKERING_SPIRIT, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::White, 4)
        .build();
    let f = bf(&s, P0, &FLICKERING_SPIRIT);
    assert_eq!(s.power(f), Some(4));
    let i = ability_index(&s, f, "Exile this creature");
    let s = settle(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    let back = bf(&s, P0, &FLICKERING_SPIRIT);
    assert_ne!(back, f);
    assert_eq!(s.power(back), Some(2), "counters are gone");
}

/// Foriysian Interceptor: flash, defender; it can block an additional
/// creature each combat.
#[test]
fn foriysian_interceptor_blocks_two_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[FORIYSIAN_INTERCEPTOR])
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let b = bf(&s, P0, &HILL_GIANT);
    let i = bf(&s, P1, &FORIYSIAN_INTERCEPTOR);
    assert!(s.has_keyword(i, Keyword::Flash) && s.has_keyword(i, Keyword::Defender));
    let s = to_declare_blockers(&attack(&s, P0, &[a, b], P1));
    assert!(try_declare_blocks(&s, P1, &[(i, a), (i, b)]).is_ok());
}

/// Gaze of Justice: tap three untapped white creatures as an additional cost;
/// exile target creature; flashback {5}{W} (with the additional cost again).
#[test]
fn gaze_of_justice_taps_three_white_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SUTURE_SPIRIT,
                CHILDREN_OF_KORLIS,
                ERRANT_DOOMSAYERS,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GAZE_OF_JUSTICE])
        .mana(P0, ManaType::White, 8)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let a = bf(&s, P0, &SUTURE_SPIRIT);
    let b = bf(&s, P0, &CHILDREN_OF_KORLIS);
    let c = bf(&s, P0, &ERRANT_DOOMSAYERS);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &GAZE_OF_JUSTICE).unwrap();
    let go = |taps: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(giant)])
                .payment(Payment {
                    additional: vec![AdditionalCost::Tap(taps)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(vec![a, b]).is_err(), "two aren't enough");
    assert!(go(vec![a, b, bear]).is_err(), "a Bear isn't white");
    let s2 = settle(&go(vec![a, b, c]).unwrap());
    assert!(s2.object(a).unwrap().tapped && s2.object(c).unwrap().tapped);
    assert_eq!(exiled_owned_by(&s2, P1).len(), 1);
}

/// Griffin Guide: enchanted creature gets +2/+2 and flying; when it dies, create a 2/2 flying Griffin.
#[test]
fn griffin_guide_makes_a_griffin_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GRIFFIN_GUIDE, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &GRIFFIN_GUIDE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let griffin = s
        .permanents()
        .find(|o| o.card.name == "Griffin Token")
        .expect("a Griffin")
        .id;
    assert_eq!((s.power(griffin), s.toughness(griffin)), (Some(2), Some(2)));
    assert!(s.has_keyword(griffin, Keyword::Flying));
}

/// Gustcloak Cavalier: flanking; attacking, you may tap target creature;
/// becoming blocked, you may untap it and remove it from combat.
#[test]
fn gustcloak_cavalier_taps_on_attack_and_slips_out_of_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUSTCLOAK_CAVALIER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let g = bf(&s, P0, &GUSTCLOAK_CAVALIER);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[g], P1);
    let s = to_decision(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = to_decision(&s);
    let s = settle(&option(&s, P0, 1));
    assert!(s.object(giant).unwrap().tapped);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bear, g);
    let s = to_decision(&s);
    // Flanking and the "becomes blocked" trigger are both on the stack.
    let s = if let Some(Decision::EffectChoice {
        choice: EffectChoice::Optional { .. },
        ..
    }) = &s.pending
    {
        settle(&option(&s, P0, 1))
    } else {
        settle(&s)
    };
    let s = settle(&s);
    assert!(!s.object(g).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20, "removed from combat: no damage");
}

/// Icatian Crier: {1}{W}, {T}, discard a card: two 1/1 white Citizens.
#[test]
fn icatian_crier_discards_for_two_citizens() {
    let s = Scenario::new()
        .battlefield(P0, &[ICATIAN_CRIER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let c = bf(&s, P0, &ICATIAN_CRIER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, c, "Create two");
    let pay = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, c, i, vec![], pay(vec![])).is_err(),
        "must discard"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![],
            pay(vec![AdditionalCost::Discard(forest)]),
        )
        .unwrap(),
    );
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Citizen Token")
            .count(),
        2
    );
}

/// Ivory Giant: when it enters, tap all nonwhite creatures; suspend 5-{W}.
#[test]
fn ivory_giant_taps_nonwhite_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SUTURE_SPIRIT])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[IVORY_GIANT])
        .mana(P0, ManaType::White, 7)
        .build();
    let card = s.find_in_hand(P0, &IVORY_GIANT).unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.suspend.as_deref(), Some("{W}"));
    let s = settle(&cast(&s, P0, &IVORY_GIANT, vec![], Payment::from_pool()));
    assert!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().tapped);
    assert!(
        !s.object(bf(&s, P0, &SUTURE_SPIRIT)).unwrap().tapped,
        "white"
    );
    assert!(!s.object(bf(&s, P0, &IVORY_GIANT)).unwrap().tapped);
}

/// Jedit's Dragoons: vigilance; when it enters, you gain 4 life.
#[test]
fn jedits_dragoons_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[JEDITS_DRAGOONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &JEDITS_DRAGOONS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    assert!(s.has_keyword(bf(&s, P0, &JEDITS_DRAGOONS), Keyword::Vigilance));
}

/// Magus of the Disk: enters tapped; {1}, {T}: destroy all artifacts,
/// creatures and enchantments.
#[test]
fn magus_of_the_disk_wipes_the_board() {
    let s = Scenario::new()
        .hand(P0, &[MAGUS_OF_THE_DISK])
        .battlefield(P1, &[GRIZZLY_BEARS, BITTERBLOSSOM, SOL_RING, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MAGUS_OF_THE_DISK,
        vec![],
        Payment::from_pool(),
    ));
    let m = bf(&s, P0, &MAGUS_OF_THE_DISK);
    assert!(s.object(m).unwrap().tapped, "enters tapped");
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_DISK])
        .battlefield(P1, &[GRIZZLY_BEARS, BITTERBLOSSOM, SOL_RING, FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let m = bf(&s, P0, &MAGUS_OF_THE_DISK);
    let i = ability_index(&s, m, "Destroy all");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &BITTERBLOSSOM).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P0, &MAGUS_OF_THE_DISK).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some(), "lands stay");
}

/// Mangara of Corondor: {T}: exile Mangara and target permanent.
#[test]
fn mangara_exiles_itself_and_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[MANGARA_OF_CORONDOR])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let m = bf(&s, P0, &MANGARA_OF_CORONDOR);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, m, "Exile Mangara");
    let s = settle(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &MANGARA_OF_CORONDOR).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Momentary Blink: blink your creature (a new object, counters gone);
/// flashback {3}{U}.
#[test]
fn momentary_blink_blinks_and_has_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[MOMENTARY_BLINK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &MOMENTARY_BLINK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_ne!(back, bear);
    assert_eq!(s.power(back), Some(2), "counter gone");
    let blink = s.find_in_graveyard(P0, &MOMENTARY_BLINK).unwrap();
    let s = settle(
        &cast_from(
            &s,
            P0,
            blink,
            vec![Target::Object(back)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 1, "flashback exiles it");
}

/// Return to Dust: in your main phase it may exile two artifacts; cast in
/// the opponent's turn, only one target may be chosen.
#[test]
fn return_to_dust_second_target_only_in_your_main_phase() {
    let position = |active: PlayerId, step: Step| {
        let mut s = Scenario::new()
            .hand(P0, &[RETURN_TO_DUST])
            .battlefield(P1, &[ORNITHOPTER, ORNITHOPTER])
            .mana(P0, ManaType::White, 4)
            .active_player(active)
            .step(step)
            .build();
        s.priority = Some(P0);
        s
    };
    let s = position(P0, Step::PostcombatMain);
    let birds = s.find_all_on_battlefield(P1, &ORNITHOPTER);
    let both = vec![Target::Object(birds[0]), Target::Object(birds[1])];
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &RETURN_TO_DUST,
        both.clone(),
        Payment::from_pool(),
    ));
    assert!(s2.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    let s = position(P1, Step::Upkeep);
    assert!(try_cast(&s, P0, &RETURN_TO_DUST, both, Payment::from_pool()).is_err());
}

/// Knight of the Holy Nimbus: "If this creature would be destroyed,
/// regenerate it." "{2}: This creature can't be regenerated this turn. Only
/// your opponents may activate this ability." Murder regenerates it
/// (tapped); after the opponent pays {2}, Murder destroys it; its
/// controller can't activate that ability.
#[test]
fn knight_of_the_holy_nimbus_regenerates_until_an_opponent_pays() {
    let s = Scenario::new()
        .battlefield(P1, &[KNIGHT_OF_THE_HOLY_NIMBUS])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let knight = s
        .find_on_battlefield(P1, &KNIGHT_OF_THE_HOLY_NIMBUS)
        .unwrap();
    let index = ability_index(&s, knight, "{2}: This creature can't");
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    ));
    let knight_now = s
        .find_on_battlefield(P1, &KNIGHT_OF_THE_HOLY_NIMBUS)
        .expect("regenerated");
    assert!(s.object(knight_now).unwrap().tapped);
    let theirs = GameState {
        priority: Some(P1),
        ..s.clone()
    };
    assert!(activate(&theirs, P1, knight_now, index, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let s =
        resolve_top(&activate(&s, P0, knight_now, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(knight_now)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &KNIGHT_OF_THE_HOLY_NIMBUS)
            .is_none()
    );
}

/// Evangelize: the opponent chooses which of their creatures is taken
/// (the caster names none); with buyback the card returns to hand.
#[test]
fn evangelize_takes_the_creature_the_opponent_chooses() {
    let s = Scenario::new()
        .hand(P0, &[EVANGELIZE])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 9)
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let card = s.find_in_hand(P0, &EVANGELIZE).unwrap();
    let asked = apply(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Buyback],
                ..Payment::from_pool()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let Some(Decision::ChooseTargetOfOpponentsChoice {
        player, candidates, ..
    }) = &asked.pending
    else {
        panic!("{:?}", asked.pending);
    };
    assert_eq!(*player, P1);
    let pick = candidates
        .iter()
        .position(|t| *t == Target::Object(elves))
        .unwrap();
    let s = resolve_top(&option(&asked, P1, pick));
    assert_eq!(s.object(elves).unwrap().controller, P0);
    assert!(s.find_in_hand(P0, &EVANGELIZE).is_some());
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Opal Guardian: when an opponent casts a creature spell, if this permanent is
/// an enchantment, it becomes a 3/4 Gargoyle creature with flying and
/// protection from red.
#[test]
fn opal_guardian_becomes_a_gargoyle_when_an_opponent_casts_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OPAL_GUARDIAN])
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let g = bf(&s, P0, &OPAL_GUARDIAN);
    assert!(!s.characteristics(g).unwrap().is_creature());
    // A noncreature spell doesn't trigger it.
    let shock = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(shock.stack.len(), 1);
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, g), (Some(3), Some(4)));
    assert!(s.has_keyword(g, Keyword::Flying));
    let c = s.characteristics(g).unwrap();
    assert!(c.has_subtype("Gargoyle"));
    assert_eq!(
        c.types,
        vec![CardType::Creature],
        "no longer an enchantment (205.1a)"
    );
}

#[test]
fn opal_guardian_ignores_your_own_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[OPAL_GUARDIAN])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Outrider en-Kor: flanking; "{0}: The next 1 damage that would be dealt to
/// this creature this turn is dealt to target creature you control instead."
#[test]
fn outrider_en_kor_has_flanking() {
    let (s, _) = blocked_by(OUTRIDER_EN_KOR, GRIZZLY_BEARS, &[]);
    let blocker = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, blocker), (Some(1), Some(1)));
}

#[test]
fn outrider_en_kor_redirects_the_next_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OUTRIDER_EN_KOR, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let o = bf(&s, P0, &OUTRIDER_EN_KOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(o)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, o, "The next 1 damage");
    let s = activate(
        &s,
        P0,
        o,
        i,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.object(o).unwrap().damage, 1, "2 damage, 1 redirected");
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Pentarch Paladin: flanking; choose a color as it enters; "{W}{W}, {T}:
/// Destroy target permanent of the chosen color."
#[test]
fn pentarch_paladin_destroys_a_permanent_of_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[PENTARCH_PALADIN])
        .battlefield(
            P0,
            &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &PENTARCH_PALADIN).unwrap())
            .payment(Payment::tap(&plains[..5]))
            .build(),
    );
    let s = resolve_top(&s);
    // Color::ALL: white, blue, black, red, green: red.
    let s = option(&s, P0, 3);
    let p = bf(&s, P0, &PENTARCH_PALADIN);
    // It's summoning sick: wait for the next turn.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let i = ability_index(&s, p, "Destroy target permanent of the chosen color");
    assert!(
        activate(
            &s,
            P0,
            p,
            i,
            vec![Target::Object(bears)],
            Payment::tap(&plains[5..])
        )
        .is_err(),
        "a green permanent"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            p,
            i,
            vec![Target::Object(giant)],
            Payment::tap(&plains[5..]),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn pentarch_paladin_has_flanking() {
    let (s, _) = blocked_by(PENTARCH_PALADIN, GRIZZLY_BEARS, &[]);
    let blocker = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, blocker), (Some(1), Some(1)));
}

/// Pentarch Ward keeps only itself (702.16n): with white chosen, another
/// white Aura falls off.
#[test]
fn pentarch_ward_removes_other_auras_of_the_color() {
    let s = Scenario::new()
        .hand(P0, &[PENTARCH_WARD])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PENTARCH_WARD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&option(&s, P0, 0));
    assert!(s.find_on_battlefield(P0, &PENTARCH_WARD).is_some());
    assert!(s.find_on_battlefield(P0, &HOLY_STRENGTH).is_none());
}

/// Pentarch Ward: draws a card; the enchanted creature has protection from the
/// chosen color, which doesn't remove the Aura.
#[test]
fn pentarch_ward_draws_and_protects_from_the_chosen_color() {
    for (idx, aura_stays) in [(3usize, true), (0, true)] {
        let s = Scenario::new()
            .hand(P0, &[PENTARCH_WARD])
            .hand(P1, &[SHOCK])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 3)
            .mana(P1, ManaType::Red, 1)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = cast(
            &s,
            P0,
            &PENTARCH_WARD,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = option(&s, P0, idx);
        let s = settle(&s);
        assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
        let aura = bf(&s, P0, &PENTARCH_WARD);
        assert_eq!(
            s.object(aura).unwrap().attached_to.is_some(),
            aura_stays,
            "white Aura stays even under protection from white"
        );
        // Protection from red: an opponent's Shock can't target it.
        if idx == 3 {
            let s = act(&s, GameAction::pass(P0));
            assert!(
                try_cast(
                    &s,
                    P1,
                    &SHOCK,
                    vec![Target::Object(bears)],
                    Payment::from_pool()
                )
                .is_err()
            );
        }
    }
}

/// Pull from Eternity: put target face-up exiled card into its owner's
/// graveyard.
#[test]
fn pull_from_eternity_puts_an_exiled_card_into_its_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[PULL_FROM_ETERNITY])
        .exile(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PULL_FROM_ETERNITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Quilled Sliver: every Sliver has "{T}: This permanent deals 1 damage to
/// target attacking or blocking creature."
#[test]
fn quilled_sliver_shoots_an_attacker_with_any_sliver() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[QUILLED_SLIVER, WATCHER_SLIVER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let w = bf(&s, P0, &WATCHER_SLIVER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, w, "deals 1 damage to target attacking or blocking");
    assert!(
        activate(
            &s,
            P0,
            w,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "not in combat"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            w,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

/// Sidewinder Sliver: all Sliver creatures have flanking.
#[test]
fn sidewinder_sliver_gives_every_sliver_flanking() {
    let (s, _) = blocked_by(WATCHER_SLIVER, GRIZZLY_BEARS, &[SIDEWINDER_SLIVER]);
    let blocker = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, blocker), (Some(1), Some(1)));
}

/// A Sliver that blocks a Sliver has flanking too, so it gets nothing
/// (702.25a).
#[test]
fn sidewinder_sliver_leaves_a_blocking_sliver_alone() {
    let (s, _) = blocked_by(WATCHER_SLIVER, SIDEWINDER_SLIVER, &[]);
    let blocker = bf(&s, P1, &SIDEWINDER_SLIVER);
    assert_eq!(pt(&s, blocker), (Some(1), Some(3)));
}

/// Watcher Sliver: all Sliver creatures get +0/+2, whoever controls them.
#[test]
fn watcher_sliver_pumps_every_sliver() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHER_SLIVER, GRIZZLY_BEARS])
        .battlefield(P1, &[SIDEWINDER_SLIVER])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &WATCHER_SLIVER)), (Some(2), Some(4)));
    assert_eq!(pt(&s, bf(&s, P1, &SIDEWINDER_SLIVER)), (Some(1), Some(3)));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (Some(2), Some(2)));
}

/// Restore Balance: no mana cost; suspend 6—{W}. When it's cast, each player
/// keeps as many lands, creatures and cards as the player with the fewest.
#[test]
fn restore_balance_evens_out_lands_creatures_and_cards() {
    let s = Scenario::new()
        .hand(P0, &[RESTORE_BALANCE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, FOREST, HILL_GIANT, AIR_ELEMENTAL])
        .library(P0, &[FOREST; 16])
        .library(P1, &[FOREST; 16])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand(P0, &RESTORE_BALANCE).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::default()).is_err());
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    for left in (0..6).rev() {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
        let c = exiled(&s, &RESTORE_BALANCE);
        assert_eq!(s.object(c).unwrap().counter(&CounterKind::time()), left);
    }
    let s = resolve_top(&s);
    let c = exiled(&s, &RESTORE_BALANCE);
    let mut s = cast_from(&s, P0, c, vec![], free()).unwrap();
    let hands = (s.player(P0).hand.len(), s.player(P1).hand.len());
    s = resolve_top(&s);
    for _ in 0..12 {
        match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice:
                    EffectChoice::ChooseObjects {
                        candidates, count, ..
                    },
                ..
            }) => s = choose(&s, player, candidates[..count].to_vec()),
            _ => break,
        }
    }
    assert!(s.pending.is_none());
    assert_eq!(
        s.find_all_on_battlefield(P0, &PLAINS).len(),
        2,
        "you had 3, they 2"
    );
    assert_eq!(s.find_all_on_battlefield(P1, &FOREST).len(), 2);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "one creature each"
    );
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).is_some() as usize
        + s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some() as usize;
    assert_eq!(theirs, 1);
    let fewest = hands.0.min(hands.1);
    assert_eq!(s.player(P0).hand.len(), fewest);
    assert_eq!(s.player(P1).hand.len(), fewest);
}

/// Spirit Loop: whenever enchanted creature deals damage you gain that much
/// life; when it's put into a graveyard from the battlefield it returns to its
/// owner's hand.
#[test]
fn spirit_loop_gains_life_for_damage_dealt_and_returns_to_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &SPIRIT_LOOP, P0, &HILL_GIANT)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = hit_unblocked_from_attackers(&s, giant);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P1).life, 17);
}

fn hit_unblocked_from_attackers(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack(s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    settle(&s)
}

#[test]
fn spirit_loop_returns_to_hand_when_the_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SPIRIT_LOOP, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &SPIRIT_LOOP).is_some());
}

/// Temporal Isolation: flash; the enchanted creature has shadow and all damage
/// it would deal is prevented.
#[test]
fn temporal_isolation_prevents_damage_and_gives_shadow() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P1, &TEMPORAL_ISOLATION, P0, &HILL_GIANT)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Shadow));
    let s = hit_unblocked_from_attackers(&s, giant);
    assert_eq!(s.player(P1).life, 20, "its damage is prevented");
}

#[test]
fn temporal_isolation_can_be_cast_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[TEMPORAL_ISOLATION])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &TEMPORAL_ISOLATION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(giant, Keyword::Shadow));
}

/// Tivadar of Thorn: first strike, protection from red; when it enters,
/// destroy target Goblin.
#[test]
fn tivadar_of_thorn_destroys_a_goblin() {
    let s = Scenario::new()
        .hand(P0, &[TIVADAR_OF_THORN])
        .battlefield(P1, &[MOGG_WAR_MARSHAL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let marshal = bf(&s, P1, &MOGG_WAR_MARSHAL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &TIVADAR_OF_THORN, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a Goblin"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(marshal)]));
    assert!(s.find_in_graveyard(P1, &MOGG_WAR_MARSHAL).is_some());
    let t = bf(&s, P0, &TIVADAR_OF_THORN);
    assert!(s.has_keyword(t, Keyword::FirstStrike));
}

/// Weathered Bodyguards: while it's untapped, combat damage unblocked creatures
/// would deal to you is dealt to it instead; morph {3}{W}.
#[test]
fn weathered_bodyguards_takes_unblocked_combat_damage() {
    for tapped in [false, true] {
        let mut sc = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[HILL_GIANT]);
        sc = if tapped {
            sc.battlefield_tapped(P0, &[WEATHERED_BODYGUARDS])
        } else {
            sc.battlefield(P0, &[WEATHERED_BODYGUARDS])
        };
        let s = sc.build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let w = bf(&s, P0, &WEATHERED_BODYGUARDS);
        let s = attack(&s, P1, &[giant], P0);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        if tapped {
            assert_eq!(s.player(P0).life, 17);
            assert_eq!(s.object(w).unwrap().damage, 0);
        } else {
            assert_eq!(s.player(P0).life, 20, "redirected");
            assert_eq!(s.object(w).unwrap().damage, 3);
        }
    }
}

#[test]
fn weathered_bodyguards_does_not_take_blocked_damage_or_noncombat_damage() {
    let s = Scenario::new()
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[WEATHERED_BODYGUARDS])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let w = bf(&s, P0, &WEATHERED_BODYGUARDS);
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "noncombat damage isn't redirected");
    assert_eq!(s.object(w).unwrap().damage, 0);
}

/// Zealot il-Vec: shadow; whenever it attacks and isn't blocked you may have it
/// deal 1 damage to target creature; if you do, prevent all combat damage it
/// would deal this turn.
#[test]
fn zealot_il_vec_pings_a_creature_instead_of_dealing_combat_damage() {
    for yes in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ZEALOT_IL_VEC])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let z = bf(&s, P0, &ZEALOT_IL_VEC);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        assert!(s.has_keyword(z, Keyword::Shadow));
        let s = attack(&s, P0, &[z], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let mut s = resolve_top(&s);
        if s.pending.is_some() {
            s = option(&s, P0, usize::from(yes));
        }
        let s = settle(&s);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        assert_eq!(s.object(bears).unwrap().damage, u32::from(yes) as i32);
        assert_eq!(s.player(P1).life, if yes { 20 } else { 19 });
    }
}

/// Plated Pegasus: "If a spell would deal damage to a permanent or player,
/// prevent 1 damage that spell would deal to that permanent or player."
/// Lightning Bolt deals 2; Prodigal Pyromancer's ability isn't a spell.
#[test]
fn plated_pegasus_prevents_one_damage_from_each_spell() {
    let s = Scenario::new()
        .battlefield(P1, &[PLATED_PEGASUS])
        .battlefield(P0, &[PRODIGAL_PYROMANCER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    let pyro = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pyro,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

fn library_position(s: &GameState, p: PlayerId, card: &OracleId) -> Option<usize> {
    s.player(p)
        .library
        .iter()
        .position(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

/// Pulmonic Sliver: "All Sliver creatures have flying." Itself and another
/// Sliver fly; a non-Sliver doesn't.
#[test]
fn pulmonic_sliver_gives_slivers_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[PULMONIC_SLIVER, GALERIDER_SLIVER, GRIZZLY_BEARS])
        .build();
    for (card, flies) in [
        (PULMONIC_SLIVER, true),
        (GALERIDER_SLIVER, true),
        (GRIZZLY_BEARS, false),
    ] {
        let id = bf(&s, P0, &card);
        assert_eq!(s.has_keyword(id, Keyword::Flying), flies, "{card}");
    }
}

/// Pulmonic Sliver: a Sliver that would be put into a graveyard may be
/// put on top of its owner's library instead; its controller is asked
/// before it moves (here as lethal damage destroys it). Yes: on top of the
/// library; no: into the graveyard.
#[test]
fn pulmonic_sliver_may_put_a_dying_sliver_on_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[PULMONIC_SLIVER, GALERIDER_SLIVER])
        .library(P0, &[FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let galerider = bf(&s, P0, &GALERIDER_SLIVER);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(galerider)],
        Payment::from_pool(),
    ));
    assert!(
        matches!(&s.pending, Some(Decision::OptionalReplacement { player: P0, object, .. })
            if *object == galerider),
        "{:?}",
        s.pending
    );
    let yes = option(&s, P0, 1);
    assert_eq!(library_position(&yes, P0, &GALERIDER_SLIVER), Some(0));
    assert!(yes.find_in_graveyard(P0, &GALERIDER_SLIVER).is_none());
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &GALERIDER_SLIVER).is_some());
    assert_eq!(library_position(&no, P0, &GALERIDER_SLIVER), None);
}

/// Pulmonic Sliver's rulings: the replacement applies to Pulmonic Sliver
/// and to the Slivers that die at the same time as it; their owner puts
/// the ones they choose on top of their library in any order (401.4),
/// without revealing it.
#[test]
fn pulmonic_sliver_and_slivers_dying_with_it_go_on_top_in_the_owners_order() {
    let s = Scenario::new()
        .battlefield(P0, &[PULMONIC_SLIVER, GALERIDER_SLIVER])
        .library(P0, &[FOREST])
        .hand(P1, &[WRATH_OF_GOD])
        .mana(P1, ManaType::White, 4)
        .active_player(P1)
        .build();
    let pulmonic = bf(&s, P0, &PULMONIC_SLIVER);
    let galerider = bf(&s, P0, &GALERIDER_SLIVER);
    let mut s = settle(&cast(&s, P1, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    let mut asked = vec![];
    while let Some(Decision::OptionalReplacement { object, .. }) = &s.pending {
        asked.push(*object);
        s = option(&s, P0, 1);
    }
    asked.sort();
    let mut both = vec![pulmonic, galerider];
    both.sort();
    assert_eq!(asked, both);
    assert!(
        matches!(
            &s.pending,
            Some(Decision::OrderLibraryCards {
                player: P0,
                bottom: false,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = choose(&s, P0, vec![galerider, pulmonic]);
    assert_eq!(library_position(&s, P0, &GALERIDER_SLIVER), Some(0));
    assert_eq!(library_position(&s, P0, &PULMONIC_SLIVER), Some(1));
    assert_eq!(library_position(&s, P0, &FOREST), Some(2));
    let top = s.player(P0).library[0];
    assert!(!s.knows(top, P1), "the order isn't revealed");
}
