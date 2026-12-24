use crate::ids::BLOOM_TENDER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Bloom Tender: Vivid — {T}: For each color among permanents you control, add one mana of that color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOM_TENDER,
        "Bloom Tender",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    // Rule 605.1a: a mana ability.
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::EachColorAmong(
                ObjectFilter::permanent().you_control(),
            )),
        )
    }))
}
