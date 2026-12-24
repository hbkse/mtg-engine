use crate::helpers::*;
use crate::ids::SACRED_GUIDE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sacred Guide: {1}{W}, Sacrifice this creature: Reveal cards from the top of your library until you reveal a white card. Put that card into your hand and exile all other cards revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SACRED_GUIDE,
        "Sacred Guide",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().color(Color::White),
                destination: CardDestination::Hand,
                rest: RestDestination::Exile,
                count: None,
                choose: None,
            },
        )
        .with_text("{1}{W}, Sacrifice this creature: Reveal cards from the top of your library until you reveal a white card. Put that card into your hand and exile all other cards revealed this way."),
    )
}
