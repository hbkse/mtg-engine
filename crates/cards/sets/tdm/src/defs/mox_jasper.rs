use crate::helpers::*;
use crate::ids::MOX_JASPER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Mox Jasper: {T}: Add one mana of any color. Activate only if you control a Dragon.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOX_JASPER, "Mox Jasper", "{0}")
        .legendary()
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Dragon").you_control(),
            )),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
            )
        }))
}
