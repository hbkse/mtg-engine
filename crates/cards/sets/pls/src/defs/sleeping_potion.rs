use crate::ids::SLEEPING_POTION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sleeping Potion: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// When enchanted creature becomes the target of a spell or ability, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SLEEPING_POTION, "Sleeping Potion", "{1}{U}", ObjectFilter::creature())
        .with_ability(
            Ability::when_enters(Effect::Tap(Objects::Attached))
                .with_text("When this Aura enters, tap enchanted creature."),
        )
        // Rule 502.3: it doesn't untap.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached(), Who::Any),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text("When enchanted creature becomes the target of a spell or ability, sacrifice this Aura."),
        )
}
