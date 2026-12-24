use crate::helpers::*;
use crate::ids::WAKER_OF_WAVES;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Waker of Waves: Creatures your opponents control get -1/-0.
// {1}{U}, Discard this card: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKER_OF_WAVES,
        "Waker of Waves",
        "{5}{U}{U}",
        &["Whale"],
        7,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: opponents_creatures(),
        power: Amount::Fixed(-1),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::DiscardThis],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("{1}{U}, Discard this card: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard."),
    )
}
