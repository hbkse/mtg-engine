use crate::ids::CUNNING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Cunning: Enchant creature
// Enchanted creature gets +3/+3.
// When enchanted creature attacks or blocks, sacrifice this Aura at the beginning of the next cleanup step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CUNNING, "Cunning", "{1}{U}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::attacks(ObjectFilter::attached()),
                    Trigger::Blocks {
                        what: ObjectFilter::attached(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                Effect::delayed(DelayedAt::NextCleanup, Effect::sacrifice(Objects::This)),
            )
            .with_text("When enchanted creature attacks or blocks, sacrifice this Aura at the beginning of the next cleanup step."),
        )
}
