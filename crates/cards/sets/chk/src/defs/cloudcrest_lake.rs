use crate::helpers::*;
use crate::ids::CLOUDCREST_LAKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::mana::ManaType::Colorless;

// Cloudcrest Lake: {T}: Add {C}.
// {T}: Add {W} or {U}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(CLOUDCREST_LAKE, "Cloudcrest Lake")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(slow_dual_mana(
            [ManaType::White, ManaType::Blue],
            "{T}: Add {W} or {U}. This land doesn't untap during your next untap step.",
        ))
}
