use crate::ids::AETHER_STORM;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aether Storm: Creature spells can't be cast. Pay 4 life: Destroy this
// enchantment. It can't be regenerated. Any player may activate this
// ability.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AETHER_STORM, "Aether Storm", "{3}{U}")
        .with_ability(Ability::Static(StaticAbility::CantBeCast {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
        }))
        .with_ability(
            // Rule 602.1b: any player may activate it.
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                ..ActivatedAbility::new(
                    vec![Cost::PayLife(4)],
                    vec![],
                    Effect::destroy_no_regeneration(Objects::This),
                )
            })
            .with_text("Pay 4 life: Destroy this enchantment. It can't be regenerated. Any player may activate this ability."),
        )
}
