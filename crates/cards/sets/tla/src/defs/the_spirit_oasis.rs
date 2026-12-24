use crate::helpers::*;
use crate::ids::THE_SPIRIT_OASIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// The Spirit Oasis: When The Spirit Oasis enters, draw a card for each Shrine you control.
// Whenever another Shrine you control enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THE_SPIRIT_OASIS, "The Spirit Oasis", "{2}{U}")
        .legendary()
        .with_subtypes(&["Shrine"])
        .with_ability(
            Ability::when_enters(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: shrines_you_control(),
            })
            .with_text("When The Spirit Oasis enters, draw a card for each Shrine you control."),
        )
        .with_ability(
            Ability::triggered(another_shrine_enters(), vec![], Effect::draw(1))
                .with_text("Whenever another Shrine you control enters, draw a card."),
        )
}
