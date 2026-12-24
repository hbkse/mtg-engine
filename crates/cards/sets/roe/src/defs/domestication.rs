use crate::ids::DOMESTICATION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Domestication: Enchant creature
// You control enchanted creature.
// At the beginning of your end step, if enchanted creature's power is 4 or greater, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DOMESTICATION,
        "Domestication",
        "{2}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::creature().min_power(4),
            },
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of your end step, if enchanted creature's power is 4 or greater, sacrifice this Aura."),
    )
}
