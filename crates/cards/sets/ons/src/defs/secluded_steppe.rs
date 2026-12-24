use crate::ids::SECLUDED_STEPPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Secluded Steppe: This land enters tapped.
// {T}: Add {W}.
// Cycling {W} ({W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SECLUDED_STEPPE, "Secluded Steppe")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(Ability::cycling("{W}"))
}
