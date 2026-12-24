use crate::helpers::*;
use crate::ids::MOGG_HOLLOWS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Mogg Hollows: {T}: Add {C}.
// {T}: Add {R} or {G}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(MOGG_HOLLOWS, "Mogg Hollows")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(slow_untap_land_mana([ManaType::Red, ManaType::Green]))
}
