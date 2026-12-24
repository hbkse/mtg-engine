use crate::helpers::*;
use crate::ids::TRIBUTE_TO_THE_WILD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Tribute to the Wild: Each opponent sacrifices an artifact or enchantment of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRIBUTE_TO_THE_WILD, "Tribute to the Wild", "{1}{G}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: artifact_or_enchantment(),
            count: Amount::Fixed(1),
        },
    )
}
