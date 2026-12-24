//! Fabricate (rule 702.123): "When this permanent enters, you may put N
//! +1/+1 counters on it. If you don't, create N 1/1 colorless Servo
//! artifact creature tokens." (`Ability::fabricate`).

use crate::common::*;

use mtg_engine::*;

fn crafter(n: u32) -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-crafter"), "Crafter", "{0}", &[], 1, 1)
        .with_ability(Ability::fabricate(n))
}

fn servos(s: &GameState) -> usize {
    s.permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Servo Token"))
        .count()
}

/// Cast the crafter and resolve it: its fabricate trigger is on the stack.
fn entered(s: &GameState) -> (GameState, ObjectId) {
    let card = s.find_in_hand_named(P0, "Crafter").unwrap();
    let s = resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "fabricate triggered");
    let id = s.find_on_battlefield_named(P0, "Crafter").unwrap();
    (s, id)
}

/// Rule 702.123a: as the trigger resolves, its controller chooses the
/// counters or the Servos; the creature doesn't enter with the counters.
#[test]
fn rule_702_123a_fabricate_chooses_counters_or_servos() {
    let s = Scenario::new().card_in_hand(P0, crafter(2)).build();
    let (s, id) = entered(&s);
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChoiceOf { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    assert_eq!(queries::choice_labels(&s).len(), 2);
    let counters = option(&s, P0, 0);
    assert_eq!(
        counters
            .object(id)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(servos(&counters), 0);
    let tokens = option(&s, P0, 1);
    assert_eq!(
        tokens
            .object(id)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(servos(&tokens), 2);
    let servo = tokens
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|o| tokens.object(*o).unwrap().card.name == "Servo Token")
        .unwrap();
    let chars = tokens.characteristics(servo).unwrap();
    assert!(chars.is_creature() && chars.types.contains(&CardType::Artifact));
    assert_eq!((chars.power, chars.toughness), (Some(1), Some(1)));
}

/// Rule 702.123a (Glint-Sleeve Artisan's ruling): with the creature gone
/// as the trigger resolves, there's no choice: the Servos are created.
#[test]
fn rule_702_123a_fabricate_after_the_creature_left_creates_servos() {
    let bounce = CardDefinition::instant(OracleId::new("test-bounce"), "Bounce", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, crafter(1))
        .card_in_hand(P0, bounce)
        .build();
    let (s, id) = entered(&s);
    let bounce = s.find_in_hand_named(P0, "Bounce").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bounce,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield_named(P0, "Crafter").is_none());
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "no choice: {:?}", s.pending);
    assert_eq!(servos(&s), 1);
}

/// Rule 702.123a: choosing the counters when none can be put on it is not
/// putting them, so the Servos are created.
#[test]
fn rule_702_123a_fabricate_counters_that_cant_be_put_give_servos() {
    let ward = CardDefinition::artifact(OracleId::new("test-ward"), "Ward Off", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_have_counters(
            ObjectFilter::creature(),
            None,
        )));
    let s = Scenario::new()
        .card_in_hand(P0, crafter(2))
        .permanent(P0, ward)
        .build();
    let (s, id) = entered(&s);
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(servos(&s), 2);
}

/// Rule 702.123b: each instance triggers separately.
#[test]
fn rule_702_123b_two_instances_trigger_separately() {
    let twice = crafter(1).with_ability(Ability::fabricate(1));
    let s = Scenario::new().card_in_hand(P0, twice).build();
    let card = s.find_in_hand_named(P0, "Crafter").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 2);
}
