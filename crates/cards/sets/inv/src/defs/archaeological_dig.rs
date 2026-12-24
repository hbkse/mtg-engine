use crate::helpers::*;
use crate::ids::ARCHAEOLOGICAL_DIG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Archaeological Dig: {T}: Add {C}.
// {T}, Sacrifice this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARCHAEOLOGICAL_DIG, "Archaeological Dig")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
