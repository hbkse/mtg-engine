use crate::ids::SMOLDERING_CRATER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Smoldering Crater: This land enters tapped.
// {T}: Add {R}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SMOLDERING_CRATER, "Smoldering Crater")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(Ability::cycling("{2}"))
}
