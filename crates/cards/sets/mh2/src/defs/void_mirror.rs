use crate::ids::VOID_MIRROR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Void Mirror: Whenever a player casts a spell, if no colored mana was spent to cast it, counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VOID_MIRROR, "Void Mirror", "{2}").with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            // Colorless mana has no color (rule 105.2c).
            Condition::AmountEquals {
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ColorsOfManaSpentToCast,
                },
                n: 0,
            },
            vec![],
            Effect::counter(Objects::Triggering),
        )
        .with_text("Whenever a player casts a spell, if no colored mana was spent to cast it, counter that spell."),
    )
}
