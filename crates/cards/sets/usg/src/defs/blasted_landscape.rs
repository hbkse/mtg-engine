use crate::ids::BLASTED_LANDSCAPE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Blasted Landscape: {T}: Add {C}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(BLASTED_LANDSCAPE, "Blasted Landscape")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::cycling("{2}"))
}
