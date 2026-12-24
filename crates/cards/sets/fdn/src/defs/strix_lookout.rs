use crate::helpers::*;
use crate::ids::STRIX_LOOKOUT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Strix Lookout: Flying, vigilance. {1}{U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRIX_LOOKOUT, "Strix Lookout", "{1}{U}", &["Bird"], 1, 2)
        .with_keywords(&[Flying, Vigilance])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![],
                Effect::seq(vec![Effect::draw(1), discard_for(1, PlayerRef::Controller)]),
            )
            .with_text("{1}{U}, {T}: Draw a card, then discard a card."),
        )
}
