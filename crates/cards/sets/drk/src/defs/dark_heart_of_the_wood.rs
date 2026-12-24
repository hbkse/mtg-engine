use crate::ids::DARK_HEART_OF_THE_WOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dark Heart of the Wood: Sacrifice a Forest: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DARK_HEART_OF_THE_WOOD, "Dark Heart of the Wood", "{B}{G}")
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Forest").you_control(),
                )],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("Sacrifice a Forest: You gain 3 life."),
        )
}
