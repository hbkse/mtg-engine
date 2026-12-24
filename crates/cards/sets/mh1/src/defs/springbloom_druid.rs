use crate::ids::SPRINGBLOOM_DRUID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Springbloom Druid: When this creature enters, you may sacrifice a land. If you do, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRINGBLOOM_DRUID,
        "Springbloom Druid",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::when_enters(Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Sacrifice {
            filter: ObjectFilter::permanent().with_type(Land).you_control(),
        },
        then: Some(Box::new(Effect::search_library(ObjectFilter::basic_land_card_in_library(), 2, CardDestination::BattlefieldTapped))),
        otherwise: None,
    }).with_text("When this creature enters, you may sacrifice a land. If you do, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle."))
}
