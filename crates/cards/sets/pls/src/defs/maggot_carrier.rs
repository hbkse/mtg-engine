use crate::helpers::*;
use crate::ids::MAGGOT_CARRIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Maggot Carrier: When this creature enters, each player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGGOT_CARRIER, "Maggot Carrier", "{B}", &["Zombie"], 1, 1)
        .with_ability(
            Ability::when_enters(lose(1, PlayerRef::EachPlayer))
                .with_text("When this creature enters, each player loses 1 life."),
        )
}
