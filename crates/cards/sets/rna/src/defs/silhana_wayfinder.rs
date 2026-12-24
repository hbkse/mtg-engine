use crate::ids::SILHANA_WAYFINDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Silhana Wayfinder: When this creature enters, look at the top four cards of your library. You may reveal a creature or land card from among them and put it on top of your library. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILHANA_WAYFINDER, "Silhana Wayfinder", "{1}{G}", &["Elf", "Scout"], 2, 1)
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            })
            .with_text("When this creature enters, look at the top four cards of your library. You may reveal a creature or land card from among them and put it on top of your library. Put the rest on the bottom of your library in a random order."),
        )
}
