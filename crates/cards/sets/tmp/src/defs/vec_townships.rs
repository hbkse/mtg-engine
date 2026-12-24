use crate::helpers::*;
use crate::ids::VEC_TOWNSHIPS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Vec Townships: {T}: Add {C}.
// {T}: Add {G} or {W}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(VEC_TOWNSHIPS, "Vec Townships")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(slow_untap_land_mana([ManaType::Green, ManaType::White]))
}
