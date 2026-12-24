use crate::helpers::*;
use crate::ids::MALAKIR_BLOOD_PRIEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Malakir Blood-Priest: When this creature enters, each opponent loses X life and you gain X life, where X is the number of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALAKIR_BLOOD_PRIEST,
        "Malakir Blood-Priest",
        "{1}{B}",
        &["Vampire", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: party_size(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: party_size(),
                },
            ]),
        )
        .with_text("When this creature enters, each opponent loses X life and you gain X life, where X is the number of creatures in your party."),
    )
}
