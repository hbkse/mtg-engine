use crate::helpers::*;
use crate::ids::HENGE_OF_RAMOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Henge of Ramos: {T}: Add {C}.
// {2}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(HENGE_OF_RAMOS, "Henge of Ramos")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
