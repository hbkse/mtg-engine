use crate::ids::GLOWSPORE_SHAMAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Glowspore Shaman: When this creature enters, mill three cards. You may put a land card from your graveyard on top of your library. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOWSPORE_SHAMAN,
        "Glowspore Shaman",
        "{B}{G}",
        &["Elf", "Shaman"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            // A land milled just now counts.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]))
        .with_text("When this creature enters, mill three cards. You may put a land card from your graveyard on top of your library."),
    )
}
