use crate::ids::COLLECTED_COMPANY;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Collected Company: Look at the top six cards of your library. Put up to two creature cards with mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COLLECTED_COMPANY, "Collected Company", "{3}{G}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(6),
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .max_mana_value(3),
            min: 0,
            max: 2,
            destination: CardDestination::Battlefield,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        },
    )
}
