use crate::ids::FERTILE_THICKET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::ObjectFilter;

// Fertile Thicket: This land enters tapped.
// When this land enters, you may look at the top five cards of your library. If you do, reveal up to one basic land card from among them, then put that card on top of your library and the rest on the bottom in any order.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(FERTILE_THICKET, "Fertile Thicket")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::basic_land_card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::TopOfLibrary,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                }),
            })
            .with_text("When this land enters, you may look at the top five cards of your library. If you do, reveal up to one basic land card from among them, then put that card on top of your library and the rest on the bottom in any order."),
        )
        .with_ability(Ability::tap_for_mana(Green))
}
