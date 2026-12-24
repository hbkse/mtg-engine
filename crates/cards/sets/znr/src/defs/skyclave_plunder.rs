use crate::helpers::*;
use crate::ids::SKYCLAVE_PLUNDER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skyclave Plunder: Look at the top X cards of your library, where X is three plus the number of creatures in your party. Put three of those cards into your hand and the rest on the bottom of your library in a random order. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKYCLAVE_PLUNDER, "Skyclave Plunder", "{4}{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibraryAmount(Amount::Plus(Box::new(party_size()), 3)),
            filter: ObjectFilter::card_in_library(),
            min: 3,
            max: 3,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    )
}
