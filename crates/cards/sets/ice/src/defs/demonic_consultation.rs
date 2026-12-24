use crate::helpers::*;
use crate::ids::DEMONIC_CONSULTATION;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Demonic Consultation: Choose a card name. Exile the top six cards of your library, then reveal cards from the top of your library until you reveal a card with the chosen name. Put that card into your hand and exile all other cards revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEMONIC_CONSULTATION, "Demonic Consultation", "{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CardName),
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(6)),
            }),
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().chosen_name(),
                destination: CardDestination::Hand,
                rest: RestDestination::Exile,
                count: None,
                choose: None,
            },
        ]),
    )
}
