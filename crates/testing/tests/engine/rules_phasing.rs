//! Phasing (rule 702.26): phased-out permanents are treated as though they
//! don't exist, and phase in during their controller's untap step.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// "Target creature phases out."
fn phase_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-phase-out"), "Test Phase Out", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::phase_out(Objects::Target(0)),
    )
}

/// Casts the phasing spell from P0's hand at `target` and resolves it.
fn phase_out(s: &GameState, target: ObjectId) -> GameState {
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(s);
    let spell = s.player(P0).hand[0];
    resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::PhasedOut)
}

/// Rules 702.26b / 702.26d / 702.26g: the creature and the Aura on it
/// phase out, keeping their ids, counters and attachment; nothing counts
/// them; they phase in together during their controller's untap step
/// (702.26a), not the other player's.
#[test]
fn a_phased_out_creature_and_its_aura_come_back_in_its_controllers_untap_step() {
    let s = Scenario::new()
        .card_in_hand(P0, phase_spell())
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &SPIRIT_SHACKLE, P1, &BEAR_CUB)
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let shackle = s.find_on_battlefield(P0, &SPIRIT_SHACKLE).unwrap();
    let s = phase_out(&s, bear);
    assert!(phased_out(&s, bear));
    assert!(phased_out(&s, shackle), "phased out indirectly");
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let creatures = s.objects_matching(&ObjectFilter::creature(), P0, None);
    assert!(
        !creatures.contains(&bear),
        "treated as though it doesn't exist"
    );
    // P1's untap step: both phase in, the Aura still on the Bear.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!phased_out(&s, bear));
    assert!(!phased_out(&s, shackle));
    assert_eq!(
        s.find_on_battlefield(P1, &BEAR_CUB),
        Some(bear),
        "same object"
    );
    assert_eq!(s.object(shackle).unwrap().attached_to, Some(bear));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.power(bear), Some(4));
}

/// "Permanents can't phase in."
fn time_lock() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("Time Lock"), "Time Lock", "{1}")
        .with_ability(Ability::Static(StaticAbility::PermanentsCantPhaseIn))
}

/// Rules 702.26a / 101.2: while a permanent says "permanents can't phase
/// in", phased-out permanents stay out in their controller's untap step;
/// once it's gone, they phase in at the next one.
#[test]
fn rule_702_26a_permanents_cant_phase_in_while_the_static_functions() {
    let s = Scenario::new()
        .card_in_hand(P0, phase_spell())
        .card_in_hand(P0, shatter())
        .permanent(P0, time_lock())
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lock = s.find_on_battlefield_named(P0, "Time Lock").unwrap();
    let s = phase_out(&s, bear);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(phased_out(&s, bear), "can't phase in");
    // Once the lock is destroyed, P1's next untap step phases it in.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let card = s.find_in_hand_named(P0, "Test Shatter").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(lock)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(!phased_out(&s, bear));
}

/// Rule 702.26a: what phased out under P1's control doesn't phase in during
/// P0's untap step.
#[test]
fn phasing_in_waits_for_the_controllers_untap_step() {
    let s = Scenario::new()
        .card_in_hand(P0, phase_spell())
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = phase_out(&s, bear);
    assert!(phased_out(&s, bear));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(phased_out(&s, bear), "not in P0's untap step");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!phased_out(&s, bear));
}

/// Rules 702.26b / 506.4: an attacking creature that phases out is removed
/// from combat and deals no damage.
#[test]
fn a_phased_out_attacker_is_removed_from_combat() {
    let s = Scenario::new()
        .card_in_hand(P0, phase_spell())
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = phase_out(&s, bear);
    assert!(s.object(bear).unwrap().attacking.is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
}

/// An artifact "{0}[, Sacrifice this artifact]: Target creature phases out.
/// It can't phase in for as long as you control this artifact."
fn warden(sacrifice: bool) -> CardDefinition {
    let mut costs = vec![Cost::Mana(ManaCost::parse("{0}").unwrap())];
    if sacrifice {
        costs.push(Cost::SacrificeThis);
    }
    CardDefinition::artifact(OracleId::new("test-warden"), "Test Warden", "{0}").with_ability(
        Ability::activated(
            costs,
            vec![TargetSpec::creature()],
            Effect::PhaseOut {
                what: Objects::Target(0),
                cant_phase_in: Some(CantPhaseIn::ForAsLongAs(ForAsLongAs::YouControlSource)),
            },
        ),
    )
}

/// "Destroy target artifact."
fn shatter() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-shatter"), "Test Shatter", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Rules 611.2b / 702.26a: "it can't phase in for as long as you control
/// this": it skips its controller's untap steps while you control the
/// source; once the source is gone, it phases in during that player's next
/// untap step.
#[test]
fn cant_phase_in_for_as_long_as_you_control_the_source() {
    let s = Scenario::new()
        .permanent(P0, warden(false))
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, shatter())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let warden = s
        .permanents()
        .find(|o| o.card.name == "Test Warden")
        .unwrap()
        .id;
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            warden,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(phased_out(&s, bear));
    let turn = s.turn.number;
    // P1's untap step and the next ones: still phased out.
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 3 && s.turn.step == Step::Upkeep
    });
    assert!(
        phased_out(&s, bear),
        "still out while P0 controls the source"
    );
    // P1's turn after the source is destroyed (in P0's turn): it phases in.
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 4 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let card = s.find_in_hand_named(P0, "Test Shatter").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(warden)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(warden).is_none_or(|o| !o.is_on_battlefield()));
    assert!(phased_out(&s, bear), "not until P1's untap step");
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 5 && s.turn.step == Step::Upkeep
    });
    assert!(!phased_out(&s, bear));
}

/// Rule 611.2b: a "for as long as" duration that never starts does
/// nothing: the source was sacrificed to activate, so the creature phases
/// in as usual, during its controller's next untap step.
#[test]
fn cant_phase_in_for_as_long_as_does_nothing_if_it_never_starts() {
    let s = Scenario::new()
        .permanent(P0, warden(true))
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let warden = s
        .permanents()
        .find(|o| o.card.name == "Test Warden")
        .unwrap()
        .id;
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            warden,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(phased_out(&s, bear));
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 1 && s.turn.step == Step::Upkeep
    });
    assert!(!phased_out(&s, bear));
}

/// "Until the end of your next turn, they can't phase in" (Teferi,
/// Timeless Voyager's −8): they stay out through the opponent's next untap
/// step and phase in during the one after your next turn.
#[test]
fn cant_phase_in_until_the_end_of_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TIMELESS_VOYAGER])
        .counters(P0, &TEFERI_TIMELESS_VOYAGER, CounterKind::Loyalty, 4)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TIMELESS_VOYAGER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, teferi, "−8");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            teferi,
            index,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(phased_out(&s, bear) && phased_out(&s, lions));
    assert!(
        !phased_out(&s, angel),
        "only the target opponent's creatures"
    );
    let turn = s.turn.number;
    // P1's next turn: still phased out.
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 1 && s.turn.step == Step::Upkeep
    });
    assert!(phased_out(&s, bear) && phased_out(&s, lions));
    // P0's next turn ends; P1's turn after that: they phase in.
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 3 && s.turn.step == Step::Upkeep
    });
    assert!(!phased_out(&s, bear) && !phased_out(&s, lions));
}

/// A creature with phasing that draws a card as it phases out and gains 1
/// life as it phases in.
fn phaser() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("phaser"),
        "Phaser",
        "{1}",
        &["Illusion"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Phasing])
    .with_ability(Ability::triggered(
        Trigger::phases_out(ObjectFilter::attached_self()),
        vec![],
        Effect::draw(1),
    ))
    .with_ability(Ability::triggered(
        Trigger::phases_in(ObjectFilter::attached_self()),
        vec![],
        Effect::gain_life(1),
    ))
}

fn upkeep_of(s: &GameState, turn: u32) -> GameState {
    let s = advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep);
    if s.stack.is_empty() {
        s
    } else {
        resolve_stack(&s)
    }
}

/// Rules 702.26a / 502.1 / 603.10b: a permanent with phasing phases out in
/// its controller's untap step and in at the next one, before untapping,
/// and its own abilities trigger on both.
#[test]
fn rule_702_26a_phasing_alternates_and_triggers() {
    let s = Scenario::new()
        .permanent(P0, phaser())
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let id = s.find_on_battlefield_named(P0, "Phaser").unwrap();
    let hand = s.player(P0).hand.len();
    let s = upkeep_of(&s, 2);
    assert!(!phased_out(&s, id), "not the opponent's untap step");
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, id));
    assert_eq!(s.player(P0).hand.len(), hand + 1, "phased out trigger");
    let life = s.player(P0).life;
    let s = upkeep_of(&s, 5);
    assert!(!phased_out(&s, id));
    assert_eq!(s.player(P0).life, life + 1, "phased in trigger");
}

/// Rule 101.2: "can't phase out" wins over phasing, an effect, and phasing
/// out indirectly (702.26g).
#[test]
fn rule_101_2_cant_phase_out() {
    let anchor = CardDefinition::artifact(OracleId::new("anchor"), "Anchor", "{1}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::permanent().subtype("Aura").any_of(vec![
                ObjectFilter::permanent().subtype("Aura"),
                ObjectFilter::permanent().subtype("Illusion"),
            ]),
            restriction: Restriction::CantPhaseOut,
        }),
    );
    let s = Scenario::new()
        .card_in_hand(P0, phase_spell())
        .permanent(P0, phaser())
        .permanent(P1, anchor)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &SPIRIT_SHACKLE, P1, &BEAR_CUB)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let shackle = s.find_on_battlefield(P0, &SPIRIT_SHACKLE).unwrap();
    let s = phase_out(&s, bear);
    assert!(phased_out(&s, bear));
    // Left behind, it goes to the graveyard (704.5m).
    assert!(s.object(shackle).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Rules 702.26b-c: what phases out and what phases in swap at once: a
/// creature with phasing that was out comes in, and stays.
#[test]
fn rule_702_26_permanents_phase_in_and_out_simultaneously() {
    let swap = CardDefinition::instant(OracleId::new("swap"), "Swap", "{U}").spell(
        vec![],
        Effect::PhaseInAndOut {
            phase_in: ObjectFilter::creature(),
            phase_out: Objects::Matching(ObjectFilter::creature().with_keyword(Keyword::Phasing)),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, phase_spell())
        .card_in_hand(P0, swap)
        .permanent(P0, phaser())
        .permanent(P1, phaser())
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .build();
    let mine = s.find_on_battlefield_named(P0, "Phaser").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Phaser").unwrap();
    let s = resolve_stack(&phase_out(&s, mine));
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let card = s.find_in_hand_named(P0, "Swap").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(!phased_out(&s, mine));
    assert!(phased_out(&s, theirs));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Rules 702.26d-e: a permanent that phased out again before "when this
/// phases in, put a counter on it" resolves isn't affected.
#[test]
fn rule_702_26e_a_phased_out_permanent_gets_no_counter() {
    let wurm = CardDefinition::creature(OracleId::new("wurm"), "Wurm", "{1}", &["Wurm"], 1, 1)
        .with_keywords(&[Keyword::Phasing])
        .with_ability(Ability::triggered(
            Trigger::phases_in(ObjectFilter::attached_self()),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ));
    let s = Scenario::new()
        .card_in_hand(P0, phase_spell())
        .permanent(P0, wurm)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let id = s.find_on_battlefield_named(P0, "Wurm").unwrap();
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, id));
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Upkeep);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&phase_out(&s, id));
    assert!(phased_out(&s, id));
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Rules 302.6 / 702.26d: phasing out in the untap step and back in later
/// that turn doesn't break its controller's control of it: it can attack
/// that turn.
#[test]
fn rule_302_6_a_creature_that_phased_out_and_in_this_turn_can_attack() {
    let swap = CardDefinition::instant(OracleId::new("swap"), "Swap", "{U}").spell(
        vec![],
        Effect::PhaseInAndOut {
            phase_in: ObjectFilter::creature(),
            phase_out: Objects::Matching(ObjectFilter::creature().subtype("Wall")),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, phaser())
        .card_in_hand(P0, swap)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let card = s.find_in_hand_named(P0, "Phaser").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let id = s.find_on_battlefield_named(P0, "Phaser").unwrap();
    assert!(s.object(id).unwrap().summoning_sick);
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, id));
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let card = s.find_in_hand_named(P0, "Swap").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(!phased_out(&s, id));
    assert!(!s.object(id).unwrap().summoning_sick);
}

/// An enchantment "When this enters, target creature phases out until this
/// leaves the battlefield. Tap it as it phases in this way."
fn cell() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("cell"), "Cell", "{1}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::PhaseOutUntilSourceLeaves {
                what: Objects::Target(0),
                tapped: true,
            },
        ),
    )
}

/// Rule 610.4: what phased out until a permanent leaves phases in
/// immediately after that event: it doesn't see creatures die at the same
/// time.
#[test]
fn rule_610_4_it_phases_in_after_the_event_that_ended_the_duration() {
    let mourner =
        CardDefinition::creature(OracleId::new("mourner"), "Mourner", "{1}", &["Human"], 2, 2)
            .with_ability(Ability::triggered(
                Trigger::On(EventFilter::dies(ObjectFilter::creature())),
                vec![],
                Effect::gain_life(1),
            ));
    let wipe = CardDefinition::instant(OracleId::new("wipe"), "Wipe", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent())),
    );
    let s = Scenario::new()
        .card_in_hand(P0, cell())
        .card_in_hand(P0, wipe)
        .mana(P0, ManaType::Colorless, 1)
        .permanent(P1, mourner)
        .build();
    let mourner = s.find_on_battlefield_named(P1, "Mourner").unwrap();
    let card = s.find_in_hand_named(P0, "Cell").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = resolve_stack(&if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(mourner)])
    } else {
        s
    });
    assert!(phased_out(&s, mourner));
    // The Bear arrives after the Cell, and dies along with it.
    let s = Scenario::new().battlefield(P1, &[BEAR_CUB]).add_to(&s);
    let card = s.find_in_hand_named(P0, "Wipe").unwrap();
    let life = s.player(P1).life;
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(!phased_out(&s, mourner));
    let o = s.object(mourner).expect("it wasn't there to be destroyed");
    assert!(o.tapped);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.player(P1).life, life);
}

/// Rule 101.2: "all phased-out creatures phase in" doesn't bring back one
/// that "can't phase in".
#[test]
fn rule_101_2_an_effect_doesnt_phase_in_what_cant() {
    let swap = CardDefinition::instant(OracleId::new("swap"), "Swap", "{0}").spell(
        vec![],
        Effect::PhaseInAndOut {
            phase_in: ObjectFilter::creature(),
            phase_out: Objects::Matching(ObjectFilter::creature().subtype("Wall")),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, swap)
        .permanent(P0, warden(false))
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let warden = s.find_on_battlefield_named(P0, "Test Warden").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            warden,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(phased_out(&s, bear));
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(phased_out(&s, bear));
}

/// Rules 702.26m / 703.4a: with the untap step skipped, nothing phases in or
/// out that turn. 702.26p: two instances of phasing do what one does.
/// 702.26j: an Aura phasing out and in with its creature doesn't become
/// unattached or attached.
#[test]
fn rule_702_26m_phasing_waits_out_a_skipped_untap_step() {
    let twice = CardDefinition::creature(OracleId::new("twice"), "Twice", "{1}", &[], 1, 1)
        .with_keywords(&[Keyword::Phasing, Keyword::Phasing]);
    let gain = |trigger| Ability::triggered(trigger, vec![], Effect::gain_life(1));
    let clingy = CardDefinition::aura(
        OracleId::new("clingy"),
        "Clingy",
        "{1}",
        ObjectFilter::creature(),
    )
    .with_ability(gain(Trigger::BecomesUnattached))
    .with_ability(gain(Trigger::On(EventFilter::new(
        EventKind::BecameAttached,
    ))));
    let still = CardDefinition::enchantment(OracleId::new("still"), "Still", "{1}").with_ability(
        Ability::Static(StaticAbility::SkipStep {
            who: Who::Any,
            step: Step::Untap,
        }),
    );
    let run = |skipping: bool| {
        let mut s = Scenario::new()
            .permanent(P0, twice.clone())
            .permanent(P0, clingy.clone())
            .unknown_library(P0, 9)
            .unknown_library(P1, 9);
        if skipping {
            s = s.permanent(P1, still.clone());
        }
        let mut s = s.build();
        let id = s.find_on_battlefield_named(P0, "Twice").unwrap();
        let aura = s.find_on_battlefield_named(P0, "Clingy").unwrap();
        s.object_mut(aura).unwrap().attached_to = Some(id);
        (s, id, aura)
    };
    let (s, id, _) = run(true);
    assert!(!phased_out(&upkeep_of(&s, 3), id));
    let (s, id, aura) = run(false);
    let s = upkeep_of(&s, 3);
    assert!(phased_out(&s, id));
    let s = upkeep_of(&s, 5);
    assert!(!phased_out(&s, id));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(id));
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 611.2b / 603.7c / 702.26c: "it phases out. It can't phase in for as
/// long as this remains tapped. When this becomes untapped, that permanent
/// phases in": that permanent alone. The duration is over once it untapped:
/// tapping it again doesn't start it anew.
#[test]
fn rule_611_2b_a_hold_that_ended_doesnt_start_again() {
    let coffer = CardDefinition::artifact(OracleId::new("coffer"), "Coffer", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::call("phased out", Objects::Target(0)),
                Effect::PhaseOut {
                    what: Objects::Target(0),
                    cant_phase_in: Some(CantPhaseIn::ForAsLongAs(ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    })),
                },
                Effect::delayed(
                    state::DelayedAt::NextTime(Box::new(Trigger::becomes_untapped(
                        ObjectFilter::attached_self(),
                    ))),
                    Effect::PhaseInAndOut {
                        phase_in: ObjectFilter::permanent()
                            .with(Predicate::Is(Objects::named("phased out"))),
                        phase_out: Objects::Matching(ObjectFilter::creature().subtype("Wall")),
                    },
                ),
            ]),
        ),
    );
    let set = |name: &str, effect: fn(Objects) -> Effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}").spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            effect(Objects::Target(0)),
        )
    };
    let s = Scenario::new()
        .permanent(P0, coffer)
        .battlefield(P1, &[BEAR_CUB, SIEGE_WURM])
        .card_in_hand(P0, phase_spell())
        .card_in_hand(P0, set("Untap", Effect::Untap))
        .card_in_hand(P0, set("Tap", Effect::Tap))
        .build();
    let coffer = s.find_on_battlefield_named(P0, "Coffer").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = phase_out(&s, wurm);
    let target = vec![Target::Object(bear)];
    let s = resolve_top(&activate(&s, P0, coffer, 0, target, Payment::default()).unwrap());
    assert!(phased_out(&s, bear) && phased_out(&s, wurm));
    let on_coffer = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let target = vec![Target::Object(coffer)];
        resolve_top(&cast_from(s, P0, card, target, Payment::default()).unwrap())
    };
    let s = on_coffer(&s, "Untap");
    assert!(phased_out(&s, bear), "its trigger is on the stack");
    assert_eq!(s.stack.len(), 1);
    let s = on_coffer(&s, "Tap");
    assert!(s.object(coffer).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!phased_out(&s, bear));
    assert!(phased_out(&s, wurm), "only that permanent");
}
