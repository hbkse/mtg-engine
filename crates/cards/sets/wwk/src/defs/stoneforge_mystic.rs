use crate::helpers::*;
use crate::ids::STONEFORGE_MYSTIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Stoneforge Mystic: When this creature enters, you may search your library for an Equipment card, reveal it, put it into your hand, then shuffle.
// {1}{W}, {T}: You may put an Equipment card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEFORGE_MYSTIC,
        "Stoneforge Mystic",
        "{1}{W}",
        &["Kor", "Artificer"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Equipment"),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for an Equipment card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().subtype("Equipment"),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{1}{W}, {T}: You may put an Equipment card from your hand onto the battlefield."),
    )
}
