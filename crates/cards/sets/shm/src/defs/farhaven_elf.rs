use crate::ids::FARHAVEN_ELF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Farhaven Elf: When this creature enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FARHAVEN_ELF, "Farhaven Elf", "{2}{G}", &["Elf", "Druid"], 1, 1)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::BattlefieldTapped,
                )),
            })
            .with_text("When this creature enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
