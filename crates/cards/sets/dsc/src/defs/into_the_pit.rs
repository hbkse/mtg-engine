use crate::helpers::*;
use crate::ids::INTO_THE_PIT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Into the Pit: You may look at the top card of your library any time.
// You may cast spells from the top of your library by sacrificing a nonland permanent in addition to paying their other costs.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INTO_THE_PIT, "Into the Pit", "{2}{B}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![Cost::SacrificeMatching(nonland_permanent().you_control())],
            life_for_mana_value: false,
        }))
}
