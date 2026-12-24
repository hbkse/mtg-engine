use crate::helpers::*;
use crate::ids::CLAWS_OF_GIX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Claws of Gix: {1}, Sacrifice a permanent: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLAWS_OF_GIX, "Claws of Gix", "{0}").with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control()),
            ],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{1}, Sacrifice a permanent: You gain 1 life."),
    )
}
