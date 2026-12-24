use crate::helpers::*;
use crate::ids::SAMITE_SANCTUARY;
use mtg_engine_core::ability::{Ability, Activator};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Samite Sanctuary: {2}: Prevent the next 1 damage that would be dealt to target creature this turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SAMITE_SANCTUARY, "Samite Sanctuary", "{2}{W}").with_ability(
        // Rule 602.1b: any player may activate it.
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::creature()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .activated_by(Activator::AnyPlayer)
        .with_text("{2}: Prevent the next 1 damage that would be dealt to target creature this turn. Any player may activate this ability."),
    )
}
