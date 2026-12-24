use crate::ids::BUBBLE_SNARE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bubble Snare: Kicker {2}{U}
// Enchant creature
// When this Aura enters, if it was kicked, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BUBBLE_SNARE,
        "Bubble Snare",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::kicker("{2}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("When this Aura enters, if it was kicked, tap enchanted creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
