use crate::ids::FROZEN_SOLID;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Frozen Solid: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// When enchanted creature is dealt damage, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FROZEN_SOLID,
        "Frozen Solid",
        "{1}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for all the damage dealt at the same time.
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted creature is dealt damage, destroy it."),
    )
}
