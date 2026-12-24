use crate::helpers::*;
use crate::ids::RELIC_OF_LEGENDS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Relic of Legends: {T}: Add one mana of any color.
// Tap an untapped legendary creature you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RELIC_OF_LEGENDS, "Relic of Legends", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(Ability::mana_ability(
            vec![Cost::tap_matching(
                ObjectFilter::creature()
                    .supertype(Supertype::Legendary)
                    .you_control()
                    .tapped(false),
                1,
            )],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
