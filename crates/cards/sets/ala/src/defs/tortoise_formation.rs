use crate::helpers::*;
use crate::ids::TORTOISE_FORMATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tortoise Formation: Creatures you control gain shroud until end of turn. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TORTOISE_FORMATION, "Tortoise Formation", "{3}{U}").spell(
        vec![],
        Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Shroud),
    )
}
