use crate::ids::SLIPPERY_KARST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Slippery Karst: This land enters tapped.
// {T}: Add {G}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SLIPPERY_KARST, "Slippery Karst")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(Ability::cycling("{2}"))
}
