use crate::helpers::*;
use crate::ids::FORGOTTEN_MONUMENT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Forgotten Monument: {T}: Add {C}.
// Other Caves you control have "{T}, Pay 1 life: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::land(FORGOTTEN_MONUMENT, "Forgotten Monument")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .subtype("Cave")
                .you_control()
                .other(),
            ability: Box::new(mana_ability(
                vec![Cost::Tap, Cost::PayLife(1)],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
            )),
        }))
}
