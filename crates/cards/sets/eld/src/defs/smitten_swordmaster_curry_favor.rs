use crate::helpers::*;
use crate::ids::SMITTEN_SWORDMASTER_CURRY_FAVOR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Smitten Swordmaster: Lifelink
// // Curry Favor: You gain X life and each opponent loses X life, where X is the number of Knights you control. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let knights = || count(ObjectFilter::permanent().subtype("Knight").you_control());
    CardDefinition::creature(
        SMITTEN_SWORDMASTER_CURRY_FAVOR,
        "Smitten Swordmaster",
        "{1}{B}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_adventure(
        CardDefinition::sorcery(SMITTEN_SWORDMASTER_CURRY_FAVOR, "Curry Favor", "{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: knights(),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: knights(),
                    },
                ]),
            ),
    )
}
