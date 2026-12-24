use crate::helpers::*;
use crate::ids::TOOTH_AND_CLAW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tooth and Claw: Sacrifice two creatures: Create a 3/1 red Beast creature token named Carnivore.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TOOTH_AND_CLAW, "Tooth and Claw", "{3}{R}").with_ability(
        Ability::activated(
            vec![Cost::sacrifice_permanents(
                creatures_you_control(),
                2,
                vec![],
            )],
            vec![],
            Effect::create_tokens(token("ema", token_ids::CARNIVORE), 1),
        )
        .with_text(
            "Sacrifice two creatures: Create a 3/1 red Beast creature token named Carnivore.",
        ),
    )
}
