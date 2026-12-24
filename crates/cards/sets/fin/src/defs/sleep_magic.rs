use crate::ids::SLEEP_MAGIC;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sleep Magic: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// When enchanted creature is dealt damage, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SLEEP_MAGIC, "Sleep Magic", "{U}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Tap(Objects::Attached),
            )
            .with_text("When this Aura enters, tap enchanted creature."),
        )
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached()),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When enchanted creature is dealt damage, sacrifice this Aura."),
        )
}
