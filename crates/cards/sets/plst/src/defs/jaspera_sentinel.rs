use crate::helpers::*;
use crate::ids::JASPERA_SENTINEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Jaspera Sentinel: Reach
// {T}, Tap an untapped creature you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JASPERA_SENTINEL,
        "Jaspera Sentinel",
        "{G}",
        &["Elf", "Rogue"],
        1,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::mana_ability(
        vec![
            Cost::Tap,
            Cost::tap_matching(
                ObjectFilter::creature().you_control().other().tapped(false),
                1,
            ),
        ],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
