//! Behaviour tests for the white Duskmourn: House of Horror (DSK) cards:
//! each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn glimmer_tokens(s: &GameState) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            let o = s.object(**id).unwrap();
            o.card.is_token && o.card.name == "Glimmer Token"
        })
        .count()
}

/// Glimmer Seeker: "Survival — At the beginning of your second main phase,
/// if this creature is tapped, draw a card if you control a Glimmer
/// creature. If you don't control a Glimmer creature, create a 1/1 white
/// Glimmer enchantment creature token." Tapped and no Glimmer: the token.
#[test]
fn glimmer_seeker_creates_a_glimmer_when_you_have_none() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[GLIMMER_SEEKER])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(glimmer_tokens(&s), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
    let token = s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Glimmer Token")
        .unwrap();
    let c = s.characteristics(*token).unwrap();
    assert_eq!((s.power(*token), s.toughness(*token)), (Some(1), Some(1)));
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Creature));
}

/// Glimmer Seeker with a Glimmer creature you control: draws instead.
#[test]
fn glimmer_seeker_draws_when_you_control_a_glimmer() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[GLIMMER_SEEKER])
        .battlefield(P0, &[ENDURING_COURAGE])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(glimmer_tokens(&s), 0);
}

/// Survival needs the creature tapped: untapped, nothing triggers.
#[test]
fn glimmer_seeker_does_nothing_untapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[GLIMMER_SEEKER])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
}

/// Survival is "your" second main phase: the opponent's doesn't trigger it.
#[test]
fn glimmer_seeker_ignores_the_opponents_second_main_phase() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[GLIMMER_SEEKER])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
}

/// Unwanted Remake: "Destroy target creature. Its controller manifests
/// dread."
#[test]
fn unwanted_remake_destroys_and_its_controller_manifests_dread() {
    let s = Scenario::new()
        .hand(P0, &[UNWANTED_REMAKE])
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[LIGHTNING_BOLT, ISLAND, FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &UNWANTED_REMAKE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P1, "its controller chooses");
    let s = choose(&s, P1, vec![looked[0]]);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(s.object(id).unwrap().controller, P1);
    assert_eq!(
        s.player(P1).graveyard.len(),
        2,
        "the Bear and the other card"
    );
}

/// Answers a trigger's target decision, if one is asked.
fn targets_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// Surgical Suite: "When you unlock this door, return target creature card
/// with mana value 3 or less from your graveyard to the battlefield." Cast
/// as Surgical Suite, the door enters unlocked and its ability triggers
/// (rules 709.5d, 709.5h); a creature card with mana value 7 isn't a legal
/// target.
#[test]
fn surgical_suite_returns_a_small_creature_as_it_is_cast() {
    let s = Scenario::new()
        .hand(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .graveyard(P0, &[BEAR_CUB, SIEGE_WURM])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &SURGICAL_SUITE_HOSPITAL_ROOM,
        SplitHalf::Left,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    assert_eq!(s.object(room).unwrap().unlocked, vec![SplitHalf::Left]);
    assert_eq!(s.characteristics(room).unwrap().name, "Surgical Suite");
    let bear = s.player(P0).graveyard[0];
    let wurm = s.player(P0).graveyard[1];
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(wurm)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "Siege Wurm has mana value 7"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SIEGE_WURM).is_none());
}

/// Hospital Room: "Whenever you attack, put a +1/+1 counter on target
/// attacking creature." It works only while that door is unlocked (rule
/// 709.5): locked, nothing triggers; unlocked with the special action
/// (709.5e), the attack puts the counter.
#[test]
fn hospital_room_counts_only_once_unlocked() {
    let s = Scenario::new()
        .battlefield(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM, BEAR_CUB])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Left])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let to_attack = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    // Locked: no trigger.
    let locked = attack(&to_attack(&s), P0, &[bear], P1);
    assert!(locked.stack.is_empty());

    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let s = unlock_door(&s, P0, room, SplitHalf::Right);
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{3}}{{W}}");
    assert_eq!(
        s.characteristics(room).unwrap().name,
        "Surgical Suite // Hospital Room"
    );
    let s = attack(&to_attack(&s), P0, &[bear], P1);
    let s = resolve_top(&targets_if_asked(&s, vec![Target::Object(bear)]));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Ghostly Dancers: "When this creature enters, return an enchantment card
/// from your graveyard to your hand or unlock a locked door of a Room you
/// control." Choosing to unlock: the Room's only locked door unlocks,
/// which fully unlocks it and triggers the Dancers' eerie ability (rules
/// 709.5f, 709.5i): a 3/1 Spirit.
#[test]
fn ghostly_dancers_unlocks_a_door_and_eerie_makes_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[GHOSTLY_DANCERS])
        .battlefield(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Right])
        .mana(P0, ManaType::White, 5)
        .build();
    let room = s
        .find_on_battlefield(P0, &SURGICAL_SUITE_HOSPITAL_ROOM)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOSTLY_DANCERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Your choice of: 0 returns an enchantment card, 1 unlocks a door.
    let s = option(&s, P0, 1);
    assert_eq!(
        s.object(room).unwrap().unlocked,
        vec![SplitHalf::Left, SplitHalf::Right]
    );
    // Surgical Suite's unlock trigger has no legal target (an empty
    // graveyard); the eerie trigger makes the Spirit.
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    let spirits: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.characteristics(*id).unwrap().name == "Spirit Token")
        .collect();
    assert_eq!(spirits.len(), 1, "a Spirit token");
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(3), Some(1))
    );
}

/// Ghostly Dancers's eerie: an enchantment entering under your control
/// triggers it too (a Room cast as its half without an unlock trigger).
#[test]
fn ghostly_dancers_eerie_triggers_on_an_enchantment_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOSTLY_DANCERS])
        .hand(P0, &[SURGICAL_SUITE_HOSPITAL_ROOM])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast_room_half(
        &s,
        P0,
        &SURGICAL_SUITE_HOSPITAL_ROOM,
        SplitHalf::Right,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "eerie only");
    let s = resolve_top(&s);
    assert!(
        s.battlefield
            .iter()
            .any(|id| s.characteristics(*id).unwrap().name == "Spirit Token")
    );
}

/// The permanent with this oracle id on `player`'s battlefield.
fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on {player}'s battlefield"))
}

/// Cult Healer: "Eerie — Whenever an enchantment you control enters and
/// whenever you fully unlock a Room, this creature gains lifelink until end
/// of turn." An enchantment entering under your control triggers it; one
/// under the opponent's control doesn't.
#[test]
fn cult_healer_gains_lifelink_when_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[CULT_HEALER])
        .hand(P0, &[LEYLINE_OF_HOPE])
        .mana(P0, ManaType::White, 4)
        .build();
    let healer = on_bf(&s, P0, &CULT_HEALER);
    assert!(!s.has_keyword(healer, Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEYLINE_OF_HOPE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the eerie trigger");
    let s = resolve_top(&s);
    assert!(s.has_keyword(healer, Keyword::Lifelink));
}

/// Cult Healer's eerie also triggers when you fully unlock a Room (rule
/// 709.5i), and only for your own enchantments.
#[test]
fn cult_healer_gains_lifelink_when_you_fully_unlock_a_room() {
    let s = Scenario::new()
        .battlefield(P0, &[CULT_HEALER, SURGICAL_SUITE_HOSPITAL_ROOM])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Right])
        .mana(P0, ManaType::White, 2)
        .build();
    let healer = on_bf(&s, P0, &CULT_HEALER);
    let room = on_bf(&s, P0, &SURGICAL_SUITE_HOSPITAL_ROOM);
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert!(s.has_keyword(healer, Keyword::Lifelink));
}

/// An opponent's enchantment entering doesn't trigger Cult Healer.
#[test]
fn cult_healer_ignores_the_opponents_enchantments() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CULT_HEALER])
        .hand(P1, &[LEYLINE_OF_HOPE])
        .mana(P1, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LEYLINE_OF_HOPE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(!s.has_keyword(on_bf(&s, P0, &CULT_HEALER), Keyword::Lifelink));
}

/// Optimistic Scavenger: "Eerie — ... put a +1/+1 counter on target
/// creature."
#[test]
fn optimistic_scavenger_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[OPTIMISTIC_SCAVENGER, BEAR_CUB])
        .hand(P0, &[LEYLINE_OF_HOPE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEYLINE_OF_HOPE,
        vec![],
        Payment::from_pool(),
    ));
    let s = targets_if_asked(&s, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

/// Optimistic Scavenger's eerie triggers on a fully unlocked Room as well,
/// and the counter may go on an opponent's creature (any creature).
#[test]
fn optimistic_scavenger_triggers_on_a_fully_unlocked_room() {
    let s = Scenario::new()
        .battlefield(P0, &[OPTIMISTIC_SCAVENGER, SURGICAL_SUITE_HOSPITAL_ROOM])
        .battlefield(P1, &[BEAR_CUB])
        .unlocked(P0, &SURGICAL_SUITE_HOSPITAL_ROOM, &[SplitHalf::Right])
        .mana(P0, ManaType::White, 2)
        .build();
    let room = on_bf(&s, P0, &SURGICAL_SUITE_HOSPITAL_ROOM);
    let bear = on_bf(&s, P1, &BEAR_CUB);
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    let s = targets_if_asked(&s, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Emerge from the Cocoon: "Return target creature card from your
/// graveyard to the battlefield. You gain 3 life." A noncreature card isn't
/// a legal target.
#[test]
fn emerge_from_the_cocoon_returns_a_creature_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[EMERGE_FROM_THE_COCOON])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.player(P0).graveyard[0];
    let shock = s.player(P0).graveyard[1];
    assert!(
        try_cast(
            &s,
            P0,
            &EMERGE_FROM_THE_COCOON,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGE_FROM_THE_COCOON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 23);
}

/// Enduring Innocence: lifelink, and "Whenever one or more other creatures
/// you control with power 2 or less enter, draw a card. This ability
/// triggers only once each turn."
#[test]
fn enduring_innocence_draws_once_each_turn_for_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_INNOCENCE])
        .hand(P0, &[BEAR_CUB, BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    assert!(s.has_keyword(on_bf(&s, P0, &ENDURING_INNOCENCE), Keyword::Lifelink));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the draw trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "one card left in hand, one drawn"
    );
    // The second Bear Cub this turn doesn't trigger it again.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// A creature with power 3 entering doesn't trigger it.
#[test]
fn enduring_innocence_ignores_bigger_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_INNOCENCE])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// An opponent's small creature entering doesn't trigger it ("you
/// control").
#[test]
fn enduring_innocence_ignores_the_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ENDURING_INNOCENCE])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Enduring Innocence: "When Enduring Innocence dies, if it was a creature,
/// return it to the battlefield under its owner's control. It's an
/// enchantment." It comes back as a noncreature enchantment.
#[test]
fn enduring_innocence_returns_as_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_INNOCENCE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let innocence = on_bf(&s, P0, &ENDURING_INNOCENCE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(innocence)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    let back = on_bf(&s, P0, &ENDURING_INNOCENCE);
    let c = s.characteristics(back).unwrap();
    assert!(c.types.contains(&CardType::Enchantment));
    assert!(!c.types.contains(&CardType::Creature));
    assert_eq!(s.power(back), None);
}

/// Ethereal Armor: "Enchanted creature gets +1/+1 for each enchantment you
/// control and has first strike." The Aura itself counts, the opponent's
/// enchantments don't.
#[test]
fn ethereal_armor_counts_your_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LEYLINE_OF_HOPE])
        .battlefield(P1, &[LEYLINE_OF_HOPE])
        .hand(P0, &[ETHEREAL_ARMOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHEREAL_ARMOR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    // Two enchantments of yours: the Aura and Leyline of Hope.
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

/// Exorcise: "Exile target artifact, enchantment, or creature with power 4
/// or greater."
#[test]
fn exorcise_exiles_an_artifact_an_enchantment_or_a_big_creature() {
    for target in [SOL_RING, LEYLINE_OF_HOPE, CRAW_WURM] {
        let s = Scenario::new()
            .battlefield(P1, std::slice::from_ref(&target))
            .hand(P0, &[EXORCISE])
            .mana(P0, ManaType::White, 2)
            .build();
        let victim = on_bf(&s, P1, &target);
        let s = resolve_top(&cast(
            &s,
            P0,
            &EXORCISE,
            vec![Target::Object(victim)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &target).is_none());
        assert_eq!(s.exile.len(), 1);
    }
}

/// Exorcise can't target a creature with power 3 or a land.
#[test]
fn exorcise_refuses_small_creatures_and_lands() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[EXORCISE])
        .mana(P0, ManaType::White, 2)
        .build();
    for target in [HILL_GIANT, FOREST] {
        let id = on_bf(&s, P1, &target);
        assert!(
            try_cast(
                &s,
                P0,
                &EXORCISE,
                vec![Target::Object(id)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

/// `target` (a permanent of P0) is targeted by P1's Giant Growth: ward {2}
/// triggers, and P1 (who has no mana left) declines to pay. Returns the
/// state with the Giant Growth countered.
fn ward_two_declined(s: &GameState, target: ObjectId) -> GameState {
    let s = cast(
        s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(target)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    pay(&s, P1, None)
}

/// Fear of Immobility: "When this creature enters, tap up to one target
/// creature. If an opponent controls that creature, put a stun counter on
/// it." An opponent's creature is tapped and stunned.
#[test]
fn fear_of_immobility_taps_and_stuns_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[FEAR_OF_IMMOBILITY])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = on_bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_IMMOBILITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let o = s.object(bear).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 1);
}

/// Your own creature is tapped but not stunned.
#[test]
fn fear_of_immobility_taps_your_own_creature_without_a_stun_counter() {
    let s = Scenario::new()
        .hand(P0, &[FEAR_OF_IMMOBILITY])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_IMMOBILITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let o = s.object(bear).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 0);
}

/// "Up to one": with no target, nothing happens.
#[test]
fn fear_of_immobility_may_choose_no_target() {
    let s = Scenario::new()
        .hand(P0, &[FEAR_OF_IMMOBILITY])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = on_bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEAR_OF_IMMOBILITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![]);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert!(!s.object(bear).unwrap().tapped);
}

/// Fear of Surveillance: "Whenever this creature attacks, surveil 1."
#[test]
fn fear_of_surveillance_surveils_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FEAR_OF_SURVEILLANCE])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let fear = on_bf(&s, P0, &FEAR_OF_SURVEILLANCE);
    let s = attack(&s, P0, &[fear], P1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
    // Vigilance: it attacked without tapping.
    assert!(!s.object(fear).unwrap().tapped);
}

/// Friendly Ghost: "When this creature enters, target creature gets +2/+4
/// until end of turn."
#[test]
fn friendly_ghost_pumps_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FRIENDLY_GHOST])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = on_bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &FRIENDLY_GHOST, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(6)));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(6)));
}

/// Hardened Escort: "Whenever this creature attacks, another target
/// creature you control gets +1/+0 and gains indestructible until end of
/// turn." It can't target itself or an opponent's creature.
#[test]
fn hardened_escort_pumps_another_creature_you_control() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HARDENED_ESCORT, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let escort = on_bf(&s, P0, &HARDENED_ESCORT);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[escort], P1);
    for bad in [escort, giant] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(s.power(escort), Some(2));
}

/// Jump Scare: "Until end of turn, target creature gets +2/+2, gains
/// flying, and becomes a Horror enchantment creature in addition to its
/// other types."
#[test]
fn jump_scare_pumps_and_adds_types() {
    let s = Scenario::new()
        .hand(P0, &[JUMP_SCARE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &JUMP_SCARE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Flying));
    let c = s.characteristics(bear).unwrap();
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Horror") && c.has_subtype("Bear"));
    // It all ends with the turn.
    let s = advance_until(&s, |s| s.turn.number == 2);
    let c = s.characteristics(bear).unwrap();
    assert!(!c.types.contains(&CardType::Enchantment));
    assert_eq!(s.power(bear), Some(2));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// Leyline of Hope: "If you would gain life, you gain that much life plus
/// 1 instead." Yours only.
#[test]
fn leyline_of_hope_adds_one_to_your_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_HOPE])
        .hand(P0, &[EMERGE_FROM_THE_COCOON])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.player(P0).graveyard[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGE_FROM_THE_COCOON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24, "3 + 1");
}

#[test]
fn leyline_of_hope_does_not_change_the_opponents_life_gain() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LEYLINE_OF_HOPE])
        .hand(P1, &[EMERGE_FROM_THE_COCOON])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P1, ManaType::White, 5)
        .build();
    let bear = s.player(P1).graveyard[0];
    let s = resolve_top(&cast(
        &s,
        P1,
        &EMERGE_FROM_THE_COCOON,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 23);
}

/// Leyline of Hope: "As long as you have at least 7 life more than your
/// starting life total, creatures you control get +2/+2." At 27 life (7
/// more than 20) yes, at 26 no; the opponent's creatures never.
#[test]
fn leyline_of_hope_pumps_creatures_at_seven_life_above_starting() {
    let build = |life| {
        Scenario::new()
            .battlefield(P0, &[LEYLINE_OF_HOPE, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .life(P0, life)
            .build()
    };
    let s = build(27);
    assert_eq!(s.power(on_bf(&s, P0, &BEAR_CUB)), Some(4));
    assert_eq!(s.power(on_bf(&s, P1, &BEAR_CUB)), Some(2));
    let s = build(26);
    assert_eq!(s.power(on_bf(&s, P0, &BEAR_CUB)), Some(2));
}

/// Lionheart Glimmer: "Whenever you attack, creatures you control get
/// +1/+1 until end of turn."
#[test]
fn lionheart_glimmer_pumps_your_creatures_when_you_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LIONHEART_GLIMMER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let glimmer = on_bf(&s, P0, &LIONHEART_GLIMMER);
    let mine = on_bf(&s, P0, &BEAR_CUB);
    let theirs = on_bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[mine], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(glimmer), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

/// Lionheart Glimmer: "Ward {2}": an opponent's spell that targets it is
/// countered unless they pay.
#[test]
fn lionheart_glimmer_has_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LIONHEART_GLIMMER])
        .hand(P1, &[GIANT_GROWTH])
        .mana(P1, ManaType::Green, 1)
        .build();
    let glimmer = on_bf(&s, P0, &LIONHEART_GLIMMER);
    let s = ward_two_declined(&s, glimmer);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(glimmer), Some(2), "Giant Growth was countered");
}

/// Living Phone: "When this creature dies, look at the top five cards of
/// your library. You may reveal a creature card with power 2 or less from
/// among them and put it into your hand. Put the rest on the bottom of your
/// library in a random order."
#[test]
fn living_phone_finds_a_small_creature_among_the_top_five() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_PHONE])
        .hand(P0, &[SHOCK])
        .library(
            P0,
            &[HILL_GIANT, BEAR_CUB, FOREST, FOREST, FOREST, SWAMP, ISLAND],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let phone = on_bf(&s, P0, &LIVING_PHONE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(phone)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.pending.is_some());
    let giant = s.player(P0).library[0];
    let bear = s.player(P0).library[1];
    // Hill Giant has power 3: not a choice.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
    // The Hill Giant went to the bottom with the rest.
    assert!(s.player(P0).library[2..].contains(&giant));
}

/// Living Phone: the reveal is optional.
#[test]
fn living_phone_may_take_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_PHONE])
        .hand(P0, &[SHOCK])
        .library(P0, &[BEAR_CUB, FOREST, FOREST, FOREST, FOREST, SWAMP])
        .mana(P0, ManaType::Red, 1)
        .build();
    let phone = on_bf(&s, P0, &LIVING_PHONE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(phone)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Runs P0's turn to the first postcombat main phase (survival's second
/// main phase) and stops when its trigger is waiting for targets or on the
/// stack.
fn to_survival_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::PostcombatMain && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Orphans of the Wheat: "Whenever this creature attacks, tap any number of
/// untapped creatures you control. This creature gets +1/+1 until end of
/// turn for each creature tapped this way."
#[test]
fn orphans_of_the_wheat_taps_creatures_to_grow() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORPHANS_OF_THE_WHEAT, BEAR_CUB, BEAR_CUB])
        .build();
    let orphans = on_bf(&s, P0, &ORPHANS_OF_THE_WHEAT);
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = attack(&s, P0, &[orphans], P1);
    let s = resolve_top(&s);
    // Tap any number: the two Bears.
    let s = choose(&s, P0, bears.clone());
    assert!(bears.iter().all(|b| s.object(*b).unwrap().tapped));
    assert_eq!((s.power(orphans), s.toughness(orphans)), (Some(4), Some(3)));
}

/// Tapping none gives no bonus (any number includes zero).
#[test]
fn orphans_of_the_wheat_may_tap_none() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORPHANS_OF_THE_WHEAT, BEAR_CUB])
        .build();
    let orphans = on_bf(&s, P0, &ORPHANS_OF_THE_WHEAT);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[orphans], P1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!((s.power(orphans), s.toughness(orphans)), (Some(2), Some(1)));
}

/// Patched Plaything: "This creature enters with two -1/-1 counters on it
/// if you cast it from your hand." Cast from hand: a 2/1 double striker.
#[test]
fn patched_plaything_enters_with_counters_when_cast_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[PATCHED_PLAYTHING])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATCHED_PLAYTHING,
        vec![],
        Payment::from_pool(),
    ));
    let toy = on_bf(&s, P0, &PATCHED_PLAYTHING);
    assert_eq!(
        s.object(toy)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
    assert_eq!((s.power(toy), s.toughness(toy)), (Some(2), Some(1)));
    assert!(s.has_keyword(toy, Keyword::DoubleStrike));
}

/// Put onto the battlefield any other way, it's a 4/3.
#[test]
fn patched_plaything_has_no_counters_when_not_cast_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[EMERGE_FROM_THE_COCOON])
        .graveyard(P0, &[PATCHED_PLAYTHING])
        .mana(P0, ManaType::White, 5)
        .build();
    let toy = s.player(P0).graveyard[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGE_FROM_THE_COCOON,
        vec![Target::Object(toy)],
        Payment::from_pool(),
    ));
    let toy = on_bf(&s, P0, &PATCHED_PLAYTHING);
    assert_eq!((s.power(toy), s.toughness(toy)), (Some(4), Some(3)));
}

/// Possessed Goat: "{3}, Discard a card: Put three +1/+1 counters on this
/// creature and it becomes a black Demon in addition to its other colors
/// and types. Activate only once."
#[test]
fn possessed_goat_becomes_a_demon_once() {
    let s = Scenario::new()
        .battlefield(P0, &[POSSESSED_GOAT])
        .hand(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let goat = on_bf(&s, P0, &POSSESSED_GOAT);
    let i = ability_index(&s, goat, "Discard a card");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pay_with = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, goat, i, vec![], pay_with(forest)).unwrap());
    assert_eq!((s.power(goat), s.toughness(goat)), (Some(4), Some(4)));
    let c = s.characteristics(goat).unwrap();
    assert!(c.has_subtype("Demon") && c.has_subtype("Goat"));
    assert!(c.colors.contains(&Color::Black) && c.colors.contains(&Color::White));
    // Only once.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(activate(&s, P0, goat, i, vec![], pay_with(forest)).is_err());
}

/// Reluctant Role Model: "Survival — ... put a flying, lifelink, or +1/+1
/// counter on it." Each of the three choices.
#[test]
fn reluctant_role_model_puts_the_chosen_counter_on_itself() {
    for (choice, flying, lifelink, size) in [
        (0, true, false, 2),
        (1, false, true, 2),
        (2, false, false, 3),
    ] {
        let s = Scenario::new()
            .step(Step::EndOfCombat)
            .battlefield_tapped(P0, &[RELUCTANT_ROLE_MODEL])
            .build();
        let model = on_bf(&s, P0, &RELUCTANT_ROLE_MODEL);
        let s = to_survival_trigger(&s);
        let s = resolve_top(&s);
        let s = option(&s, P0, choice);
        assert_eq!(s.has_keyword(model, Keyword::Flying), flying);
        assert_eq!(s.has_keyword(model, Keyword::Lifelink), lifelink);
        assert_eq!(s.power(model), Some(size));
    }
}

/// Untapped, survival doesn't trigger.
#[test]
fn reluctant_role_model_needs_to_be_tapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[RELUCTANT_ROLE_MODEL])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
}

/// Reluctant Role Model: "Whenever this creature or another creature you
/// control dies, if it had counters on it, put those counters on up to one
/// target creature." Another creature of yours with a flying counter dies:
/// the Role Model gets the counter.
#[test]
fn reluctant_role_model_moves_the_counters_of_a_dying_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RELUCTANT_ROLE_MODEL, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::Named("flying".into()), 1)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let model = on_bf(&s, P0, &RELUCTANT_ROLE_MODEL);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.pending.is_some() || s.stack.is_empty());
    let s = choose_targets(&s, P0, vec![Target::Object(model)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(model, Keyword::Flying));
}

/// A creature that died without counters doesn't trigger it, nor does an
/// opponent's creature with counters.
#[test]
fn reluctant_role_model_ignores_creatures_without_counters_and_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[RELUCTANT_ROLE_MODEL, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::Named("flying".into()), 1)
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let theirs = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "no counters");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "not yours");
}

/// Savior of the Small: "Survival — ... return target creature card with
/// mana value 3 or less from your graveyard to your hand."
#[test]
fn savior_of_the_small_returns_a_cheap_creature_card() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[SAVIOR_OF_THE_SMALL])
        .graveyard(P0, &[BEAR_CUB, CRAW_WURM])
        .build();
    let bear = s.player(P0).graveyard[0];
    let wurm = s.player(P0).graveyard[1];
    let s = to_survival_trigger(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(wurm)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "Craw Wurm has mana value 6"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Untapped Savior of the Small doesn't trigger.
#[test]
fn savior_of_the_small_needs_to_be_tapped() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[SAVIOR_OF_THE_SMALL])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
}

/// Seized from Slumber: "This spell costs {3} less to cast if it targets a
/// tapped creature. Destroy target creature." With two mana it works on a
/// tapped creature only.
#[test]
fn seized_from_slumber_is_cheaper_against_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[SEIZED_FROM_SLUMBER])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[CRAW_WURM])
        .mana(P0, ManaType::White, 2)
        .build();
    let untapped = on_bf(&s, P1, &HILL_GIANT);
    let tapped = on_bf(&s, P1, &CRAW_WURM);
    assert!(
        try_cast(
            &s,
            P0,
            &SEIZED_FROM_SLUMBER,
            vec![Target::Object(untapped)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEIZED_FROM_SLUMBER,
        vec![Target::Object(tapped)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// At full price ({4}{W}) it destroys an untapped creature.
#[test]
fn seized_from_slumber_destroys_an_untapped_creature_at_full_price() {
    let s = Scenario::new()
        .hand(P0, &[SEIZED_FROM_SLUMBER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEIZED_FROM_SLUMBER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Shardmage's Rescue: "Flash. Enchant creature you control. As long as
/// this Aura entered this turn, enchanted creature has hexproof. Enchanted
/// creature gets +1/+1." The turn it enters, the opponent can't target the
/// creature; later it can.
#[test]
fn shardmages_rescue_gives_hexproof_only_the_turn_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SHARDMAGES_RESCUE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHARDMAGES_RESCUE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    let later = advance_until(&s, |s| s.turn.number == 2);
    assert!(!later.has_keyword(bear, Keyword::Hexproof));
    assert_eq!(later.power(bear), Some(3));
}

/// It enchants only a creature you control.
#[test]
fn shardmages_rescue_cannot_enchant_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHARDMAGES_RESCUE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = on_bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &SHARDMAGES_RESCUE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Sheltered by Ghosts: "When this Aura enters, exile target nonland
/// permanent an opponent controls until this Aura leaves the battlefield.
/// Enchanted creature gets +1/+0 and has lifelink and ward {2}."
#[test]
fn sheltered_by_ghosts_exiles_a_permanent_and_buffs_the_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[SHELTERED_BY_GHOSTS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let their_forest = on_bf(&s, P1, &FOREST);
    let my_forest = on_bf(&s, P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHELTERED_BY_GHOSTS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    // Lands and your own permanents aren't legal targets.
    for bad in [their_forest, my_forest, bear] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

/// The enchanted creature has ward {2}: an opponent's spell targeting it is
/// countered unless they pay.
#[test]
fn sheltered_by_ghosts_gives_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SHELTERED_BY_GHOSTS, P0, &BEAR_CUB)
        .hand(P1, &[GIANT_GROWTH])
        .mana(P1, ManaType::Green, 1)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = ward_two_declined(&s, bear);
    assert_eq!(s.power(bear), Some(3), "only the Aura's +1/+0");
}

/// When the Aura leaves the battlefield, the exiled permanent comes back.
#[test]
fn sheltered_by_ghosts_returns_the_permanent_when_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHELTERED_BY_GHOSTS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 3)
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHELTERED_BY_GHOSTS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // P1 gets priority and kills the Bear (3/2) with Shock, paying ward {2};
    // the Aura goes to the graveyard and Hill Giant returns.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Shepherding Spirits: "Plainscycling {2}" (and flying).
#[test]
fn shepherding_spirits_plainscycles() {
    let s = Scenario::new()
        .hand(P0, &[SHEPHERDING_SPIRITS])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SHEPHERDING_SPIRITS).unwrap();
    let index = s
        .abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let plains = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Plains");
    let s = match plains {
        Some(p) if s.pending.is_some() => choose(&s, P0, vec![p]),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &SHEPHERDING_SPIRITS).is_some());
}

#[test]
fn shepherding_spirits_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[SHEPHERDING_SPIRITS])
        .build();
    let spirits = on_bf(&s, P0, &SHEPHERDING_SPIRITS);
    assert!(s.has_keyword(spirits, Keyword::Flying));
    assert_eq!((s.power(spirits), s.toughness(spirits)), (Some(4), Some(5)));
}

/// Split Up, first mode: "Destroy all tapped creatures."
#[test]
fn split_up_destroys_all_tapped_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SPLIT_UP])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SPLIT_UP,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_some());
}

/// Split Up, second mode: "Destroy all untapped creatures."
#[test]
fn split_up_destroys_all_untapped_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SPLIT_UP])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SPLIT_UP,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_none());
}

/// Splitskin Doll: "When this creature enters, draw a card. Then discard a
/// card unless you control another creature with power 2 or less." Without
/// another small creature you discard.
#[test]
fn splitskin_doll_discards_without_another_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[SPLITSKIN_DOLL])
        .battlefield(P0, &[HILL_GIANT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPLITSKIN_DOLL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // The drawn card is the only card in hand: discarded at once.
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// With another creature with power 2 or less, the card is kept.
#[test]
fn splitskin_doll_keeps_the_card_with_another_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[SPLITSKIN_DOLL])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPLITSKIN_DOLL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 0);
}

/// "Unless you control another creature": an opponent's creature with power
/// 2 or less doesn't spare the discard.
#[test]
fn splitskin_doll_ignores_an_opponents_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[SPLITSKIN_DOLL])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPLITSKIN_DOLL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// The Doll itself (power 2) doesn't count as "another" creature.
#[test]
fn splitskin_doll_does_not_count_itself() {
    let s = Scenario::new()
        .hand(P0, &[SPLITSKIN_DOLL, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPLITSKIN_DOLL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // Two cards in hand: P0 chooses one to discard.
    assert!(s.pending.is_some());
}

/// The Glimmer tokens `player` controls.
fn glimmers(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Glimmer Token")
        .map(|o| o.id)
        .collect()
}

fn glimmer_def() -> CardDefinition {
    CardDefinition::creature_token("Glimmer", &[Color::White], &["Glimmer"], 1, 1)
}

/// Toby, Beastie Befriender: "When Toby enters, create a 4/4 white Beast
/// creature token with 'This token can't attack or block alone.'"
#[test]
fn toby_creates_a_beast() {
    let s = Scenario::new()
        .hand(P0, &[TOBY_BEASTIE_BEFRIENDER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOBY_BEASTIE_BEFRIENDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let beast = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.characteristics(*id).unwrap().name == "Beast Token")
        .expect("a Beast");
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(4), Some(4)));
    assert!(s.object(beast).unwrap().card.is_token);
    // One token only: no flying yet.
    assert!(!s.has_keyword(beast, Keyword::Flying));
}

/// "As long as you control four or more creature tokens, creature tokens
/// you control have flying." Three tokens: no; four: yes, for tokens only.
#[test]
fn toby_gives_tokens_flying_with_four_of_them() {
    let build = |tokens: usize| {
        let mut s = Scenario::new()
            .battlefield(P0, &[TOBY_BEASTIE_BEFRIENDER, BEAR_CUB])
            .permanent(P1, glimmer_def());
        for _ in 0..tokens {
            s = s.permanent(P0, glimmer_def());
        }
        s.build()
    };
    let s = build(3);
    for id in glimmers(&s, P0) {
        assert!(!s.has_keyword(id, Keyword::Flying));
    }
    let s = build(4);
    for id in glimmers(&s, P0) {
        assert!(s.has_keyword(id, Keyword::Flying));
    }
    assert!(!s.has_keyword(on_bf(&s, P0, &BEAR_CUB), Keyword::Flying));
    assert!(!s.has_keyword(on_bf(&s, P0, &TOBY_BEASTIE_BEFRIENDER), Keyword::Flying));
    let theirs = glimmers(&s, P1);
    assert!(!s.has_keyword(theirs[0], Keyword::Flying));
}

/// Trapped in the Screen: "When this enchantment enters, exile target
/// artifact, creature, or enchantment an opponent controls until this
/// enchantment leaves the battlefield." Lands and your own permanents are
/// refused.
#[test]
fn trapped_in_the_screen_exiles_an_opponents_permanent_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TRAPPED_IN_THE_SCREEN])
        .mana(P0, ManaType::White, 3)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let forest = on_bf(&s, P1, &FOREST);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAPPED_IN_THE_SCREEN,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [forest, bear] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Ward {2}: the opponent's Disenchant is countered unless they pay; when
/// they pay it destroys the enchantment and the exiled creature returns.
#[test]
fn trapped_in_the_screen_has_ward_and_returns_the_card() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TRAPPED_IN_THE_SCREEN])
        .hand(P1, &[DISENCHANT])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::White, 4)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAPPED_IN_THE_SCREEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let screen = on_bf(&s, P0, &TRAPPED_IN_THE_SCREEN);
    let s = act(&s, GameAction::pass(P0));
    // Declined ward: the Disenchant is countered, the enchantment stays.
    let declined = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(screen)],
        Payment::from_pool(),
    );
    assert_eq!(declined.stack.len(), 2, "ward triggers");
    let declined = resolve_top(&declined);
    let declined = pay(&declined, P1, None);
    assert!(
        declined
            .find_on_battlefield(P0, &TRAPPED_IN_THE_SCREEN)
            .is_some()
    );
    assert!(declined.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // Paid: the Disenchant resolves and the Giant returns.
    let paid = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(screen)],
        Payment::from_pool(),
    );
    let paid = resolve_top(&paid);
    let paid = pay(&paid, P1, Some(Payment::from_pool()));
    let paid = resolve_top(&paid);
    assert!(
        paid.find_on_battlefield(P0, &TRAPPED_IN_THE_SCREEN)
            .is_none()
    );
    assert!(paid.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Unsettling Twins: "When this creature enters, manifest dread."
#[test]
fn unsettling_twins_manifests_dread() {
    let s = Scenario::new()
        .hand(P0, &[UNSETTLING_TWINS])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSETTLING_TWINS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bolt = s.player(P0).library[0];
    let s = choose(&s, P0, vec![bolt]);
    let id = *s.battlefield.last().unwrap();
    let o = s.object(id).unwrap();
    assert!(o.face_down && o.card.oracle_id == Some(LIGHTNING_BOLT));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Veteran Survivor: "Survival — ... exile up to one target card from a
/// graveyard." Exiled cards are linked; at three of them (one per survival
/// trigger, over three of its controller's turns) it gets +3/+3 and
/// hexproof.
#[test]
fn veteran_survivor_exiles_cards_and_grows_at_three() {
    let mut s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[VETERAN_SURVIVOR])
        .graveyard(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let survivor = on_bf(&s, P0, &VETERAN_SURVIVOR);
    for exiled in 1..=3 {
        if exiled > 1 {
            // Next turn of P0: attack with the Survivor (it taps), then to
            // the second main phase.
            s = advance_until(&s, |s| {
                s.turn.active_player == P0
                    && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
            });
            s = attack(&s, P0, &[survivor], P1);
        }
        s = to_survival_trigger(&s);
        let card = s.player(P1).graveyard[0];
        s = choose_targets(&s, P0, vec![Target::Object(card)]);
        s = resolve_top(&s);
        assert_eq!(s.exile.len(), exiled);
        if exiled < 3 {
            assert_eq!(
                (s.power(survivor), s.toughness(survivor)),
                (Some(2), Some(1))
            );
            assert!(!s.has_keyword(survivor, Keyword::Hexproof));
        }
    }
    assert_eq!(
        (s.power(survivor), s.toughness(survivor)),
        (Some(5), Some(4))
    );
    assert!(s.has_keyword(survivor, Keyword::Hexproof));
}

/// "Up to one": choosing no target exiles nothing.
#[test]
fn veteran_survivor_may_exile_nothing() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[VETERAN_SURVIVOR])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let s = to_survival_trigger(&s);
    let s = choose_targets(&s, P0, vec![]);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.exile.len(), 0);
}

/// The Wandering Rescuer: "Flash. Convoke. Double strike. Other tapped
/// creatures you control have hexproof."
#[test]
fn the_wandering_rescuer_gives_tapped_creatures_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WANDERING_RESCUER, BEAR_CUB])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .build();
    let rescuer = on_bf(&s, P0, &THE_WANDERING_RESCUER);
    assert!(s.has_keyword(rescuer, Keyword::DoubleStrike));
    assert!(s.has_keyword(rescuer, Keyword::Flash));
    assert!(s.has_keyword(on_bf(&s, P0, &GRIZZLY_BEARS), Keyword::Hexproof));
    assert!(!s.has_keyword(on_bf(&s, P0, &BEAR_CUB), Keyword::Hexproof));
    assert!(!s.has_keyword(on_bf(&s, P1, &HILL_GIANT), Keyword::Hexproof));
}

/// "Other": a tapped Rescuer doesn't give itself hexproof.
#[test]
fn the_wandering_rescuer_does_not_protect_itself() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[THE_WANDERING_RESCUER])
        .build();
    assert!(!s.has_keyword(on_bf(&s, P0, &THE_WANDERING_RESCUER), Keyword::Hexproof));
}

/// Convoke: tapping creatures pays for the Rescuer; it can be cast at
/// instant speed.
#[test]
fn the_wandering_rescuer_can_be_convoked_with_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[THE_WANDERING_RESCUER])
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let grizzly = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_WANDERING_RESCUER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears[0], bears[1], grizzly])],
            ..Payment::default()
        },
    ));
    assert!(s.find_on_battlefield(P0, &THE_WANDERING_RESCUER).is_some());
}

/// Casts `half` of the Room `card` from P0's hand with `mana` white mana in
/// the pool and resolves it, returning the state and the Room's id.
fn cast_and_resolve_room(
    card: &OracleId,
    half: SplitHalf,
    mana: u32,
    others: &[OracleId],
) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P0, others)
        .mana(P0, ManaType::White, mana)
        .build();
    let s = cast_room_half(&s, P0, card, half, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let room = s.find_on_battlefield(P0, card).unwrap();
    (s, room)
}

/// Dazzling Theater: "Creature spells you cast have convoke." Cast as the
/// Theater, the Room enters with only that door unlocked (rule 709.5d).
#[test]
fn dazzling_theater_gives_creature_spells_convoke() {
    let (s, room) = cast_and_resolve_room(
        &DAZZLING_THEATER_PROP_ROOM,
        SplitHalf::Left,
        4,
        &[BEAR_CUB, BEAR_CUB, BEAR_CUB],
    );
    assert_eq!(s.object(room).unwrap().unlocked, vec![SplitHalf::Left]);
    assert_eq!(s.characteristics(room).unwrap().name, "Dazzling Theater");
}

fn convoke_hill_giant(room_doors: &[SplitHalf]) -> Result<GameState, InvalidAction> {
    let mut s = Scenario::new()
        .battlefield(
            P0,
            &[DAZZLING_THEATER_PROP_ROOM, BEAR_CUB, BEAR_CUB, BEAR_CUB],
        )
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1);
    if !room_doors.is_empty() {
        s = s.unlocked(P0, &DAZZLING_THEATER_PROP_ROOM, room_doors);
    }
    let s = s.build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    try_cast(
        &s,
        P0,
        &HILL_GIANT,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(bears)],
            ..Payment::default()
        },
    )
}

#[test]
fn dazzling_theater_convoke_works_for_creature_spells_only_while_unlocked() {
    let s = convoke_hill_giant(&[SplitHalf::Left]).unwrap();
    assert_eq!(s.stack.len(), 1);
    for bear in s.find_all_on_battlefield(P0, &BEAR_CUB) {
        assert!(s.object(bear).unwrap().tapped);
    }
    // Locked (or only the other door unlocked): no convoke.
    assert!(convoke_hill_giant(&[]).is_err());
    assert!(convoke_hill_giant(&[SplitHalf::Right]).is_err());
}

/// Convoke is for creature spells: a noncreature spell can't use it.
#[test]
fn dazzling_theater_gives_no_convoke_to_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[DAZZLING_THEATER_PROP_ROOM, BEAR_CUB])
        .unlocked(P0, &DAZZLING_THEATER_PROP_ROOM, &[SplitHalf::Left])
        .hand(P0, &[SHOCK])
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let r = try_cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bear])],
            ..Payment::default()
        },
    );
    assert!(r.is_err());
}

/// Prop Room: "Untap each creature you control during each other player's
/// untap step." Cast as Prop Room; your tapped creature untaps in the
/// opponent's untap step, your noncreature permanents don't.
#[test]
fn prop_room_untaps_your_creatures_in_the_opponents_untap_step() {
    let (s, room) = cast_and_resolve_room(&DAZZLING_THEATER_PROP_ROOM, SplitHalf::Right, 3, &[]);
    assert_eq!(s.object(room).unwrap().unlocked, vec![SplitHalf::Right]);
    assert_eq!(s.characteristics(room).unwrap().name, "Prop Room");
    let build = |doors: &[SplitHalf]| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[DAZZLING_THEATER_PROP_ROOM])
            .battlefield_tapped(P0, &[BEAR_CUB, SOL_RING])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if !doors.is_empty() {
            sc = sc.unlocked(P0, &DAZZLING_THEATER_PROP_ROOM, doors);
        }
        sc.build()
    };
    let to_opponents_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority.is_some()
        })
    };
    let s = build(&[SplitHalf::Right]);
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let ring = on_bf(&s, P0, &SOL_RING);
    let s = to_opponents_upkeep(&s);
    assert!(!s.object(bear).unwrap().tapped, "creature untapped");
    assert!(s.object(ring).unwrap().tapped, "only creatures");
    // The Theater door alone (or a locked Room) does nothing.
    for doors in [&[SplitHalf::Left][..], &[][..]] {
        let s = build(doors);
        let bear = on_bf(&s, P0, &BEAR_CUB);
        let s = to_opponents_upkeep(&s);
        assert!(s.object(bear).unwrap().tapped);
    }
}

/// Dollmaker's Shop: "Whenever one or more non-Toy creatures you control
/// attack a player, create a 1/1 white Toy artifact creature token." Cast
/// as the Shop; two attackers make one Toy.
#[test]
fn dollmakers_shop_makes_one_toy_when_non_toys_attack() {
    let (s, room) = cast_and_resolve_room(
        &DOLLMAKERS_SHOP_PORCELAIN_GALLERY,
        SplitHalf::Left,
        2,
        &[BEAR_CUB, BEAR_CUB],
    );
    assert_eq!(s.object(room).unwrap().unlocked, vec![SplitHalf::Left]);
    assert_eq!(s.characteristics(room).unwrap().name, "Dollmaker's Shop");
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &bears, P1);
    assert_eq!(s.stack.len(), 1, "one trigger for both attackers");
    let s = resolve_top(&s);
    let toys: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Toy Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(toys.len(), 1);
    let c = s.characteristics(toys[0]).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert_eq!((s.power(toys[0]), s.toughness(toys[0])), (Some(1), Some(1)));
}

/// Toy creatures attacking alone don't trigger it (non-Toy), and a locked
/// Shop (only the Gallery unlocked) doesn't either.
#[test]
fn dollmakers_shop_ignores_toys_and_needs_its_door_unlocked() {
    let toy = CardDefinition::creature_token("Toy", &[Color::White], &["Toy"], 1, 1)
        .also_type(CardType::Artifact);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOLLMAKERS_SHOP_PORCELAIN_GALLERY])
        .unlocked(P0, &DOLLMAKERS_SHOP_PORCELAIN_GALLERY, &[SplitHalf::Left])
        .permanent(P0, toy)
        .build();
    let toy = s.find_on_battlefield_named(P0, "Toy Token").unwrap();
    let s = attack(&s, P0, &[toy], P1);
    assert!(s.stack.is_empty(), "a Toy attacking");
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOLLMAKERS_SHOP_PORCELAIN_GALLERY, BEAR_CUB])
        .unlocked(P0, &DOLLMAKERS_SHOP_PORCELAIN_GALLERY, &[SplitHalf::Right])
        .build();
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.stack.is_empty(), "the Shop door is locked");
}

/// Porcelain Gallery: "Creatures you control have base power and toughness
/// each equal to the number of creatures you control." Cast as the Gallery;
/// counters still apply on top, the opponent's creatures are unchanged.
#[test]
fn porcelain_gallery_sets_base_power_and_toughness_to_the_creature_count() {
    let (s, room) = cast_and_resolve_room(
        &DOLLMAKERS_SHOP_PORCELAIN_GALLERY,
        SplitHalf::Right,
        6,
        &[BEAR_CUB, BEAR_CUB, HILL_GIANT],
    );
    assert_eq!(s.object(room).unwrap().unlocked, vec![SplitHalf::Right]);
    for id in s.find_all_on_battlefield(P0, &BEAR_CUB) {
        assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    }
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DOLLMAKERS_SHOP_PORCELAIN_GALLERY,
                BEAR_CUB,
                BEAR_CUB,
                HILL_GIANT,
            ],
        )
        .battlefield(P1, &[CRAW_WURM])
        .unlocked(P0, &DOLLMAKERS_SHOP_PORCELAIN_GALLERY, &[SplitHalf::Right])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let with_counter = s.find_all_on_battlefield(P0, &BEAR_CUB)[0];
    let giant = on_bf(&s, P0, &HILL_GIANT);
    assert_eq!(
        (s.power(with_counter), s.toughness(with_counter)),
        (Some(4), Some(4))
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
    let wurm = on_bf(&s, P1, &CRAW_WURM);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(6), Some(4)));
    // The Shop door unlocked alone doesn't do it.
    let s = Scenario::new()
        .battlefield(P0, &[DOLLMAKERS_SHOP_PORCELAIN_GALLERY, HILL_GIANT])
        .unlocked(P0, &DOLLMAKERS_SHOP_PORCELAIN_GALLERY, &[SplitHalf::Left])
        .build();
    assert_eq!(s.power(on_bf(&s, P0, &HILL_GIANT)), Some(3));
    let s = Scenario::new()
        .battlefield(P0, &[DOLLMAKERS_SHOP_PORCELAIN_GALLERY, CRAW_WURM])
        .unlocked(P0, &DOLLMAKERS_SHOP_PORCELAIN_GALLERY, &[SplitHalf::Left])
        .build();
    assert_eq!(s.power(on_bf(&s, P0, &CRAW_WURM)), Some(6));
}

/// Grand Entryway: "When you unlock this door, create a 1/1 white Glimmer
/// enchantment creature token." Cast as the Entryway.
#[test]
fn grand_entryway_creates_a_glimmer_when_unlocked() {
    let (s, room) = cast_and_resolve_room(&GRAND_ENTRYWAY_ELEGANT_ROTUNDA, SplitHalf::Left, 2, &[]);
    assert_eq!(s.object(room).unwrap().unlocked, vec![SplitHalf::Left]);
    assert_eq!(s.characteristics(room).unwrap().name, "Grand Entryway");
    let s = resolve_top(&s);
    let tokens = glimmers(&s, P0);
    assert_eq!(tokens.len(), 1);
    let c = s.characteristics(tokens[0]).unwrap();
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Creature));
    assert_eq!(
        (s.power(tokens[0]), s.toughness(tokens[0])),
        (Some(1), Some(1))
    );
}

/// Unlocking Grand Entryway later (as a special action) makes the Glimmer
/// then; the other door, Elegant Rotunda, doesn't trigger.
#[test]
fn grand_entryway_triggers_when_unlocked_later() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_ENTRYWAY_ELEGANT_ROTUNDA])
        .unlocked(P0, &GRAND_ENTRYWAY_ELEGANT_ROTUNDA, &[SplitHalf::Right])
        .mana(P0, ManaType::White, 2)
        .build();
    let room = on_bf(&s, P0, &GRAND_ENTRYWAY_ELEGANT_ROTUNDA);
    let s = unlock_door(&s, P0, room, SplitHalf::Left);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(glimmers(&s, P0).len(), 1);
}

/// Elegant Rotunda: "When you unlock this door, put a +1/+1 counter on each
/// of up to two target creatures." Cast as the Rotunda: two targets get one
/// counter each, a third isn't allowed.
#[test]
fn elegant_rotunda_puts_counters_on_up_to_two_creatures() {
    let (s, room) = cast_and_resolve_room(
        &GRAND_ENTRYWAY_ELEGANT_ROTUNDA,
        SplitHalf::Right,
        3,
        &[BEAR_CUB, BEAR_CUB, HILL_GIANT],
    );
    assert_eq!(s.object(room).unwrap().unlocked, vec![SplitHalf::Right]);
    assert_eq!(s.characteristics(room).unwrap().name, "Elegant Rotunda");
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let giant = on_bf(&s, P0, &HILL_GIANT);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![
                    Target::Object(bears[0]),
                    Target::Object(bears[1]),
                    Target::Object(giant)
                ]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "up to two"
    );
    let s = choose_targets(
        &s,
        P0,
        vec![Target::Object(bears[0]), Target::Object(bears[1])],
    );
    let s = resolve_top(&s);
    for bear in &bears {
        assert_eq!(s.power(*bear), Some(3));
    }
    assert_eq!(s.power(giant), Some(3));
    // The Entryway door is locked: no Glimmer.
    assert!(glimmers(&s, P0).is_empty());
}

/// One target (or none) is fine too ("up to two").
#[test]
fn elegant_rotunda_may_have_fewer_targets() {
    let (s, _) = cast_and_resolve_room(
        &GRAND_ENTRYWAY_ELEGANT_ROTUNDA,
        SplitHalf::Right,
        3,
        &[BEAR_CUB, HILL_GIANT],
    );
    let bear = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(3));
    let (s, _) = cast_and_resolve_room(
        &GRAND_ENTRYWAY_ELEGANT_ROTUNDA,
        SplitHalf::Right,
        3,
        &[BEAR_CUB],
    );
    let s = choose_targets(&s, P0, vec![]);
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.power(on_bf(&s, P0, &BEAR_CUB)), Some(2));
}

/// Taps `land`'s mana ability and returns what the pool holds.
fn pool_after_tapping(s: &GameState, land: ObjectId) -> Vec<ManaType> {
    let i = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(s, P0, land, i, vec![], Payment::default()).unwrap();
    ManaType::ALL
        .into_iter()
        .filter(|m| s.player(P0).mana_pool.get(*m) > 0)
        .collect()
}

/// The ten-life-style lands: "This land enters tapped unless a player has
/// 13 or less life. {T}: Add {A} or {B}." Everyone above 13: tapped; you or
/// the opponent at 13 or less: untapped. It taps for either color.
#[test]
fn thirteen_life_lands_enter_tapped_unless_a_player_has_13_or_less() {
    let lands = [
        (BLEEDING_WOODS, [ManaType::Red, ManaType::Green]),
        (ETCHED_CORNFIELD, [ManaType::White, ManaType::Green]),
        (LAKESIDE_SHACK, [ManaType::Blue, ManaType::Green]),
        (MURKY_SEWER, [ManaType::Blue, ManaType::Black]),
        (NEGLECTED_MANOR, [ManaType::White, ManaType::Black]),
        (PECULIAR_LIGHTHOUSE, [ManaType::Blue, ManaType::Red]),
        (RAUCOUS_CARNIVAL, [ManaType::White, ManaType::Red]),
        (RAZORTRAP_GORGE, [ManaType::Black, ManaType::Red]),
        (STRANGLED_CEMETERY, [ManaType::Black, ManaType::Green]),
    ];
    for (land, _) in &lands {
        for (mine, theirs, tapped) in [(14, 20, true), (13, 20, false), (20, 13, false)] {
            let s = Scenario::new()
                .hand(P0, std::slice::from_ref(land))
                .life(P0, mine)
                .life(P1, theirs)
                .build();
            let s = play_land(&s, P0, land);
            let id = on_bf(&s, P0, land);
            assert_eq!(
                s.object(id).unwrap().tapped,
                tapped,
                "{land} {mine} {theirs}"
            );
        }
    }
    for (land, colors) in &lands {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(land))
            .build();
        let id = on_bf(&s, P0, land);
        let choices = (0..4)
            .map(|i| s.mana_choices(id, i))
            .find(|c| !c.is_empty())
            .expect("a mana ability");
        assert_eq!(choices.len(), 2, "{land}");
        assert!(colors.iter().all(|c| choices.contains(c)), "{land}");
    }
}

fn mana_abilities(s: &GameState, source: ObjectId) -> Vec<usize> {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// Taps `verge`'s `n`th mana ability (0 or 1) and returns the pool total of
/// `color`, or `None` if it can't be activated.
fn verge_mana(s: &GameState, verge: ObjectId, n: usize, color: ManaType) -> Option<u32> {
    let i = mana_abilities(s, verge)[n];
    activate(s, P0, verge, i, vec![], Payment::default())
        .ok()
        .map(|s| s.player(P0).mana_pool.get(color))
}

/// A Verge: "{T}: Add {A}. {T}: Add {B}. Activate only if you control a [X]
/// or a [Y]."
fn check_verge(
    verge: OracleId,
    always: ManaType,
    conditional: ManaType,
    enablers: [OracleId; 2],
    other: OracleId,
) {
    let build = |extra: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(&verge))
            .battlefield(P0, extra)
            .build()
    };
    let s = build(&[]);
    let land = on_bf(&s, P0, &verge);
    assert_eq!(verge_mana(&s, land, 0, always), Some(1));
    assert_eq!(verge_mana(&s, land, 1, conditional), None, "no enabler");
    for enabler in enablers.iter().cloned() {
        let s = build(&[enabler]);
        let land = on_bf(&s, P0, &verge);
        assert_eq!(verge_mana(&s, land, 1, conditional), Some(1));
        assert_eq!(verge_mana(&s, land, 0, always), Some(1));
    }
    let s = build(&[other]);
    let land = on_bf(&s, P0, &verge);
    assert_eq!(verge_mana(&s, land, 1, conditional), None, "wrong land");
    // An opponent's land doesn't count.
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&verge))
        .battlefield(P1, &enablers)
        .build();
    let land = on_bf(&s, P0, &verge);
    assert_eq!(verge_mana(&s, land, 1, conditional), None, "you control");
}

#[test]
fn blazemire_verge_needs_a_swamp_or_mountain_for_red() {
    check_verge(
        BLAZEMIRE_VERGE,
        ManaType::Black,
        ManaType::Red,
        [SWAMP, MOUNTAIN],
        FOREST,
    );
}

#[test]
fn floodfarm_verge_needs_a_plains_or_island_for_blue() {
    check_verge(
        FLOODFARM_VERGE,
        ManaType::White,
        ManaType::Blue,
        [PLAINS, ISLAND],
        FOREST,
    );
}

#[test]
fn gloomlake_verge_needs_an_island_or_swamp_for_black() {
    check_verge(
        GLOOMLAKE_VERGE,
        ManaType::Blue,
        ManaType::Black,
        [ISLAND, SWAMP],
        FOREST,
    );
}

#[test]
fn hushwood_verge_needs_a_forest_or_plains_for_white() {
    check_verge(
        HUSHWOOD_VERGE,
        ManaType::Green,
        ManaType::White,
        [FOREST, PLAINS],
        MOUNTAIN,
    );
}

#[test]
fn thornspire_verge_needs_a_mountain_or_forest_for_green() {
    check_verge(
        THORNSPIRE_VERGE,
        ManaType::Red,
        ManaType::Green,
        [MOUNTAIN, FOREST],
        ISLAND,
    );
}

/// Valgavoth's Lair: "Hexproof. This land enters tapped. As it enters,
/// choose a color. {T}: Add one mana of the chosen color." It's an
/// enchantment land.
#[test]
fn valgavoths_lair_taps_for_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[VALGAVOTHS_LAIR])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = play_land(&s, P0, &VALGAVOTHS_LAIR);
    let lair = enter_choice_for(&s, &VALGAVOTHS_LAIR);
    let black = Color::ALL.iter().position(|c| *c == Color::Black).unwrap();
    let s = option(&s, P0, black);
    assert!(s.object(lair).unwrap().tapped);
    assert!(s.has_keyword(lair, Keyword::Hexproof));
    let c = s.characteristics(lair).unwrap();
    assert!(c.types.contains(&CardType::Enchantment) && c.types.contains(&CardType::Land));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(pool_after_tapping(&s, lair), vec![ManaType::Black]);
}

/// Acrobatic Cheerleader: "Survival — At the beginning of your second main
/// phase, if this creature is tapped, put a flying counter on it. This
/// ability triggers only once." Untapped, it doesn't trigger (and isn't
/// used up); tapped, it gets the counter; tapped again on a later turn, it
/// doesn't trigger again.
#[test]
fn acrobatic_cheerleader_triggers_only_once() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[ACROBATIC_CHEERLEADER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty(), "untapped: no trigger");
    let flying = CounterKind::Named("flying".into());

    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield_tapped(P0, &[ACROBATIC_CHEERLEADER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let cheerleader = s.find_on_battlefield(P0, &ACROBATIC_CHEERLEADER).unwrap();
    assert_eq!(s.object(cheerleader).unwrap().counter(&flying), 1);
    assert!(s.has_keyword(cheerleader, Keyword::Flying));
    // Its next turn: it attacks (and taps), but the ability triggered already.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.active_player == P0 && s.pending.is_some()
    });
    let s = attack(&s, P0, &[cheerleader], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty(), "it triggers only once");
    assert_eq!(s.object(cheerleader).unwrap().counter(&flying), 1);
}

fn insect_tokens(s: &GameState) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            let o = s.object(**id).unwrap();
            o.card.is_token && o.card.name == "Insect Token"
        })
        .count()
}

/// Overlord of the Mistmoors: "Impending 4—{2}{W}{W}. Whenever this
/// permanent enters or attacks, create two 2/1 white Insect creature tokens
/// with flying." Cast for its impending cost: four time counters, not a
/// creature, and its enters ability still makes two Insects.
#[test]
fn overlord_of_the_mistmoors_impending() {
    let s = Scenario::new()
        .hand(P0, &[OVERLORD_OF_THE_MISTMOORS])
        .mana(P0, ManaType::White, 4)
        .build();
    let paid = Payment {
        alternative: Some(AlternativeCost::Impending),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &OVERLORD_OF_THE_MISTMOORS, vec![], paid));
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_MISTMOORS)
        .unwrap();
    assert_eq!(
        s.object(overlord)
            .unwrap()
            .counter(&CounterKind::Named("time".into())),
        4
    );
    let c = s.characteristics(overlord).unwrap();
    assert!(!c.is_creature());
    assert!(c.types.contains(&CardType::Enchantment));
    let s = resolve_top(&s);
    assert_eq!(insect_tokens(&s), 2);
}

/// Overlord of the Mistmoors cast for its mana cost is a 6/6 creature; when
/// it attacks, two more Insects.
#[test]
fn overlord_of_the_mistmoors_attacks_for_more_insects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OVERLORD_OF_THE_MISTMOORS])
        .build();
    let overlord = s
        .find_on_battlefield(P0, &OVERLORD_OF_THE_MISTMOORS)
        .unwrap();
    assert_eq!(s.power(overlord), Some(6));
    let s = attack(&s, P0, &[overlord], P1);
    let s = resolve_top(&s);
    assert_eq!(insect_tokens(&s), 2);
}

/// Casts Unidentified Hovership for P0 (three white mana plus two for a
/// follow-up) with P1's creatures on the battlefield and a library to
/// manifest from, resolving it; its enters trigger waits for targets.
fn hovership_cast() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[UNIDENTIFIED_HOVERSHIP, DISENCHANT])
        .battlefield(P1, &[BEAR_CUB, COLOSSAL_DREADMAW])
        .library(P1, &[LIGHTNING_BOLT, ISLAND, FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &UNIDENTIFIED_HOVERSHIP,
        vec![],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

/// Unidentified Hovership: "When this Vehicle enters, exile up to one
/// target creature with toughness 5 or less. When this Vehicle leaves the
/// battlefield, the exiled card's owner manifests dread." The exiled
/// creature's owner manifests dread when the Vehicle leaves.
#[test]
fn unidentified_hovership_exiles_and_its_owner_manifests_dread_on_leaving() {
    let s = hovership_cast();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = targets_if_asked(&s, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.battlefield
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref()
                == Some(&UNIDENTIFIED_HOVERSHIP))
    );
    let ship = s.find_on_battlefield(P0, &UNIDENTIFIED_HOVERSHIP).unwrap();
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(ship)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &UNIDENTIFIED_HOVERSHIP).is_none());
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P1, "the exiled card's owner");
    let s = choose(&s, P1, vec![looked[0]]);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(s.object(id).unwrap().controller, P1);
}

/// With no creature exiled (up to one, none chosen), nobody manifests dread
/// when the Vehicle leaves.
#[test]
fn unidentified_hovership_without_an_exiled_card_manifests_nothing() {
    let s = hovership_cast();
    let s = targets_if_asked(&s, vec![Target::Unchosen]);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    let ship = s.find_on_battlefield(P0, &UNIDENTIFIED_HOVERSHIP).unwrap();
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(ship)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P0, &UNIDENTIFIED_HOVERSHIP).is_none());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 3);
}

/// A creature with toughness 6 isn't a legal target.
#[test]
fn unidentified_hovership_cant_exile_toughness_six() {
    let s = hovership_cast();
    let dreadmaw = s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).unwrap();
    assert!(matches!(&s.pending, Some(Decision::TriggerTargets { .. })));
    let r = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(dreadmaw)],
        },
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}
