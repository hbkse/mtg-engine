use crate::helpers::*;
use crate::ids::SPINNING_WHEEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spinning Wheel: {T}: Add one mana of any color.
// {5}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPINNING_WHEEL, "Spinning Wheel", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{5}, {T}: Tap target creature."),
        )
}
