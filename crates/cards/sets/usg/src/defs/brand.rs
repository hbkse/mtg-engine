use crate::ids::BRAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Brand: Gain control of all permanents you own. (This effect lasts indefinitely.)
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRAND, "Brand", "{R}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![],
            Effect::GainControl {
                what: Objects::Matching(ObjectFilter::permanent().you_own()),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
}
