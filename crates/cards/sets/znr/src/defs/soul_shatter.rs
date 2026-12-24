use crate::helpers::*;
use crate::ids::SOUL_SHATTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Soul Shatter: Each opponent sacrifices a creature or planeswalker with the greatest mana value among creatures and planeswalkers they control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOUL_SHATTER, "Soul Shatter", "{2}{B}").spell(
        vec![],
        // Rule 202.3: the greatest among their creatures and planeswalkers;
        // a tie is theirs to break (608.2d).
        Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: creature_or_planeswalker()
                .greatest_mana_value_among_its_controllers(creature_or_planeswalker()),
            count: Amount::Fixed(1),
        },
    )
}
