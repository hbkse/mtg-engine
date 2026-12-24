use crate::ids::ONDU_GIANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ondu Giant: When this creature enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ONDU_GIANT, "Ondu Giant", "{3}{G}", &["Giant", "Druid"], 2, 4).with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
                1,
                CardDestination::BattlefieldTapped,
            )),
        })
        .with_text("When this creature enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
