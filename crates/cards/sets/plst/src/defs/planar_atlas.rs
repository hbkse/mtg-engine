use crate::ids::PLANAR_ATLAS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Planar Atlas: This artifact enters tapped.
// When this artifact enters, you may look at the top four cards of your library. If you do, reveal up to one land card from among them, then put that card on top of your library and the rest on the bottom in a random order.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PLANAR_ATLAS, "Planar Atlas", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }),
        }).with_text("When this artifact enters, you may look at the top four cards of your library. If you do, reveal up to one land card from among them, then put that card on top of your library and the rest on the bottom in a random order."))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
