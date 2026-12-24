use crate::helpers::*;
use crate::ids::PRISTINE_TALISMAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Pristine Talisman: {T}: Add {C}. You gain 1 life.
pub fn card() -> CardDefinition {
    // Rule 605.1a: still a mana ability (no target, adds mana).
    CardDefinition::artifact(PRISTINE_TALISMAN, "Pristine Talisman", "{3}").with_ability(
        tap_mana_ability(Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
            Effect::gain_life(1),
        ])),
    )
}
