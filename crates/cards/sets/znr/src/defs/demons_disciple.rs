use crate::helpers::*;
use crate::ids::DEMONS_DISCIPLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Demon's Disciple: When this creature enters, each player sacrifices a creature or planeswalker of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMONS_DISCIPLE,
        "Demon's Disciple",
        "{2}{B}",
        &["Human", "Cleric"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: creature_or_planeswalker(),
            count: Amount::Fixed(1),
        })
        .with_text("When this creature enters, each player sacrifices a creature or planeswalker of their choice."),
    )
}
