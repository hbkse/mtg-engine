use crate::helpers::*;
use crate::ids::TEFERIS_PROTEGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Teferi's Protege: {1}{U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEFERIS_PROTEGE,
        "Teferi's Protege",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![Effect::draw(1), discard_for(1, PlayerRef::Controller)]),
        )
        .with_text("{1}{U}, {T}: Draw a card, then discard a card."),
    )
}
