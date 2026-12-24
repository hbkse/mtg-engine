use crate::helpers::*;
use crate::ids::LANTERN_LIT_GRAVEYARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::mana::ManaType::Colorless;

// Lantern-Lit Graveyard: {T}: Add {C}.
// {T}: Add {B} or {R}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(LANTERN_LIT_GRAVEYARD, "Lantern-Lit Graveyard")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(slow_dual_mana(
            [ManaType::Black, ManaType::Red],
            "{T}: Add {B} or {R}. This land doesn't untap during your next untap step.",
        ))
}
