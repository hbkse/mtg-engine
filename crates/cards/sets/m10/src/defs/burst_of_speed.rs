use crate::helpers::*;
use crate::ids::BURST_OF_SPEED;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Burst of Speed: Creatures you control gain haste until end of turn. (They can attack and {T} even if they just came under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURST_OF_SPEED, "Burst of Speed", "{R}").spell(
        vec![],
        Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
    )
}
