use crate::ids::POLLUTED_MIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Polluted Mire: This land enters tapped.
// {T}: Add {B}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(POLLUTED_MIRE, "Polluted Mire")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(Ability::cycling("{2}"))
}
