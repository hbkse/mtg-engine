use crate::ids::VOLITION_REINS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Volition Reins: Enchant permanent
// When this Aura enters, if enchanted permanent is tapped, untap it.
// You control enchanted permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VOLITION_REINS,
        "Volition Reins",
        "{3}{U}{U}{U}",
        ObjectFilter::permanent(),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::permanent().tapped(true),
            },
            vec![],
            Effect::Untap(Objects::Attached),
        )
        .with_text("When this Aura enters, if enchanted permanent is tapped, untap it."),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
