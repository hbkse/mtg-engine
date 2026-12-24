use crate::helpers::*;
use crate::ids::THIRST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thirst: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// At the beginning of your upkeep, sacrifice this Aura unless you pay {U}.
pub fn card() -> CardDefinition {
    CardDefinition::aura(THIRST, "Thirst", "{2}{U}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Tap(Objects::Attached),
            )
            .with_text("When this Aura enters, tap enchanted creature."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(upkeep_sacrifice_unless_pay(
            "{U}",
            "At the beginning of your upkeep, sacrifice this Aura unless you pay {U}.",
        ))
}
