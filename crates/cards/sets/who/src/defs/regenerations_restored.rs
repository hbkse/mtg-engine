use crate::ids::REGENERATIONS_RESTORED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Regenerations Restored: Vanishing 12 (This enchantment enters with twelve time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// Whenever one or more time counters are removed from this enchantment, scry 1 and you gain 1 life. Then if this enchantment has no time counters on it, exile it. When you do, take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REGENERATIONS_RESTORED, "Regenerations Restored", "{W}{U}")
        .vanishing(Some(12))
        .with_ability(
            Ability::triggered(
                Trigger::counters_removed(
                    ObjectFilter::attached_self(),
                    CounterKind::time(),
                    false,
                ),
                vec![],
                Effect::seq(vec![
                    Effect::scry(1),
                    Effect::gain_life(1),
                    // Only while it's still on the battlefield (400.7).
                    Effect::exile(Objects::Matching(ObjectFilter::attached_self().with(
                        Predicate::Not(Box::new(Predicate::Counter(CounterKind::time()))),
                    )))
                    .named("exiled"),
                    // Rule 603.12: "when you do".
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![],
                            effect: Box::new(Effect::ExtraTurn { player: PlayerRef::Controller, rules: vec![] }),
                        },
                    ),
                ]),
            )
            .with_text("Whenever one or more time counters are removed from this enchantment, scry 1 and you gain 1 life. Then if this enchantment has no time counters on it, exile it. When you do, take an extra turn after this one."),
        )
}
