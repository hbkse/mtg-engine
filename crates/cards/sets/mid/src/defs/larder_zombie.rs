use crate::helpers::*;
use crate::ids::LARDER_ZOMBIE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Larder Zombie: Defender
// Tap three untapped creatures you control: Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(LARDER_ZOMBIE, "Larder Zombie", "{U}", &["Zombie"], 1, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(creatures_you_control().tapped(false), 3)],
                vec![],
                Effect::surveil(1),
            )
            .with_text("Tap three untapped creatures you control: Surveil 1."),
        )
}
