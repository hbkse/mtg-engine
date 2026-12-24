use crate::helpers::*;
use crate::ids::PRIMITIVE_JUSTICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Primitive Justice: As an additional cost to cast this spell, you may pay {1}{R} and/or {1}{G} any number of times.
// Destroy target artifact. For each additional {1}{R} you paid, destroy another target artifact. For each additional {1}{G} you paid, destroy another target artifact, and you gain 1 life.
pub fn card() -> CardDefinition {
    // Rule 608.2c: one after another, not at once.
    let paid = |instance: usize| Amount::Quantity {
        of: Objects::This,
        what: Quantity::TimesPaid(instance),
    };
    CardDefinition::sorcery(PRIMITIVE_JUSTICE, "Primitive Justice", "{1}{R}")
        .with_ability(Ability::RepeatableAdditionalCost(cost("{1}{R}")))
        .with_ability(Ability::RepeatableAdditionalCost(cost("{1}{G}")))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .exactly(Amount::Plus(
                        Box::new(Amount::Minus(
                            Box::new(paid(0)),
                            Box::new(Amount::Scaled(Box::new(paid(1)), -1)),
                        )),
                        1,
                    )),
            ],
            Effect::seq(vec![
                Effect::ForEachObject {
                    what: Objects::EachTarget,
                    effect: Box::new(Effect::Destroy(Objects::Affected)),
                },
                Effect::Repeat {
                    times: paid(1),
                    effect: Box::new(Effect::gain_life(1)),
                },
            ]),
        )
}
