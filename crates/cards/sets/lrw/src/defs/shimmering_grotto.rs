use crate::helpers::*;
use crate::ids::SHIMMERING_GROTTO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Shimmering Grotto: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIMMERING_GROTTO, "Shimmering Grotto")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
