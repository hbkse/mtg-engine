use crate::helpers::*;
use crate::ids::DELUGE_OF_DOOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Deluge of Doom: All creatures get -X/-X until end of turn, where X is the number of card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(card_types_in_your_graveyard()), -1);
    CardDefinition::sorcery(DELUGE_OF_DOOM, "Deluge of Doom", "{2}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: x(),
            toughness: x(),
        },
    )
}
