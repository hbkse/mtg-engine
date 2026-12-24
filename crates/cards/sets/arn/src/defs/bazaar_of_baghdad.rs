use crate::ids::BAZAAR_OF_BAGHDAD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Bazaar of Baghdad: {T}: Draw two cards, then discard three cards.
pub fn card() -> CardDefinition {
    CardDefinition::land(BAZAAR_OF_BAGHDAD, "Bazaar of Baghdad").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::Fixed(3)),
                },
            ]),
        )
        .with_text("{T}: Draw two cards, then discard three cards."),
    )
}
