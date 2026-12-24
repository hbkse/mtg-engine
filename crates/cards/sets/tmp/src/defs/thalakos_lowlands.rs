use crate::helpers::*;
use crate::ids::THALAKOS_LOWLANDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Thalakos Lowlands: {T}: Add {C}.
// {T}: Add {W} or {U}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(THALAKOS_LOWLANDS, "Thalakos Lowlands")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(slow_untap_land_mana([ManaType::White, ManaType::Blue]))
}
