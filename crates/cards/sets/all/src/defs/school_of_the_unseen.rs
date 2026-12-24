use crate::helpers::*;
use crate::ids::SCHOOL_OF_THE_UNSEEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// School of the Unseen: {T}: Add {C}.
// {2}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(SCHOOL_OF_THE_UNSEEN, "School of the Unseen")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
