use crate::helpers::*;
use crate::ids::SEERS_LANTERN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// Seer's Lantern: {T}: Add {C}.
// {2}, {T}: Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SEERS_LANTERN, "Seer's Lantern", "{3}")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::scry(1))
                .with_text("{2}, {T}: Scry 1."),
        )
}
