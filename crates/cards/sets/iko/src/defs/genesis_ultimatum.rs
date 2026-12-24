use crate::helpers::*;
use crate::ids::GENESIS_ULTIMATUM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Genesis Ultimatum: Look at the top five cards of your library. Put any number of permanent cards from among them onto the battlefield and the rest into your hand. Exile Genesis Ultimatum.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        GENESIS_ULTIMATUM,
        "Genesis Ultimatum",
        "{G}{G}{U}{U}{U}{R}{R}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::call(
                "remembered",
                Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                },
            ),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: permanent_card(FilterZone::Library),
                min: 0,
                max: 5,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_library().among(Objects::named("remembered")),
            )),
            Effect::exile(Objects::This),
        ]),
    )
}
