//! Rules of triggered abilities (603) not covered elsewhere: reflexive
//! triggers (603.12), "becomes" triggers (603.2e), prevented events
//! (603.2g), continuous effects on a newcomer (603.6b) and an Aura's
//! leaves-the-battlefield trigger finding the Aura card (603.6e).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn reflexive_trigger_chooses_its_target_after_the_spell_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FAEBLOOM_TRICK])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // No target is chosen as the spell is cast (rule 603.12).
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAEBLOOM_TRICK,
        vec![],
        Payment::tap(&islands),
    ));
    assert_eq!(faeries(&s), 2);
    assert!(
        matches!(&s.pending, Some(Decision::TriggerTargets { player, .. }) if *player == P0),
        "the reflexive trigger goes on the stack and chooses its target now: {:?}",
        s.pending
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn reflexive_trigger_without_a_legal_target_is_removed() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[FAEBLOOM_TRICK])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    // Castable with no creature to tap: the tokens are still created.
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAEBLOOM_TRICK,
        vec![],
        Payment::tap(&islands),
    ));
    assert_eq!(faeries(&s), 2);
    assert_eq!(s.pending, None);
    assert!(s.stack.is_empty());
}

#[test]
fn reflexive_trigger_after_paying_x_uses_that_x() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[WILDBORN_PRESERVER])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let preserver = s.find_on_battlefield(P0, &WILDBORN_PRESERVER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    let s = resolve_top(&s); // Wildborn Preserver's trigger: pay {X}?
    let s = pay(&s, P0, Some(Payment::tap(&forests[2..])));
    assert_eq!(
        s.object(preserver)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0,
        "the counters come from a separate ability on the stack"
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(preserver)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

#[test]
fn declining_the_payment_triggers_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .battlefield(P0, &[WILDBORN_PRESERVER])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests)));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.stack.is_empty());
}

#[test]
fn entering_tapped_is_not_becoming_tapped() {
    let s = Scenario::new()
        .battlefield(P1, &[AUTHORITY_OF_THE_CONSULS])
        .hand(P0, &[IMMERSTURM_PREDATOR])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMMERSTURM_PREDATOR,
        vec![],
        Payment::from_pool(),
    ));
    let predator = s.find_on_battlefield(P0, &IMMERSTURM_PREDATOR).unwrap();
    assert!(s.object(predator).unwrap().tapped);
    // Only Authority of the Consuls' life-gain trigger (rule 603.2e).
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P1);
}

#[test]
fn prevented_combat_damage_triggers_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, QUILLED_GREATWURM])
        .battlefield(P1, &[FOG_BANK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let fog = s.find_on_battlefield(P1, &FOG_BANK).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[bear], P1));
    // Unblocked, the damage is dealt and Quilled Greatwurm triggers.
    let unblocked = resolve_top(
        &apply(
            &attacked,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(unblocked.stack.len(), 1);
    let s = resolve_top(&block(&attacked, P1, fog, bear));
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert_eq!(s.object(fog).unwrap().damage, 0, "prevented");
    assert!(
        s.stack.is_empty(),
        "Quilled Greatwurm doesn't trigger on prevented damage (rule 603.2g)"
    );
}

#[test]
fn an_entering_creature_is_checked_with_its_continuous_effects() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P0, &[GARRUKS_UPRISING, ELVISH_ARCHDRUID])
        .library(P0, &[FOREST; 3])
        .hand(P0, &[BEAST_KIN_RANGER])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    // Beast-Kin Ranger is a 3/3 Elf; the Archdruid makes it 4/4 the moment
    // it is on the battlefield (rule 603.6b).
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEAST_KIN_RANGER,
        vec![],
        Payment::tap(&forests),
    ));
    let ranger = s.find_on_battlefield(P0, &BEAST_KIN_RANGER).unwrap();
    assert_eq!(s.power(ranger), Some(4));
    assert_eq!(
        s.stack.len(),
        1,
        "Garruk's Uprising saw a power-4 creature enter"
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn aura_trigger_finds_the_aura_card_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ANGELIC_DESTINY, P0, &BEAR_CUB)
        .hand(P1, &[HEROS_DOWNFALL])
        .mana(P1, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The creature died; the Aura went to the graveyard by state-based
    // action (704.5m) and its trigger is waiting.
    assert!(s.find_in_graveyard(P0, &ANGELIC_DESTINY).is_some());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(
        s.find_in_hand(P0, &ANGELIC_DESTINY).is_some(),
        "rule 603.6e: the trigger found the new Aura object"
    );
}

fn faeries(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Faerie Token")
        .count()
}

/// Rules 400.7 / 603.7c: "this" of a permanent's ability isn't found once
/// it's in a graveyard, unless the ability triggered on that move: not by a
/// delayed trigger created while it was on the battlefield, nor by a
/// trigger on something else dying with it. A delayed trigger created after
/// it died ("when this dies, return it at the beginning of the next end
/// step") finds the card there.
#[test]
fn a_permanents_triggers_dont_find_it_in_the_graveyard() {
    let id = |n: &str| OracleId::new(n);
    let at_end = |effect| Effect::Delayed {
        at: mtg_engine::state::DelayedAt::NextEndStep,
        effect: Box::new(effect),
        targets: vec![],
        this_turn: false,
    };
    let to_hand = || Effect::ReturnToHand(Objects::This);
    let creature = |n: &'static str| CardDefinition::creature(id(n), n, "{0}", &["Bird"], 1, 1);
    let enters_then_back = creature("Homing").with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        at_end(to_hand()),
    ));
    let mourner = creature("Mourner").with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::creature().other()),
        vec![],
        to_hand(),
    ));
    let phoenix = creature("Phoenix").with_ability(Ability::when_dies(at_end(to_hand())));
    let sweep = CardDefinition::sorcery(id("sweep"), "Sweep", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .permanent(P0, enters_then_back)
        .permanent(P0, mourner)
        .permanent(P0, phoenix)
        .card_in_hand(P0, sweep)
        .build();
    let homing = s.find_on_battlefield_named(P0, "Homing").unwrap();
    let s = resolve_top(&activate(&s, P0, homing, 0, vec![], Payment::default()).unwrap());
    let sweep = s.find_in_hand_named(P0, "Sweep").unwrap();
    let s = resolve_stack(&cast_from(&s, P0, sweep, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand_named(P0, "Mourner").is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.find_in_hand_named(P0, "Homing").is_none());
    assert!(s.find_in_hand_named(P0, "Phoenix").is_some());
}
