use crate::helpers::*;
use crate::ids::GUTLESS_GHOUL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gutless Ghoul: {1}, Sacrifice a creature: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUTLESS_GHOUL, "Gutless Ghoul", "{2}{B}", &["Zombie"], 2, 2)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
                ],
                vec![],
                Effect::gain_life(2),
            )
            .with_text("{1}, Sacrifice a creature: You gain 2 life."),
        )
}
