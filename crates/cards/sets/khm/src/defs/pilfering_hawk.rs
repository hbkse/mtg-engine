use crate::helpers::*;
use crate::ids::PILFERING_HAWK;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, Supertype};

// Pilfering Hawk: Flying
// {S}, {T}: Draw a card, then discard a card. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PILFERING_HAWK, "Pilfering Hawk", "{1}{U}", &["Bird"], 1, 2)
        .with_supertype(Supertype::Snow)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{S}"), Cost::Tap],
                vec![],
                draw_then_discard(1, 1),
            )
            .with_text("{S}, {T}: Draw a card, then discard a card."),
        )
}
