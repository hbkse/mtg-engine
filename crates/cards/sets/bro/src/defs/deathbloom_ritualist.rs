use crate::helpers::*;
use crate::ids::DEATHBLOOM_RITUALIST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Deathbloom Ritualist: {T}: Add X mana of any one color, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHBLOOM_RITUALIST,
        "Deathbloom Ritualist",
        "{3}{B}{G}",
        &["Elf", "Warlock"],
        3,
        5,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: count(creature_card_in_your_graveyard()),
        },
        restriction: None,
        rider: None,
        persistent: false,
    }))
}
