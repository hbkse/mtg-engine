use crate::helpers::*;
use crate::ids::FLOWSTONE_HELLION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flowstone Hellion: Haste
// {0}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_HELLION,
        "Flowstone Hellion",
        "{4}{R}",
        &["Hellion", "Beast"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(vec![mana("{0}")], vec![], Effect::pump_self(1, -1))
            .with_text("{0}: This creature gets +1/-1 until end of turn."),
    )
}
