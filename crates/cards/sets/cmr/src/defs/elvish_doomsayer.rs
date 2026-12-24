use crate::helpers::*;
use crate::ids::ELVISH_DOOMSAYER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Doomsayer: When this creature dies, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_DOOMSAYER,
        "Elvish Doomsayer",
        "{1}{B}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(discard_for(1, PlayerRef::EachOpponent))
            .with_text("When this creature dies, each opponent discards a card."),
    )
}
