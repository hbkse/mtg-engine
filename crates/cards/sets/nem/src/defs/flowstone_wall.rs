use crate::helpers::*;
use crate::ids::FLOWSTONE_WALL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flowstone Wall: Defender
// {R}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLOWSTONE_WALL, "Flowstone Wall", "{2}{R}", &["Wall"], 0, 6)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, -1))
                .with_text("{R}: This creature gets +1/-1 until end of turn."),
        )
}
